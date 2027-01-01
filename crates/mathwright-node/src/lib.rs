//! Node.js N-API adapter for Mathwright.
//!
//! This crate is a native Node addon that wraps the Mathwright engine for Node.js, Electron and server-side JavaScript.
//! It is intentionally independent from the OpenHarmony N-API adapter and exposes structured JSON results for IR, inspection, measurement and validation.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::sync::{Arc, Mutex};

use mathwright_core::{
    DiagnosticStage, Engine, ErrorInfo, ErrorKind, InputFormat, InspectionFilter,
    LayoutRequestOptions, Limits, LimitsProfile, MathwrightError, RequestOptions, TextExportFormat,
    TextExportOptions, WrapAlign, WrapOptions, parse_input_format, to_omml_document,
    to_tex_document, to_unicode_math_document,
};
use mathwright_pdf::PdfOptions;
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{
    ColorMode, DrawOptions, DrawPaint, DrawUnits, Rect, RenderOptions,
    scene_to_commands_with_options,
};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgMode, SvgOptions};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde::Serialize;

const MW_ABI_VERSION: u32 = 1;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn utf16_offset(source: &str, byte: usize) -> u32 {
    let mut clamped = byte.min(source.len());
    while clamped > 0 && !source.is_char_boundary(clamped) {
        clamped -= 1;
    }
    source[..clamped].encode_utf16().count() as u32
}

fn error_uses_preamble(info: &ErrorInfo) -> bool {
    info.details
        .as_ref()
        .and_then(|details| details.get("source"))
        .and_then(|source| source.as_str())
        == Some("preamble")
}

fn error_from_info(
    env: Env,
    info: ErrorInfo,
    source: Option<&str>,
    preamble: Option<&str>,
) -> Error {
    let message = info.message.clone();
    let build = || -> Result<Object<'_>> {
        let mut object = env.create_error(Error::new(Status::GenericFailure, message.clone()))?;
        object.set_named_property("name", "MathwrightError")?;
        object.set_named_property("status", info.status_code())?;
        object.set_named_property("kind", info.kind.as_str())?;
        object.set_named_property("code", info.code.clone())?;
        object.set_named_property("stage", info.stage.as_str())?;
        object.set_named_property("line", info.line)?;
        object.set_named_property("column", info.column)?;
        match info.span {
            Some(span) => {
                let span_source = if error_uses_preamble(&info) {
                    preamble.or(source)
                } else {
                    source
                };
                let (start, end) = match span_source {
                    Some(text) => (utf16_offset(text, span.start), utf16_offset(text, span.end)),
                    None => (span.start as u32, span.end as u32),
                };
                let mut span_object = Object::new(&env)?;
                span_object.set_named_property("start", start)?;
                span_object.set_named_property("end", end)?;
                object.set_named_property("span", span_object)?;
                let mut byte_span = Object::new(&env)?;
                byte_span.set_named_property("start", span.start as u32)?;
                byte_span.set_named_property("end", span.end as u32)?;
                object.set_named_property("byte_span", byte_span)?;
            }
            None => {
                object.set_named_property("span", serde_json::Value::Null)?;
                object.set_named_property("byte_span", serde_json::Value::Null)?;
            }
        }
        object.set_named_property(
            "format",
            info.format
                .clone()
                .map_or(serde_json::Value::Null, serde_json::Value::String),
        )?;
        object.set_named_property(
            "path",
            info.path
                .clone()
                .map_or(serde_json::Value::Null, serde_json::Value::String),
        )?;
        object.set_named_property(
            "details",
            info.details.clone().unwrap_or(serde_json::Value::Null),
        )?;
        Ok(object)
    };
    match build().and_then(|object| object.into_unknown(&env)) {
        Ok(unknown) => Error::from_unknown_without_coercion(unknown),
        Err(_) => Error::new(Status::GenericFailure, message),
    }
}

fn engine_error(env: Env, error: &MathwrightError, source: &str, preamble: Option<&str>) -> Error {
    error_from_info(env, error.info(None), Some(source), preamble)
}

fn invalid_argument(env: Env, message: impl Into<String>) -> Error {
    error_from_info(env, ErrorInfo::invalid_argument(message.into()), None, None)
}

fn internal_error(env: Env, message: impl Into<String>) -> Error {
    error_from_info(
        env,
        ErrorInfo::new(ErrorKind::Internal, DiagnosticStage::Host, message.into()),
        None,
        None,
    )
}

fn output_limit_error(limit: u64, actual: usize) -> ErrorInfo {
    let mut info = ErrorInfo::new(
        ErrorKind::ResourceLimit,
        DiagnosticStage::Render,
        format!("resource limit exceeded: output bytes (limit {limit}, actual {actual})"),
    );
    info.details = Some(serde_json::json!({
        "limit_name": "output_bytes",
        "limit": limit,
        "actual": actual as u64,
    }));
    info
}

fn check_output_limit(env: Env, actual: usize, limit: u64) -> Result<()> {
    if actual as u64 > limit {
        return Err(error_from_info(
            env,
            output_limit_error(limit, actual),
            None,
            None,
        ));
    }
    Ok(())
}

fn lock_engine(env: Env, engine: &Mutex<Engine>) -> Result<std::sync::MutexGuard<'_, Engine>> {
    engine
        .lock()
        .map_err(|_| internal_error(env, "engine lock poisoned"))
}

fn to_json_value<T: serde::Serialize>(env: Env, value: &T) -> Result<serde_json::Value> {
    serde_json::to_value(value).map_err(|error| internal_error(env, error.to_string()))
}

fn inline_fragments_value(
    fragments: &mathwright_core::InlineFragments,
    input: &str,
) -> std::result::Result<serde_json::Value, String> {
    let mut value = serde_json::to_value(fragments).map_err(|error| error.to_string())?;
    if let Some(items) = value
        .get_mut("fragments")
        .and_then(|value| value.as_array_mut())
    {
        for item in items {
            let Some(map) = item.as_object_mut() else {
                continue;
            };
            let Some(span) = map.get("span").cloned() else {
                continue;
            };
            let Some(start) = span.get("start").and_then(|value| value.as_u64()) else {
                continue;
            };
            let Some(end) = span.get("end").and_then(|value| value.as_u64()) else {
                continue;
            };
            let byte_span = span.clone();
            map.insert(
                "span".to_string(),
                serde_json::json!({
                    "start": utf16_offset(input, start as usize),
                    "end": utf16_offset(input, end as usize),
                }),
            );
            map.insert("byte_span".to_string(), byte_span);
        }
    }
    Ok(value)
}

fn to_json_value_checked<T: serde::Serialize>(
    env: Env,
    value: &T,
    limit: u64,
) -> Result<serde_json::Value> {
    let bytes =
        serde_json::to_vec(value).map_err(|error| internal_error(env, error.to_string()))?;
    check_output_limit(env, bytes.len(), limit)?;
    serde_json::from_slice(&bytes).map_err(|error| internal_error(env, error.to_string()))
}

fn check_value_output(env: Env, value: &serde_json::Value, limit: u64) -> Result<()> {
    let bytes =
        serde_json::to_vec(value).map_err(|error| internal_error(env, error.to_string()))?;
    check_output_limit(env, bytes.len(), limit)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LimitsView {
    max_input_bytes: u64,
    max_scene_items: u64,
    max_recursion_depth: u64,
    max_depth: u64,
    max_nodes: u64,
    max_source_map_entries: u64,
    max_fonts: u64,
    max_font_bytes: u64,
    max_grid_rows: u64,
    max_grid_columns: u64,
    max_output_bytes: u64,
    max_assembly_extenders: u64,
    max_dimension_px: u64,
    max_pixels: u64,
    max_font_size_px: u64,
    max_cache_entries: u64,
}

impl From<&Limits> for LimitsView {
    fn from(limits: &Limits) -> Self {
        Self {
            max_input_bytes: limits.max_input_bytes,
            max_scene_items: limits.max_scene_items,
            max_recursion_depth: limits.max_recursion_depth,
            max_depth: limits.max_depth,
            max_nodes: limits.max_nodes,
            max_source_map_entries: limits.max_source_map_entries,
            max_fonts: limits.max_fonts,
            max_font_bytes: limits.max_font_bytes,
            max_grid_rows: limits.max_grid_rows,
            max_grid_columns: limits.max_grid_columns,
            max_output_bytes: limits.max_output_bytes,
            max_assembly_extenders: limits.max_assembly_extenders,
            max_dimension_px: limits.max_dimension_px,
            max_pixels: limits.max_pixels,
            max_font_size_px: limits.max_font_size_px,
            max_cache_entries: limits.max_cache_entries,
        }
    }
}

#[derive(Serialize)]
struct LimitsProfileView {
    name: &'static str,
    limits: LimitsView,
}

fn limits_profiles_view() -> Vec<LimitsProfileView> {
    LimitsProfile::ALL
        .iter()
        .map(|profile| LimitsProfileView {
            name: profile.as_str(),
            limits: LimitsView::from(&Limits::for_profile(*profile)),
        })
        .collect()
}

fn limit_value(env: Env, field: &str, value: Option<f64>, fallback: u64) -> Result<u64> {
    match value {
        None => Ok(fallback),
        Some(value) => {
            if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value > MAX_SAFE_INTEGER
            {
                return Err(invalid_argument(
                    env,
                    format!("limit {field} must be a non-negative safe integer"),
                ));
            }
            Ok(value as u64)
        }
    }
}

fn apply_limits(env: Env, opts: &LimitsOptions, base: &Limits) -> Result<Limits> {
    Ok(Limits {
        max_input_bytes: limit_value(
            env,
            "maxInputBytes",
            opts.max_input_bytes,
            base.max_input_bytes,
        )?,
        max_scene_items: limit_value(
            env,
            "maxSceneItems",
            opts.max_scene_items,
            base.max_scene_items,
        )?,
        max_recursion_depth: limit_value(
            env,
            "maxRecursionDepth",
            opts.max_recursion_depth,
            base.max_recursion_depth,
        )?,
        max_depth: limit_value(env, "maxDepth", opts.max_depth, base.max_depth)?,
        max_nodes: limit_value(env, "maxNodes", opts.max_nodes, base.max_nodes)?,
        max_source_map_entries: limit_value(
            env,
            "maxSourceMapEntries",
            opts.max_source_map_entries,
            base.max_source_map_entries,
        )?,
        max_fonts: limit_value(env, "maxFonts", opts.max_fonts, base.max_fonts)?,
        max_font_bytes: limit_value(
            env,
            "maxFontBytes",
            opts.max_font_bytes,
            base.max_font_bytes,
        )?,
        max_grid_rows: limit_value(env, "maxGridRows", opts.max_grid_rows, base.max_grid_rows)?,
        max_grid_columns: limit_value(
            env,
            "maxGridColumns",
            opts.max_grid_columns,
            base.max_grid_columns,
        )?,
        max_output_bytes: limit_value(
            env,
            "maxOutputBytes",
            opts.max_output_bytes,
            base.max_output_bytes,
        )?,
        max_assembly_extenders: limit_value(
            env,
            "maxAssemblyExtenders",
            opts.max_assembly_extenders,
            base.max_assembly_extenders,
        )?,
        max_dimension_px: limit_value(
            env,
            "maxDimensionPx",
            opts.max_dimension_px,
            base.max_dimension_px,
        )?,
        max_pixels: limit_value(env, "maxPixels", opts.max_pixels, base.max_pixels)?,
        max_font_size_px: limit_value(
            env,
            "maxFontSizePx",
            opts.max_font_size_px,
            base.max_font_size_px,
        )?,
        max_cache_entries: limit_value(
            env,
            "maxCacheEntries",
            opts.max_cache_entries,
            base.max_cache_entries,
        )?,
    })
}

fn parse_color(env: Env, field: &str, value: &str) -> Result<Color> {
    Color::parse_hex(value)
        .ok_or_else(|| invalid_argument(env, format!("invalid {field} color {value:?}")))
}

fn parse_color_mode(env: Env, value: &str) -> Result<ColorMode> {
    match value {
        "resolved" => Ok(ColorMode::Resolved),
        "currentColor" | "current_color" => Ok(ColorMode::CurrentColor),
        other => Err(invalid_argument(
            env,
            format!("unknown colorMode {other:?}, expected resolved or currentColor"),
        )),
    }
}

fn parse_units(env: Env, value: &str) -> Result<DrawUnits> {
    match value {
        "px" => Ok(DrawUnits::Px),
        "em" => Ok(DrawUnits::Em),
        other => Err(invalid_argument(
            env,
            format!("unknown draw units {other:?}, expected px or em"),
        )),
    }
}

fn parse_paint(env: Env, value: &str) -> Result<DrawPaint> {
    match value {
        "resolved" => Ok(DrawPaint::Resolved),
        "theme" => Ok(DrawPaint::Theme),
        other => Err(invalid_argument(
            env,
            format!("unknown draw paint {other:?}, expected resolved or theme"),
        )),
    }
}

fn parse_viewport(env: Env, value: &ViewportOptions) -> Result<Rect> {
    let x = value
        .x
        .ok_or_else(|| invalid_argument(env, "viewport requires x"))?;
    let y = value
        .y
        .ok_or_else(|| invalid_argument(env, "viewport requires y"))?;
    let width = value
        .width
        .ok_or_else(|| invalid_argument(env, "viewport requires width"))?;
    let height = value
        .height
        .ok_or_else(|| invalid_argument(env, "viewport requires height"))?;
    if !(x.is_finite()
        && y.is_finite()
        && width.is_finite()
        && height.is_finite()
        && width > 0.0
        && height > 0.0)
    {
        return Err(invalid_argument(
            env,
            "viewport must have finite coordinates and positive width and height",
        ));
    }
    Ok(Rect {
        x,
        y,
        width,
        height,
    })
}

#[derive(Clone)]
struct HostOptions {
    format: Option<InputFormat>,
    display: bool,
    wrap: Option<WrapOptions>,
    preamble: Option<String>,
    limits: Option<Limits>,
    inspect: Option<InspectionFilter>,
    default_color: Option<Color>,
    color_mode: Option<ColorMode>,
    background: Option<Color>,
    precision_digits: Option<u8>,
    include_title_tex: Option<bool>,
    role_img_aria: Option<bool>,
    units: Option<DrawUnits>,
    paint: Option<DrawPaint>,
    cull: bool,
    viewport: Option<Rect>,
    px_per_em: Option<f64>,
    width_px: Option<u32>,
    height_px: Option<u32>,
    premultiplied: bool,
    title: Option<String>,
    padding_pt: Option<f64>,
}

impl HostOptions {
    fn request(&self, format: InputFormat) -> RequestOptions {
        RequestOptions {
            format,
            display: self.display,
            preamble: self.preamble.clone(),
            limits: self.limits.clone(),
            inspect: self.inspect.clone(),
        }
    }

    fn layout_request(&self, format: InputFormat) -> LayoutRequestOptions {
        LayoutRequestOptions {
            request: self.request(format),
            wrap: self.wrap,
        }
    }

    fn reject_wrap(&self, env: Env, operation: &str) -> Result<()> {
        if self.wrap.is_some() {
            return Err(invalid_argument(
                env,
                format!("{operation} does not lay out math and rejects wrapWidth or wrapAlign"),
            ));
        }
        Ok(())
    }
}

fn parse_host_options(
    env: Env,
    opts: Option<&LayoutOptions>,
    engine_limits: &Limits,
) -> Result<HostOptions> {
    let Some(opts) = opts else {
        return Ok(HostOptions {
            format: None,
            display: false,
            wrap: None,
            preamble: None,
            limits: None,
            inspect: None,
            default_color: None,
            color_mode: None,
            background: None,
            precision_digits: None,
            include_title_tex: None,
            role_img_aria: None,
            units: None,
            paint: None,
            cull: false,
            viewport: None,
            px_per_em: None,
            width_px: None,
            height_px: None,
            premultiplied: false,
            title: None,
            padding_pt: None,
        });
    };
    let format = match opts.format.as_deref() {
        Some(text) => {
            Some(parse_input_format(text).map_err(|message| invalid_argument(env, message))?)
        }
        None => None,
    };
    let limits = match opts.limits.as_ref() {
        Some(limits) => Some(apply_limits(env, limits, engine_limits)?),
        None => None,
    };
    let wrap_align = match opts.wrap_align.as_deref() {
        Some(text) => Some(
            WrapAlign::parse(text)
                .ok_or_else(|| invalid_argument(env, "wrapAlign must be left or center"))?,
        ),
        None => None,
    };
    let wrap = match (opts.wrap_width, wrap_align) {
        (Some(width), align) => Some(
            WrapOptions::from_em_with_align(width, align.unwrap_or_default()).ok_or_else(|| {
                invalid_argument(
                    env,
                    "wrapWidth must be finite, positive and representable in em hundredths",
                )
            })?,
        ),
        (None, Some(_)) => {
            return Err(invalid_argument(env, "wrapAlign requires wrapWidth"));
        }
        (None, None) => None,
    };
    let mut sections: Option<Vec<String>> = None;
    let mut depth: Option<usize> = None;
    let mut limit: Option<usize> = None;
    let mut offset: Option<usize> = None;
    let mut filter_requested = false;
    if let Some(inspect) = opts.inspect.as_ref() {
        filter_requested = true;
        if let Some(value) = &inspect.sections {
            sections = Some(value.clone());
        }
        if let Some(value) = inspect.depth {
            depth = Some(value as usize);
        }
        if let Some(value) = inspect.limit {
            limit = Some(value as usize);
        }
        if let Some(value) = inspect.offset {
            offset = Some(value as usize);
        }
    }
    if let Some(value) = &opts.sections {
        filter_requested = true;
        sections = Some(value.clone());
    }
    if let Some(value) = opts.depth {
        filter_requested = true;
        depth = Some(value as usize);
    }
    if let Some(value) = opts.limit {
        filter_requested = true;
        limit = Some(value as usize);
    }
    if let Some(value) = opts.offset {
        filter_requested = true;
        offset = Some(value as usize);
    }
    let inspect = filter_requested.then(|| InspectionFilter {
        sections: sections.unwrap_or_default(),
        depth,
        limit,
        offset: offset.unwrap_or(0),
    });
    let default_color = match opts.color.as_deref() {
        Some(text) => Some(parse_color(env, "default", text)?),
        None => None,
    };
    let color_mode = match opts.color_mode.as_deref() {
        Some(text) => Some(parse_color_mode(env, text)?),
        None => None,
    };
    let background = match opts.background.as_deref() {
        Some(text) => Some(parse_color(env, "background", text)?),
        None => None,
    };
    let precision_digits = opts.precision_digits.map(|value| value.min(6) as u8);
    let include_title_tex = opts.include_title_tex.or(opts.include_title);
    let units = match opts.units.as_deref() {
        Some(text) => Some(parse_units(env, text)?),
        None => None,
    };
    let paint = match opts.paint.as_deref() {
        Some(text) => Some(parse_paint(env, text)?),
        None => None,
    };
    let viewport = match opts.viewport.as_ref() {
        Some(value) => Some(parse_viewport(env, value)?),
        None => None,
    };
    if let Some(px_per_em) = opts.px_per_em
        && !(px_per_em.is_finite() && px_per_em > 0.0)
    {
        return Err(invalid_argument(env, "pxPerEm must be finite and positive"));
    }
    if let Some(padding_pt) = opts.padding_pt
        && !(padding_pt.is_finite() && padding_pt >= 0.0)
    {
        return Err(invalid_argument(
            env,
            "paddingPt must be finite and non-negative",
        ));
    }
    if let Some(mode) = opts.mode.as_deref()
        && mode != "path"
    {
        return Err(invalid_argument(
            env,
            format!("unsupported SVG mode {mode:?}, expected path"),
        ));
    }
    Ok(HostOptions {
        format,
        display: opts.display.unwrap_or(false),
        wrap,
        preamble: opts.preamble.clone(),
        limits,
        inspect,
        default_color,
        color_mode,
        background,
        precision_digits,
        include_title_tex,
        role_img_aria: opts.role_img_aria,
        units,
        paint,
        cull: opts.cull.unwrap_or(false),
        viewport,
        px_per_em: opts.px_per_em,
        width_px: opts.width_px.filter(|value| *value > 0),
        height_px: opts.height_px.filter(|value| *value > 0),
        premultiplied: opts.premultiplied.unwrap_or(false),
        title: opts.title.clone(),
        padding_pt: opts.padding_pt,
    })
}

fn resolve_format(
    env: Env,
    explicit: Option<String>,
    options: &HostOptions,
    default_format: InputFormat,
) -> Result<InputFormat> {
    match explicit {
        Some(text) => parse_input_format(&text).map_err(|message| invalid_argument(env, message)),
        None => Ok(options.format.unwrap_or(default_format)),
    }
}

fn effective_limits(options: &HostOptions, engine: &Engine) -> Limits {
    options
        .limits
        .clone()
        .unwrap_or_else(|| engine.limits().clone())
}

fn raster_options(options: &HostOptions, limits: &Limits) -> RasterOptions {
    RasterOptions {
        width_px: options.width_px,
        height_px: options.height_px,
        premultiplied: options.premultiplied,
        background: options.background,
        max_dimension_px: u32::try_from(limits.max_dimension_px).unwrap_or(u32::MAX),
        max_pixels: limits.max_pixels,
        max_font_size_px: limits.max_font_size_px as f64,
    }
}

fn render_px(
    env: Env,
    positional: Option<f64>,
    options: &HostOptions,
    fallback: f64,
) -> Result<f64> {
    let px_per_em = options.px_per_em.or(positional).unwrap_or(fallback);
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(invalid_argument(env, "pxPerEm must be finite and positive"));
    }
    Ok(px_per_em)
}

/// Engine constructor options.
#[napi(object)]
pub struct EngineOptions {
    /// Maximum layout cache entries.
    pub cache_entries: Option<u32>,
}

/// Partial limits override accepted by `setLimits` and request options.
#[napi(object)]
#[derive(Default)]
pub struct LimitsOptions {
    /// Maximum input bytes.
    pub max_input_bytes: Option<f64>,
    /// Maximum Scene items.
    pub max_scene_items: Option<f64>,
    /// Maximum parser recursion depth.
    pub max_recursion_depth: Option<f64>,
    /// Maximum IR depth.
    pub max_depth: Option<f64>,
    /// Maximum IR nodes.
    pub max_nodes: Option<f64>,
    /// Maximum source-map entries.
    pub max_source_map_entries: Option<f64>,
    /// Maximum registered fonts.
    pub max_fonts: Option<f64>,
    /// Maximum registered font bytes.
    pub max_font_bytes: Option<f64>,
    /// Maximum grid rows.
    pub max_grid_rows: Option<f64>,
    /// Maximum grid columns.
    pub max_grid_columns: Option<f64>,
    /// Maximum output bytes.
    pub max_output_bytes: Option<f64>,
    /// Maximum assembly extenders.
    pub max_assembly_extenders: Option<f64>,
    /// Maximum raster dimension in pixels.
    pub max_dimension_px: Option<f64>,
    /// Maximum raster pixels.
    pub max_pixels: Option<f64>,
    /// Maximum font size in pixels.
    pub max_font_size_px: Option<f64>,
    /// Maximum layout cache entries.
    pub max_cache_entries: Option<f64>,
}

/// Inspection filter options.
#[napi(object)]
#[derive(Default)]
pub struct InspectOptions {
    /// Selected inspection sections; empty means all sections.
    pub sections: Option<Vec<String>>,
    /// Maximum virtual-model tree depth.
    pub depth: Option<u32>,
    /// Maximum entries retained in each list.
    pub limit: Option<u32>,
    /// Number of entries skipped from the start of each list.
    pub offset: Option<u32>,
}

/// Viewport rectangle in scene `em` with y pointing up.
#[napi(object)]
#[derive(Default)]
pub struct ViewportOptions {
    /// Left edge in scene em.
    pub x: Option<f64>,
    /// Bottom edge in scene em.
    pub y: Option<f64>,
    /// Viewport width in em.
    pub width: Option<f64>,
    /// Viewport height in em.
    pub height: Option<f64>,
}

/// Shared request, render and draw options.
#[napi(object)]
#[derive(Default)]
pub struct LayoutOptions {
    /// Display style at the root formula.
    pub display: Option<bool>,
    /// Input format; defaults to tex for every convenience API.
    pub format: Option<String>,
    /// Optional default color as a CSS hex string for rendering.
    pub color: Option<String>,
    /// Request-scoped TeX preamble source; never mutates the engine preamble.
    pub preamble: Option<String>,
    /// Optional display root row wrapping width in em; requires display.
    pub wrap_width: Option<f64>,
    /// Optional display wrap alignment: `left` or `center`.
    pub wrap_align: Option<String>,
    /// Partial limits override for this request only.
    pub limits: Option<LimitsOptions>,
    /// Nested inspection filter.
    pub inspect: Option<InspectOptions>,
    /// Top-level inspection sections (alias for `inspect.sections`).
    pub sections: Option<Vec<String>>,
    /// Top-level inspection depth (alias for `inspect.depth`).
    pub depth: Option<u32>,
    /// Top-level inspection limit (alias for `inspect.limit`).
    pub limit: Option<u32>,
    /// Top-level inspection offset (alias for `inspect.offset`).
    pub offset: Option<u32>,
    /// Render color mode: `resolved` or `currentColor`.
    pub color_mode: Option<String>,
    /// Optional background color as a CSS hex string.
    pub background: Option<String>,
    /// Decimal digits after the point for SVG and draw commands.
    pub precision_digits: Option<u32>,
    /// Include the TeX source in an SVG `<title>`.
    pub include_title_tex: Option<bool>,
    /// Alias for `includeTitleTex`.
    pub include_title: Option<bool>,
    /// Emit `role="img"` and `aria-label` on SVG output.
    pub role_img_aria: Option<bool>,
    /// Draw command units: `px` or `em`.
    pub units: Option<String>,
    /// Draw command paint mode: `resolved` or `theme`.
    pub paint: Option<String>,
    /// Drop draw items outside the viewport.
    pub cull: Option<bool>,
    /// Optional viewport in scene `em` with y pointing up.
    pub viewport: Option<ViewportOptions>,
    /// Pixel scale; overrides the positional `pxPerEm` argument when present.
    pub px_per_em: Option<f64>,
    /// Explicit raster width in pixels.
    pub width_px: Option<u32>,
    /// Explicit raster height in pixels.
    pub height_px: Option<u32>,
    /// Emit premultiplied RGBA.
    pub premultiplied: Option<bool>,
    /// Optional PDF document title.
    pub title: Option<String>,
    /// Optional PDF padding in points.
    pub padding_pt: Option<f64>,
    /// SVG mode; only `path` is supported.
    pub mode: Option<String>,
}

/// Straight RGBA raster output with full metadata.
#[napi(object)]
pub struct RgbaResult {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Bytes per row.
    #[napi(js_name = "row_stride")]
    pub row_stride: u32,
    /// Pixel format identifier.
    #[napi(js_name = "pixel_format")]
    pub pixel_format: String,
    /// Color space identifier.
    #[napi(js_name = "color_space")]
    pub color_space: String,
    /// Whether channels are premultiplied by alpha.
    pub premultiplied: bool,
    /// Row-major RGBA bytes.
    pub data: Uint8Array,
    /// Non-fatal warnings produced while laying out the input.
    pub warnings: serde_json::Value,
}

/// Node.js engine wrapper.
#[napi]
pub struct MathwrightEngine {
    engine: Mutex<Engine>,
}

#[napi]
impl MathwrightEngine {
    /// Creates an engine with optional cache limits.
    #[napi(constructor)]
    pub fn new(opts: Option<EngineOptions>) -> Self {
        let mut engine = Engine::new();
        if let Some(cache_entries) = opts.and_then(|value| value.cache_entries) {
            engine.set_limits(Limits {
                max_cache_entries: u64::from(cache_entries),
                ..Limits::default()
            });
        }
        MathwrightEngine {
            engine: Mutex::new(engine),
        }
    }

    /// Registers an OpenType math font from a Buffer or Uint8Array.
    #[napi]
    pub fn register_font(&mut self, env: Env, name: String, data: Uint8Array) -> Result<u32> {
        let bytes: Arc<[u8]> = Arc::from(&data[..]);
        let mut engine = lock_engine(env, &self.engine)?;
        let id = engine
            .register_math_font(&name, bytes)
            .map_err(|error| error_from_info(env, error.info(None), None, None))?;
        if engine.fonts().default_math_id().is_none() {
            engine
                .set_default_math_font(id)
                .map_err(|error| error_from_info(env, error.info(None), None, None))?;
        }
        Ok(id)
    }

    /// Registers a text font used by `\text{}` shaping.
    #[napi]
    pub fn register_text_font(&mut self, env: Env, name: String, data: Uint8Array) -> Result<u32> {
        let bytes: Arc<[u8]> = Arc::from(&data[..]);
        let mut engine = lock_engine(env, &self.engine)?;
        let id = engine
            .register_text_font(&name, bytes)
            .map_err(|error| error_from_info(env, error.info(None), None, None))?;
        if engine.fonts().default_text_font_id().is_none() {
            engine
                .set_default_text_font(id)
                .map_err(|error| error_from_info(env, error.info(None), None, None))?;
        }
        Ok(id)
    }

    /// Selects the default text font by id.
    #[napi]
    pub fn set_default_text_font(&mut self, env: Env, id: u32) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        engine
            .set_default_text_font(id)
            .map_err(|error| error_from_info(env, error.info(None), None, None))
    }

    /// Selects the default math font by id.
    #[napi]
    pub fn set_default_math_font(&mut self, env: Env, id: u32) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        engine
            .set_default_math_font(id)
            .map_err(|error| error_from_info(env, error.info(None), None, None))
    }

    /// Adds a text font to the end of the fallback chain.
    #[napi]
    pub fn add_text_font_fallback(&mut self, env: Env, id: u32) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        engine
            .add_text_font_fallback(id)
            .map_err(|error| error_from_info(env, error.info(None), None, None))
    }

    /// Replaces the explicit text font fallback chain.
    #[napi]
    pub fn set_text_font_fallbacks(&mut self, env: Env, ids: Vec<u32>) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        engine
            .set_text_font_fallbacks(&ids)
            .map_err(|error| error_from_info(env, error.info(None), None, None))
    }

    /// Clears the explicit text font fallback chain.
    #[napi]
    pub fn clear_text_font_fallbacks(&mut self, env: Env) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        engine.clear_text_font_fallbacks();
        let _ = env;
        Ok(())
    }

    /// Returns the compact `fonts/1` introspection report.
    #[napi]
    pub fn fonts(&self, env: Env) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let report = engine.fonts_report();
        report
            .validate()
            .map_err(|error| internal_error(env, error.message().to_string()))?;
        to_json_value_checked(env, &report, engine.limits().max_output_bytes)
    }

    /// Returns the active resource limits as a complete camelCase object.
    #[napi]
    pub fn limits(&self, env: Env) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        to_json_value(env, &LimitsView::from(engine.limits()))
    }

    /// Replaces the active resource limits and clears the layout cache.
    #[napi]
    pub fn set_limits(&mut self, env: Env, limits: LimitsOptions) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        let next = apply_limits(env, &limits, engine.limits())?;
        engine.set_limits(next);
        Ok(())
    }

    /// Returns the compiled default resource limits.
    #[napi]
    pub fn default_limits(&self, env: Env) -> Result<serde_json::Value> {
        to_json_value(env, &LimitsView::from(&Limits::default()))
    }

    /// Resets the engine to the compiled default resource limits.
    #[napi]
    pub fn reset_limits(&mut self, env: Env) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        engine.reset_limits();
        Ok(())
    }

    /// Returns all named limits profiles with their complete limits objects.
    #[napi]
    pub fn limits_profiles(&self, env: Env) -> Result<serde_json::Value> {
        to_json_value(env, &limits_profiles_view())
    }

    /// Sets or clears the active TeX preamble.
    #[napi]
    pub fn set_preamble(&mut self, env: Env, preamble: String) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        let compiled = engine
            .compile_preamble(&preamble)
            .map_err(|error| error_from_info(env, error.info(None), Some(&preamble), None))?;
        engine.set_preamble(compiled);
        Ok(())
    }

    /// Returns machine-readable host capabilities.
    #[napi]
    pub fn capabilities(&self, env: Env) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let mut capabilities = engine
            .host_capabilities("node-napi")
            .with_output("svg")
            .with_output("pdf")
            .with_output("rgba")
            .with_output("canvas-commands")
            .with_output("mathml")
            .with_output("tex")
            .with_output("unicodemath")
            .with_output("omml")
            .with_output("speech")
            .with_output("inline-fragments");
        capabilities.thread_model = mathwright_core::ThreadModel {
            parallel_calls: true,
            serialized_access: true,
            notes:
                "Node addon shares one Mutex<Engine>; independent engines may run in worker threads"
                    .to_string(),
        };
        to_json_value_checked(env, &capabilities, engine.limits().max_output_bytes)
    }

    /// Parses input in any format and returns the parsed JSON envelope.
    #[napi]
    pub fn parse(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        options.reject_wrap(env, "parse")?;
        let format = resolve_format(env, format, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let parsed = engine
            .parse_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &engine).max_output_bytes;
        to_json_value_checked(env, &parsed, limit)
    }

    /// Inspects input in any format without rendering.
    #[napi]
    pub fn inspect(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        let format = resolve_format(env, format, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let limit = effective_limits(&options, &engine).max_output_bytes;
        if request.request.inspect.is_some() {
            let value = engine
                .inspect_request_json(input.as_bytes(), &request)
                .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
            check_value_output(env, &value, limit)?;
            Ok(value)
        } else {
            let inspection = engine
                .inspect_request(input.as_bytes(), &request)
                .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
            to_json_value_checked(env, &inspection, limit)
        }
    }

    /// Measures input in any format without rendering.
    #[napi]
    pub fn measure(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        let format = resolve_format(env, format, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let measurements = engine
            .measure_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &engine).max_output_bytes;
        to_json_value_checked(env, &measurements, limit)
    }

    /// Validates input in any format and returns a structured report.
    #[napi]
    pub fn validate(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        options.reject_wrap(env, "validate")?;
        let format = resolve_format(env, format, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let report = engine.validate_request(input.as_bytes(), &request);
        let limit = effective_limits(&options, &engine).max_output_bytes;
        to_json_value_checked(env, &report, limit)
    }

    /// Lays out any input format and returns Scene metrics and warnings in em.
    #[napi]
    pub fn layout(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        let format = resolve_format(env, None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let output = engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let value = serde_json::json!({
            "width": output.scene.width,
            "ascent": output.scene.ascent,
            "descent": output.scene.descent,
            "warnings": output.warnings,
        });
        let limit = effective_limits(&options, &engine).max_output_bytes;
        check_value_output(env, &value, limit)?;
        Ok(value)
    }

    /// Lays out any input format as self-contained breakable inline fragments.
    #[napi(js_name = "inlineFragments")]
    pub fn inline_fragments(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        options.reject_wrap(env, "inlineFragments")?;
        let format = resolve_format(env, format, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let fragments = engine
            .layout_inline_fragments_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &engine).max_output_bytes;
        let value = match inline_fragments_value(&fragments, &input) {
            Ok(value) => value,
            Err(message) => return Err(internal_error(env, message)),
        };
        to_json_value_checked(env, &value, limit)
    }

    /// Lays out any input format and returns `draw-commands/1` JSON.
    #[napi]
    pub fn scene_to_commands(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: Option<f64>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        let format = resolve_format(env, None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let px = render_px(env, px_per_em, &options, 1.0)?;
        let output = engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let paint = options.paint.unwrap_or(match options.color_mode {
            Some(ColorMode::CurrentColor) => DrawPaint::Theme,
            _ => DrawPaint::Resolved,
        });
        let draw_options = DrawOptions {
            px_per_em: px,
            default_color: options.default_color.unwrap_or(Color::BLACK),
            units: options.units.unwrap_or(DrawUnits::Px),
            paint,
            viewport: options.viewport,
            cull: options.cull,
            precision_digits: options.precision_digits.unwrap_or(6),
        };
        let commands = scene_to_commands_with_options(&output.scene, engine.fonts(), &draw_options)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &engine).max_output_bytes;
        to_json_value_checked(env, &commands, limit)
    }

    /// Lays out any input format and renders a self-contained SVG string with warnings.
    #[napi]
    pub fn render_svg(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: Option<f64>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        let format = resolve_format(env, None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let px = render_px(env, px_per_em, &options, 1.0)?;
        let output = engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let color_mode = options
            .color_mode
            .unwrap_or(if options.default_color.is_some() {
                ColorMode::Resolved
            } else {
                ColorMode::CurrentColor
            });
        let render_opts = RenderOptions {
            px_per_em: px,
            default_color: options.default_color.unwrap_or(Color::BLACK),
            viewport: options.viewport,
            color_mode,
        };
        let svg_options = SvgOptions {
            precision_digits: options.precision_digits.unwrap_or(3),
            include_title_tex: options.include_title_tex.unwrap_or(true),
            role_img_aria: options.role_img_aria.unwrap_or(true),
            background: options.background,
            color_mode,
            mode: SvgMode::PathOnly,
        };
        let svg = mathwright_render::render_scene(
            &output.scene,
            engine.fonts(),
            SvgBackend::new(svg_options),
            &render_opts,
        )
        .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &engine).max_output_bytes;
        check_output_limit(env, svg.len(), limit)?;
        let warnings = to_json_value(env, &output.warnings)?;
        Ok(serde_json::json!({ "svg": svg, "warnings": warnings }))
    }

    /// Parses any input format and returns a MathML Core element with warnings.
    #[napi(js_name = "renderMathMl")]
    pub fn render_mathml(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        options.reject_wrap(env, "renderMathml")?;
        let format = resolve_format(env, None, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let parsed = engine
            .parse_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let markup =
            mathwright_core::to_math_ml_document_with_display(&parsed.document, request.display);
        let limit = effective_limits(&options, &engine).max_output_bytes;
        check_output_limit(env, markup.len(), limit)?;
        let warnings = to_json_value(env, &parsed.diagnostics)?;
        Ok(serde_json::json!({ "mathml": markup, "warnings": warnings }))
    }

    /// Exports any input format to canonical TeX, UnicodeMath or OMML text with losses and warnings.
    #[napi]
    pub fn export_text(
        &self,
        env: Env,
        input: String,
        target: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        options.reject_wrap(env, "exportText")?;
        let format = resolve_format(env, None, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let target_text = target.as_deref().unwrap_or("tex");
        let target = TextExportFormat::parse(target_text).ok_or_else(|| {
            invalid_argument(
                env,
                format!(
                    "unsupported text export target {target_text:?}, expected tex, unicodemath or omml"
                ),
            )
        })?;
        let parsed = engine
            .parse_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let export_options = TextExportOptions {
            display: request.display,
        };
        let export = match target {
            TextExportFormat::Tex => to_tex_document(&parsed.document, &export_options),
            TextExportFormat::UnicodeMath => {
                to_unicode_math_document(&parsed.document, &export_options)
            }
            TextExportFormat::Omml => to_omml_document(&parsed.document, &export_options),
        };
        let value = serde_json::json!({
            "text": export.text,
            "format": export.format.as_str(),
            "losses": export.losses,
            "warnings": parsed.diagnostics,
        });
        let limit = effective_limits(&options, &engine).max_output_bytes;
        to_json_value_checked(env, &value, limit)
    }

    /// Builds a neutral `speech/1` plan and basic English speech text.
    #[napi]
    pub fn speech(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        options.reject_wrap(env, "speech")?;
        let format = resolve_format(env, None, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let parsed = engine
            .parse_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let document = mathwright_speech::to_speech_document(&parsed.document);
        document
            .validate()
            .map_err(|error| internal_error(env, error.message().to_string()))?;
        let text = mathwright_speech::to_english_text(&document);
        let value = serde_json::json!({
            "text": text,
            "document": document,
            "warnings": parsed.diagnostics,
        });
        let limit = effective_limits(&options, &engine).max_output_bytes;
        to_json_value_checked(env, &value, limit)
    }

    /// Lays out any input format and renders straight RGBA pixels with metadata and warnings.
    #[napi]
    pub fn render_rgba(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: Option<f64>,
    ) -> Result<RgbaResult> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        let format = resolve_format(env, None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let px = render_px(env, px_per_em, &options, 1.0)?;
        let output = engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let limits = effective_limits(&options, &engine);
        let render_opts = RenderOptions {
            px_per_em: px,
            default_color: options.default_color.unwrap_or(Color::BLACK),
            viewport: options.viewport,
            color_mode: options.color_mode.unwrap_or(ColorMode::Resolved),
        };
        let image = mathwright_render::render_scene(
            &output.scene,
            engine.fonts(),
            RasterBackend::new(raster_options(&options, &limits)),
            &render_opts,
        )
        .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        check_output_limit(env, image.data.len(), limits.max_output_bytes)?;
        let warnings = to_json_value(env, &output.warnings)?;
        Ok(RgbaResult {
            width: image.width,
            height: image.height,
            row_stride: image.row_stride,
            pixel_format: image.pixel_format,
            color_space: image.color_space,
            premultiplied: image.premultiplied,
            data: Uint8Array::from(image.data),
            warnings,
        })
    }

    /// Lays out any input format and returns a complete vector PDF document.
    #[napi]
    pub fn render_pdf(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        pt_per_em: Option<f64>,
    ) -> Result<Buffer> {
        let engine = lock_engine(env, &self.engine)?;
        let options = parse_host_options(env, opts.as_ref(), engine.limits())?;
        let format = resolve_format(env, None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let pt_per_em = pt_per_em.unwrap_or(24.0);
        if !(pt_per_em.is_finite() && pt_per_em > 0.0) {
            return Err(invalid_argument(env, "ptPerEm must be finite and positive"));
        }
        if options.color_mode == Some(ColorMode::CurrentColor) {
            return Err(invalid_argument(
                env,
                "PDF backend requires resolved colors; currentColor is not supported",
            ));
        }
        if options.viewport.is_some() {
            return Err(invalid_argument(
                env,
                "PDF backend does not support viewport clipping",
            ));
        }
        let output = engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let mut pdf_options = PdfOptions {
            pt_per_em,
            default_color: options.default_color.unwrap_or(Color::BLACK),
            background: options.background,
            title: options.title.clone(),
            ..PdfOptions::default()
        };
        if let Some(precision) = options.precision_digits {
            pdf_options.precision_digits = precision;
        }
        if let Some(padding) = options.padding_pt {
            pdf_options.padding_pt = padding;
        }
        let bytes = mathwright_pdf::render_pdf(&output.scene, engine.fonts(), &pdf_options)
            .map_err(|error| engine_error(env, &error, &input, options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &engine).max_output_bytes;
        check_output_limit(env, bytes.len(), limit)?;
        Ok(bytes.into())
    }

    /// Clears the layout cache.
    #[napi]
    pub fn clear_cache(&self) {
        if let Ok(engine) = self.engine.lock() {
            engine.clear_cache();
        }
    }
}

/// Returns the adapter version string.
#[napi]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Returns the Node adapter ABI version.
#[napi]
pub fn abi_version() -> u32 {
    MW_ABI_VERSION
}
