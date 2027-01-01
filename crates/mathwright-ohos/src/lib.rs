//! OpenHarmony N-API adapter for Mathwright.
//!
//! The module name is `mathwright_ohos` and the built library is `libmathwright_ohos.so`.
//! Errors are thrown as JS `Error` instances named `MathwrightError` with structured properties.
//! The module must never be unloaded because OHOS emulated TLS makes `dlclose` of a Rust library crash.
//! `dispose()` only clears the layout cache.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
#![allow(clippy::result_large_err)]

use std::sync::{Arc, Mutex};

use mathwright_core::{
    Diagnostic, DiagnosticStage, Engine, ErrorInfo, ErrorKind, InputFormat, InspectionFilter,
    LayoutRequestOptions, Limits, LimitsProfile, MathwrightError, RequestOptions, TextExportFormat,
    TextExportOptions, WrapAlign, WrapOptions, parse_input_format, to_omml_document,
    to_tex_document, to_unicode_math_document,
};
use mathwright_raster::{RasterBackend, RasterOptions, RgbaBuf, encode_png};
use mathwright_render::{
    ColorMode, DrawOptions, DrawPaint, DrawUnits, Rect, RenderOptions,
    scene_to_commands_with_options,
};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgMode, SvgOptions};
use napi_derive_ohos::napi;
use napi_ohos::bindgen_prelude::*;
use napi_ohos::{Env, Error, Result, Status, Task};
use serde::Serialize;

const MW_ABI_VERSION: u32 = 1;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
const HOST_CANCELLED_STATUS: u32 = 0;
const HOST_CANCELLED_KIND: &str = "host_cancelled";
const HOST_CANCELLED_CODE: &str = "cancelled";
const HOST_CANCELLED_STAGE: &str = "host";

type CoreResult<T> = std::result::Result<T, ErrorInfo>;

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
    env: &Env,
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
                let mut span_object = Object::new(env)?;
                span_object.set_named_property("start", start)?;
                span_object.set_named_property("end", end)?;
                object.set_named_property("span", span_object)?;
                let mut byte_span = Object::new(env)?;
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
    match build().and_then(|object| (&object).into_unknown(env)) {
        Ok(unknown) => Error::from(unknown),
        Err(_) => Error::new(Status::GenericFailure, message),
    }
}

fn host_cancelled_error(env: &Env, message: &str) -> Error {
    let message = message.to_string();
    let build = || -> Result<Object<'_>> {
        let mut object = env.create_error(Error::new(Status::GenericFailure, message.clone()))?;
        object.set_named_property("name", "MathwrightError")?;
        object.set_named_property("status", HOST_CANCELLED_STATUS)?;
        object.set_named_property("kind", HOST_CANCELLED_KIND)?;
        object.set_named_property("code", HOST_CANCELLED_CODE)?;
        object.set_named_property("stage", HOST_CANCELLED_STAGE)?;
        object.set_named_property("line", Option::<u32>::None)?;
        object.set_named_property("column", Option::<u32>::None)?;
        object.set_named_property("span", serde_json::Value::Null)?;
        object.set_named_property("byte_span", serde_json::Value::Null)?;
        object.set_named_property("format", serde_json::Value::Null)?;
        object.set_named_property("path", serde_json::Value::Null)?;
        object.set_named_property("details", serde_json::Value::Null)?;
        Ok(object)
    };
    match build().and_then(|object| (&object).into_unknown(env)) {
        Ok(unknown) => Error::from(unknown),
        Err(_) => Error::new(Status::GenericFailure, message),
    }
}

fn math_error(error: &MathwrightError) -> ErrorInfo {
    error.info(None)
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

fn check_output_limit(actual: usize, limit: u64) -> CoreResult<()> {
    if actual as u64 > limit {
        return Err(output_limit_error(limit, actual));
    }
    Ok(())
}

fn parse_format(format: Option<&str>, fallback: InputFormat) -> CoreResult<InputFormat> {
    match format {
        None => Ok(fallback),
        Some(text) => parse_input_format(text).map_err(ErrorInfo::invalid_argument),
    }
}

fn to_json_value<T: serde::Serialize>(value: &T) -> CoreResult<serde_json::Value> {
    serde_json::to_value(value).map_err(|error| {
        ErrorInfo::new(
            ErrorKind::Internal,
            DiagnosticStage::Host,
            error.to_string(),
        )
    })
}

fn inline_fragments_value(
    fragments: &mathwright_core::InlineFragments,
    input: &str,
) -> CoreResult<serde_json::Value> {
    let mut value = serde_json::to_value(fragments).map_err(|error| {
        ErrorInfo::new(
            ErrorKind::Internal,
            DiagnosticStage::Host,
            error.to_string(),
        )
    })?;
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
    value: &T,
    limit: u64,
) -> CoreResult<serde_json::Value> {
    let bytes = serde_json::to_vec(value).map_err(|error| {
        ErrorInfo::new(
            ErrorKind::Internal,
            DiagnosticStage::Host,
            error.to_string(),
        )
    })?;
    check_output_limit(bytes.len(), limit)?;
    serde_json::from_slice(&bytes).map_err(|error| {
        ErrorInfo::new(
            ErrorKind::Internal,
            DiagnosticStage::Host,
            error.to_string(),
        )
    })
}

fn check_value_output(value: &serde_json::Value, limit: u64) -> CoreResult<()> {
    let bytes = serde_json::to_vec(value).map_err(|error| {
        ErrorInfo::new(
            ErrorKind::Internal,
            DiagnosticStage::Host,
            error.to_string(),
        )
    })?;
    check_output_limit(bytes.len(), limit)
}

fn lock_engine(engine: &Mutex<Engine>) -> CoreResult<std::sync::MutexGuard<'_, Engine>> {
    engine.lock().map_err(|_| {
        ErrorInfo::new(
            ErrorKind::Internal,
            DiagnosticStage::Host,
            "engine lock poisoned",
        )
    })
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

fn limit_value(field: &str, value: Option<f64>, fallback: u64) -> CoreResult<u64> {
    match value {
        None => Ok(fallback),
        Some(value) => {
            if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value > MAX_SAFE_INTEGER
            {
                return Err(ErrorInfo::invalid_argument(format!(
                    "limit {field} must be a non-negative safe integer"
                )));
            }
            Ok(value as u64)
        }
    }
}

fn apply_limits(opts: &LimitsOptions, base: &Limits) -> CoreResult<Limits> {
    Ok(Limits {
        max_input_bytes: limit_value("maxInputBytes", opts.max_input_bytes, base.max_input_bytes)?,
        max_scene_items: limit_value("maxSceneItems", opts.max_scene_items, base.max_scene_items)?,
        max_recursion_depth: limit_value(
            "maxRecursionDepth",
            opts.max_recursion_depth,
            base.max_recursion_depth,
        )?,
        max_depth: limit_value("maxDepth", opts.max_depth, base.max_depth)?,
        max_nodes: limit_value("maxNodes", opts.max_nodes, base.max_nodes)?,
        max_source_map_entries: limit_value(
            "maxSourceMapEntries",
            opts.max_source_map_entries,
            base.max_source_map_entries,
        )?,
        max_fonts: limit_value("maxFonts", opts.max_fonts, base.max_fonts)?,
        max_font_bytes: limit_value("maxFontBytes", opts.max_font_bytes, base.max_font_bytes)?,
        max_grid_rows: limit_value("maxGridRows", opts.max_grid_rows, base.max_grid_rows)?,
        max_grid_columns: limit_value(
            "maxGridColumns",
            opts.max_grid_columns,
            base.max_grid_columns,
        )?,
        max_output_bytes: limit_value(
            "maxOutputBytes",
            opts.max_output_bytes,
            base.max_output_bytes,
        )?,
        max_assembly_extenders: limit_value(
            "maxAssemblyExtenders",
            opts.max_assembly_extenders,
            base.max_assembly_extenders,
        )?,
        max_dimension_px: limit_value(
            "maxDimensionPx",
            opts.max_dimension_px,
            base.max_dimension_px,
        )?,
        max_pixels: limit_value("maxPixels", opts.max_pixels, base.max_pixels)?,
        max_font_size_px: limit_value(
            "maxFontSizePx",
            opts.max_font_size_px,
            base.max_font_size_px,
        )?,
        max_cache_entries: limit_value(
            "maxCacheEntries",
            opts.max_cache_entries,
            base.max_cache_entries,
        )?,
    })
}

fn parse_color(field: &str, value: &str) -> CoreResult<Color> {
    Color::parse_hex(value)
        .ok_or_else(|| ErrorInfo::invalid_argument(format!("invalid {field} color {value:?}")))
}

fn parse_color_mode(value: &str) -> CoreResult<ColorMode> {
    match value {
        "resolved" => Ok(ColorMode::Resolved),
        "currentColor" | "current_color" => Ok(ColorMode::CurrentColor),
        other => Err(ErrorInfo::invalid_argument(format!(
            "unknown colorMode {other:?}, expected resolved or currentColor"
        ))),
    }
}

fn parse_units(value: &str) -> CoreResult<DrawUnits> {
    match value {
        "px" => Ok(DrawUnits::Px),
        "em" => Ok(DrawUnits::Em),
        other => Err(ErrorInfo::invalid_argument(format!(
            "unknown draw units {other:?}, expected px or em"
        ))),
    }
}

fn parse_paint(value: &str) -> CoreResult<DrawPaint> {
    match value {
        "resolved" => Ok(DrawPaint::Resolved),
        "theme" => Ok(DrawPaint::Theme),
        other => Err(ErrorInfo::invalid_argument(format!(
            "unknown draw paint {other:?}, expected resolved or theme"
        ))),
    }
}

fn parse_viewport(value: &ViewportOptions) -> CoreResult<Rect> {
    let x = value
        .x
        .ok_or_else(|| ErrorInfo::invalid_argument("viewport requires x"))?;
    let y = value
        .y
        .ok_or_else(|| ErrorInfo::invalid_argument("viewport requires y"))?;
    let width = value
        .width
        .ok_or_else(|| ErrorInfo::invalid_argument("viewport requires width"))?;
    let height = value
        .height
        .ok_or_else(|| ErrorInfo::invalid_argument("viewport requires height"))?;
    if !(x.is_finite()
        && y.is_finite()
        && width.is_finite()
        && height.is_finite()
        && width > 0.0
        && height > 0.0)
    {
        return Err(ErrorInfo::invalid_argument(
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

    fn reject_wrap(&self, operation: &str) -> CoreResult<()> {
        if self.wrap.is_some() {
            return Err(ErrorInfo::invalid_argument(format!(
                "{operation} does not lay out math and rejects wrapWidth or wrapAlign"
            )));
        }
        Ok(())
    }
}

fn parse_host_options(
    opts: Option<&LayoutOptions>,
    engine_limits: &Limits,
) -> CoreResult<HostOptions> {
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
        });
    };
    let format = match opts.format.as_deref() {
        Some(text) => Some(parse_input_format(text).map_err(ErrorInfo::invalid_argument)?),
        None => None,
    };
    let limits = match opts.limits.as_ref() {
        Some(limits) => Some(apply_limits(limits, engine_limits)?),
        None => None,
    };
    let wrap_align = match opts.wrap_align.as_deref() {
        Some(text) => Some(
            WrapAlign::parse(text)
                .ok_or_else(|| ErrorInfo::invalid_argument("wrapAlign must be left or center"))?,
        ),
        None => None,
    };
    let wrap = match (opts.wrap_width, wrap_align) {
        (Some(width), align) => Some(
            WrapOptions::from_em_with_align(width, align.unwrap_or_default()).ok_or_else(|| {
                ErrorInfo::invalid_argument(
                    "wrapWidth must be finite, positive and representable in em hundredths",
                )
            })?,
        ),
        (None, Some(_)) => return Err(ErrorInfo::invalid_argument("wrapAlign requires wrapWidth")),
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
        Some(text) => Some(parse_color("default", text)?),
        None => None,
    };
    let color_mode = match opts.color_mode.as_deref() {
        Some(text) => Some(parse_color_mode(text)?),
        None => None,
    };
    let background = match opts.background.as_deref() {
        Some(text) => Some(parse_color("background", text)?),
        None => None,
    };
    let precision_digits = opts.precision_digits.map(|value| value.min(6) as u8);
    let include_title_tex = opts.include_title_tex.or(opts.include_title);
    let units = match opts.units.as_deref() {
        Some(text) => Some(parse_units(text)?),
        None => None,
    };
    let paint = match opts.paint.as_deref() {
        Some(text) => Some(parse_paint(text)?),
        None => None,
    };
    let viewport = match opts.viewport.as_ref() {
        Some(value) => Some(parse_viewport(value)?),
        None => None,
    };
    if let Some(px_per_em) = opts.px_per_em
        && !(px_per_em.is_finite() && px_per_em > 0.0)
    {
        return Err(ErrorInfo::invalid_argument(
            "pxPerEm must be finite and positive",
        ));
    }
    if let Some(mode) = opts.mode.as_deref()
        && mode != "path"
    {
        return Err(ErrorInfo::invalid_argument(format!(
            "unsupported SVG mode {mode:?}, expected path"
        )));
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
    })
}

fn resolve_format(
    explicit: Option<&str>,
    options: &HostOptions,
    default_format: InputFormat,
) -> CoreResult<InputFormat> {
    parse_format(explicit, options.format.unwrap_or(default_format))
}

fn resolve_own_format(
    explicit: Option<&str>,
    options: &HostOptions,
    default_format: InputFormat,
) -> CoreResult<InputFormat> {
    match explicit {
        Some(text) => parse_input_format(text).map_err(ErrorInfo::invalid_argument),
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

fn render_px(positional: Option<f64>, options: &HostOptions, fallback: f64) -> CoreResult<f64> {
    let px_per_em = options.px_per_em.or(positional).unwrap_or(fallback);
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(ErrorInfo::invalid_argument(
            "pxPerEm must be finite and positive",
        ));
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

/// Shared request, render and draw options passed from ArkTS.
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
    /// SVG mode; only `path` is supported.
    pub mode: Option<String>,
}

/// RGBA raster output with metadata and warnings.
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

fn draw_commands_json(commands: &mathwright_render::DrawCommands) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    object.insert(
        "schema_version".to_string(),
        serde_json::Value::String(commands.schema_version.clone()),
    );
    object.insert(
        "units".to_string(),
        serde_json::Value::String(commands.units.as_str().to_string()),
    );
    object.insert(
        "paint".to_string(),
        serde_json::Value::String(commands.paint.as_str().to_string()),
    );
    if let Some(px_per_em) = commands.px_per_em {
        object.insert("px_per_em".to_string(), serde_json::json!(px_per_em));
    }
    object.insert("width".to_string(), serde_json::json!(commands.width));
    object.insert("height".to_string(), serde_json::json!(commands.height));
    object.insert("ascent".to_string(), serde_json::json!(commands.ascent));
    object.insert("descent".to_string(), serde_json::json!(commands.descent));
    let items = commands
        .items
        .iter()
        .map(|item| {
            let mut entry = serde_json::Map::new();
            entry.insert("d".to_string(), serde_json::Value::String(item.d.clone()));
            if let Some(fill) = &item.fill {
                entry.insert("fill".to_string(), serde_json::Value::String(fill.clone()));
            }
            if let Some(stroke) = &item.stroke {
                entry.insert(
                    "stroke".to_string(),
                    serde_json::Value::String(stroke.clone()),
                );
            }
            if let Some(stroke_width) = item.stroke_width {
                entry.insert("stroke_width".to_string(), serde_json::json!(stroke_width));
            }
            serde_json::Value::Object(entry)
        })
        .collect();
    object.insert("items".to_string(), serde_json::Value::Array(items));
    serde_json::Value::Object(object)
}

fn encode_base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        out.push(ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[allow(clippy::large_enum_variant)]
enum RenderFailure {
    Cancelled,
    Core(ErrorInfo),
}

fn render_rgba_inner(
    engine: &Mutex<Engine>,
    input: &str,
    options: &HostOptions,
    format: InputFormat,
    px_per_em: f64,
    expected_generation: Option<u32>,
) -> std::result::Result<(RgbaBuf, Vec<Diagnostic>), RenderFailure> {
    let request = options.layout_request(format);
    let px = render_px(Some(px_per_em), options, 1.0).map_err(RenderFailure::Core)?;
    let guard = lock_engine(engine).map_err(RenderFailure::Core)?;
    if let Some(generation) = expected_generation
        && guard.fonts().version() != generation
    {
        return Err(RenderFailure::Cancelled);
    }
    let output = guard
        .layout_request(input.as_bytes(), &request)
        .map_err(|error| RenderFailure::Core(math_error(&error)))?;
    let limits = effective_limits(options, &guard);
    let render_opts = RenderOptions {
        px_per_em: px,
        default_color: options.default_color.unwrap_or(Color::BLACK),
        viewport: options.viewport,
        color_mode: options.color_mode.unwrap_or(ColorMode::Resolved),
    };
    let image = mathwright_render::render_scene(
        &output.scene,
        guard.fonts(),
        RasterBackend::new(raster_options(options, &limits)),
        &render_opts,
    )
    .map_err(|error| RenderFailure::Core(math_error(&error)))?;
    check_output_limit(image.data.len(), limits.max_output_bytes).map_err(RenderFailure::Core)?;
    Ok((image, output.warnings))
}

/// Worker task for asynchronous RGBA rendering.
pub struct RenderRgbaTask {
    engine: Arc<Mutex<Engine>>,
    input: String,
    options: HostOptions,
    format: InputFormat,
    px_per_em: f64,
    generation: u32,
    error_info: Option<ErrorInfo>,
    cancelled: bool,
}

impl Task for RenderRgbaTask {
    type Output = (RgbaBuf, Vec<Diagnostic>);
    type JsValue = RgbaResult;

    fn compute(&mut self) -> Result<Self::Output> {
        match render_rgba_inner(
            &self.engine,
            &self.input,
            &self.options,
            self.format,
            self.px_per_em,
            Some(self.generation),
        ) {
            Ok(output) => Ok(output),
            Err(RenderFailure::Cancelled) => {
                self.cancelled = true;
                Err(Error::new(Status::GenericFailure, "cancelled"))
            }
            Err(RenderFailure::Core(info)) => {
                let message = format!("MW:{}:{}", info.status_code(), info.message);
                self.error_info = Some(info);
                Err(Error::new(Status::GenericFailure, message))
            }
        }
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        let (image, warnings) = output;
        let warnings = serde_json::to_value(&warnings)
            .map_err(|error| Error::new(Status::GenericFailure, error.to_string()))?;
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

    fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
        if self.cancelled {
            return Err(host_cancelled_error(&env, "render cancelled"));
        }
        match self.error_info.take() {
            Some(info) => Err(error_from_info(
                &env,
                info,
                Some(&self.input),
                self.options.preamble.as_deref(),
            )),
            None => Err(err),
        }
    }
}

fn build_capabilities(engine: &Engine) -> mathwright_core::Capabilities {
    let mut capabilities = engine
        .host_capabilities("ohos")
        .with_output("svg")
        .with_output("png")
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
        notes: "ArkTS calls share one Arc<Mutex<Engine>>; async RGBA work runs on a worker thread"
            .to_string(),
    };
    capabilities
}

/// OpenHarmony engine wrapper exposed to ArkTS.
#[napi]
pub struct MathwrightEngine {
    engine: Arc<Mutex<Engine>>,
}

#[napi]
impl MathwrightEngine {
    /// Creates an engine with the given options.
    #[napi(constructor)]
    pub fn new(opts: Option<EngineOptions>) -> Self {
        let mut engine = Engine::new();
        if let Some(cache_entries) = opts.and_then(|value| value.cache_entries) {
            let limits = Limits {
                max_cache_entries: u64::from(cache_entries),
                ..Limits::default()
            };
            engine.set_limits(limits);
        }
        MathwrightEngine {
            engine: Arc::new(Mutex::new(engine)),
        }
    }

    /// Registers an OpenType math font from an ArrayBuffer or Uint8Array.
    pub fn register_font(&mut self, env: Env, name: String, data: Uint8Array) -> Result<u32> {
        (|| -> CoreResult<u32> {
            let bytes: Arc<[u8]> = Arc::from(&data[..]);
            let mut engine = lock_engine(&self.engine)?;
            let id = engine
                .register_math_font(&name, bytes)
                .map_err(|error| math_error(&error))?;
            if engine.fonts().default_math_id().is_none() {
                engine
                    .set_default_math_font(id)
                    .map_err(|error| math_error(&error))?;
            }
            Ok(id)
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Sets the default math font by id.
    pub fn set_default_math_font(&mut self, env: Env, id: u32) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            engine
                .set_default_math_font(id)
                .map_err(|error| math_error(&error))
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Adds a text font to the end of the fallback chain.
    pub fn add_text_font_fallback(&mut self, env: Env, id: u32) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            engine
                .add_text_font_fallback(id)
                .map_err(|error| math_error(&error))
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Replaces the explicit text font fallback chain.
    pub fn set_text_font_fallbacks(&mut self, env: Env, ids: Vec<u32>) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            engine
                .set_text_font_fallbacks(&ids)
                .map_err(|error| math_error(&error))
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Clears the explicit text font fallback chain.
    pub fn clear_text_font_fallbacks(&mut self) {
        if let Ok(mut engine) = self.engine.lock() {
            engine.clear_text_font_fallbacks();
        }
    }

    /// Returns the compact `fonts/1` introspection report.
    pub fn fonts(&self, env: Env) -> Result<serde_json::Value> {
        (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let report = engine.fonts_report();
            report.validate().map_err(|error| {
                ErrorInfo::new(
                    ErrorKind::Ir,
                    DiagnosticStage::Font,
                    error.message().to_string(),
                )
            })?;
            to_json_value_checked(&report, engine.limits().max_output_bytes)
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Returns the active resource limits as a complete camelCase object.
    pub fn limits(&self, env: Env) -> Result<serde_json::Value> {
        (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            to_json_value(&LimitsView::from(engine.limits()))
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Replaces the active resource limits and clears the layout cache.
    pub fn set_limits(&mut self, env: Env, limits: LimitsOptions) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            let next = apply_limits(&limits, engine.limits())?;
            engine.set_limits(next);
            Ok(())
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Returns the compiled default resource limits.
    pub fn default_limits(&self, env: Env) -> Result<serde_json::Value> {
        to_json_value(&LimitsView::from(&Limits::default()))
            .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Resets the engine to the compiled default resource limits.
    pub fn reset_limits(&mut self, env: Env) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            engine.reset_limits();
            Ok(())
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Returns all named limits profiles with their complete limits objects.
    pub fn limits_profiles(&self, env: Env) -> Result<serde_json::Value> {
        to_json_value(&limits_profiles_view())
            .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Sets or clears the active TeX preamble.
    pub fn set_preamble(&mut self, env: Env, preamble: String) -> Result<()> {
        let result = (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            let compiled = engine
                .compile_preamble(&preamble)
                .map_err(|error| math_error(&error))?;
            engine.set_preamble(compiled);
            Ok(())
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&preamble), None))
    }

    /// Registers a text font used by `\text{}` shaping and returns its id.
    pub fn register_text_font(&mut self, env: Env, name: String, data: Uint8Array) -> Result<u32> {
        (|| -> CoreResult<u32> {
            let bytes: Arc<[u8]> = Arc::from(&data[..]);
            let mut engine = lock_engine(&self.engine)?;
            let id = engine
                .register_text_font(&name, bytes)
                .map_err(|error| math_error(&error))?;
            if engine.fonts().default_text_font_id().is_none() {
                engine
                    .set_default_text_font(id)
                    .map_err(|error| math_error(&error))?;
            }
            Ok(id)
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Selects the default text font by id.
    pub fn set_default_text_font(&mut self, env: Env, id: u32) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            engine
                .set_default_text_font(id)
                .map_err(|error| math_error(&error))
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Returns machine-readable host capabilities as an object.
    pub fn capabilities(&self, env: Env) -> Result<serde_json::Value> {
        (|| -> CoreResult<serde_json::Value> {
            let guard = lock_engine(&self.engine)?;
            let capabilities = build_capabilities(&guard);
            to_json_value_checked(&capabilities, guard.limits().max_output_bytes)
        })()
        .map_err(|info| error_from_info(&env, info, None, None))
    }

    /// Parses text in any supported format and returns the parsed envelope.
    pub fn parse(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            options.reject_wrap("parse")?;
            preamble = options.preamble.clone();
            let format = resolve_own_format(format.as_deref(), &options, InputFormat::Tex)?;
            let request = options.request(format);
            let parsed = engine
                .parse_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
            let limit = effective_limits(&options, &engine).max_output_bytes;
            to_json_value_checked(&parsed, limit)
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Inspects text in any supported format without rendering.
    pub fn inspect(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            preamble = options.preamble.clone();
            let format = resolve_own_format(format.as_deref(), &options, InputFormat::Tex)?;
            let request = options.layout_request(format);
            let limit = effective_limits(&options, &engine).max_output_bytes;
            if request.request.inspect.is_some() {
                let value = engine
                    .inspect_request_json(input.as_bytes(), &request)
                    .map_err(|error| math_error(&error))?;
                check_value_output(&value, limit)?;
                Ok(value)
            } else {
                let inspection = engine
                    .inspect_request(input.as_bytes(), &request)
                    .map_err(|error| math_error(&error))?;
                to_json_value_checked(&inspection, limit)
            }
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Measures text in any supported format without rendering.
    pub fn measure(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            preamble = options.preamble.clone();
            let format = resolve_own_format(format.as_deref(), &options, InputFormat::Tex)?;
            let request = options.layout_request(format);
            let measurements = engine
                .measure_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
            let limit = effective_limits(&options, &engine).max_output_bytes;
            to_json_value_checked(&measurements, limit)
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Validates text in any supported format and returns a validation report.
    pub fn validate(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            options.reject_wrap("validate")?;
            preamble = options.preamble.clone();
            let format = resolve_own_format(format.as_deref(), &options, InputFormat::Tex)?;
            let request = options.request(format);
            let report = engine.validate_request(input.as_bytes(), &request);
            let limit = effective_limits(&options, &engine).max_output_bytes;
            to_json_value_checked(&report, limit)
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Lays out any input format and returns Scene metrics and warnings in em.
    pub fn layout(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let request = options.layout_request(format);
            let output = engine
                .layout_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
            let value = serde_json::json!({
                "width": output.scene.width,
                "ascent": output.scene.ascent,
                "descent": output.scene.descent,
                "warnings": output.warnings,
            });
            let limit = effective_limits(&options, &engine).max_output_bytes;
            check_value_output(&value, limit)?;
            Ok(value)
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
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
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            options.reject_wrap("inlineFragments")?;
            preamble = options.preamble.clone();
            let format = resolve_format(format.as_deref(), &options, InputFormat::Tex)?;
            let request = options.layout_request(format);
            let fragments = engine
                .layout_inline_fragments_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
            let limit = effective_limits(&options, &engine).max_output_bytes;
            let value = inline_fragments_value(&fragments, &input)?;
            check_value_output(&value, limit)?;
            Ok(value)
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Lays out any input format and returns `draw-commands/1` JSON.
    pub fn scene_to_commands(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: Option<f64>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let request = options.layout_request(format);
            let px = render_px(px_per_em, &options, 1.0)?;
            let output = engine
                .layout_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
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
            let commands =
                scene_to_commands_with_options(&output.scene, engine.fonts(), &draw_options)
                    .map_err(|error| math_error(&error))?;
            let limit = effective_limits(&options, &engine).max_output_bytes;
            let value = draw_commands_json(&commands);
            check_value_output(&value, limit)?;
            Ok(value)
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Lays out any input format and renders a self-contained SVG string with warnings.
    pub fn render_svg(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: Option<f64>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let request = options.layout_request(format);
            let px = render_px(px_per_em, &options, 1.0)?;
            let output = engine
                .layout_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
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
            .map_err(|error| math_error(&error))?;
            let limit = effective_limits(&options, &engine).max_output_bytes;
            check_output_limit(svg.len(), limit)?;
            let warnings = to_json_value(&output.warnings)?;
            Ok(serde_json::json!({ "svg": svg, "warnings": warnings }))
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Parses any input format and returns a MathML Core element with warnings.
    #[napi(js_name = "renderMathMl")]
    pub fn render_mathml(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            options.reject_wrap("renderMathml")?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let request = options.request(format);
            let parsed = engine
                .parse_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
            let markup = mathwright_core::to_math_ml_document_with_display(
                &parsed.document,
                request.display,
            );
            let limit = effective_limits(&options, &engine).max_output_bytes;
            check_output_limit(markup.len(), limit)?;
            let warnings = to_json_value(&parsed.diagnostics)?;
            Ok(serde_json::json!({ "mathml": markup, "warnings": warnings }))
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Exports any input format to canonical TeX, UnicodeMath or OMML with losses and warnings.
    pub fn export_text(
        &self,
        env: Env,
        input: String,
        target: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            options.reject_wrap("exportText")?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let request = options.request(format);
            let target_text = target.as_deref().unwrap_or("tex");
            let target = TextExportFormat::parse(target_text).ok_or_else(|| {
                ErrorInfo::invalid_argument(format!(
                    "unsupported text export target {target_text:?}, expected tex, unicodemath or omml"
                ))
            })?;
            let parsed = engine
                .parse_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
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
            check_value_output(&value, limit)?;
            Ok(value)
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Builds a neutral `speech/1` plan and basic English speech text.
    pub fn speech(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            options.reject_wrap("speech")?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let request = options.request(format);
            let parsed = engine
                .parse_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
            let document = mathwright_speech::to_speech_document(&parsed.document);
            document.validate().map_err(|error| {
                ErrorInfo::new(
                    ErrorKind::Internal,
                    DiagnosticStage::Host,
                    error.message().to_string(),
                )
            })?;
            let text = mathwright_speech::to_english_text(&document);
            let value = serde_json::json!({
                "text": text,
                "document": document,
                "warnings": parsed.diagnostics,
            });
            let limit = effective_limits(&options, &engine).max_output_bytes;
            check_value_output(&value, limit)?;
            Ok(value)
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Lays out any input format and renders straight RGBA pixels with metadata and warnings.
    pub fn render_rgba(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: Option<f64>,
    ) -> Result<RgbaResult> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<RgbaResult> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let px = render_px(px_per_em, &options, 1.0)?;
            drop(engine);
            let (image, warnings) =
                render_rgba_inner(&self.engine, &input, &options, format, px, None).map_err(
                    |failure| match failure {
                        RenderFailure::Cancelled => {
                            ErrorInfo::invalid_argument("unexpected cancellation")
                        }
                        RenderFailure::Core(info) => info,
                    },
                )?;
            let warnings = to_json_value(&warnings)?;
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
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Lays out any input format and renders RGBA pixels on a worker thread as a Promise.
    pub fn render_rgba_async(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: Option<f64>,
    ) -> Result<AsyncTask<RenderRgbaTask>> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<AsyncTask<RenderRgbaTask>> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let px = render_px(px_per_em, &options, 1.0)?;
            let generation = engine.fonts().version();
            Ok(AsyncTask::new(RenderRgbaTask {
                engine: Arc::clone(&self.engine),
                input: input.clone(),
                options,
                format,
                px_per_em: px,
                generation,
                error_info: None,
                cancelled: false,
            }))
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Lays out any input format and returns a PNG data URI with warnings.
    pub fn render_png_data_uri(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: Option<f64>,
    ) -> Result<serde_json::Value> {
        let mut preamble: Option<String> = None;
        let result = (|| -> CoreResult<serde_json::Value> {
            let engine = lock_engine(&self.engine)?;
            let options = parse_host_options(opts.as_ref(), engine.limits())?;
            preamble = options.preamble.clone();
            let format = resolve_format(None, &options, InputFormat::Tex)?;
            let request = options.layout_request(format);
            let px = render_px(px_per_em, &options, 1.0)?;
            let output = engine
                .layout_request(input.as_bytes(), &request)
                .map_err(|error| math_error(&error))?;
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
            .map_err(|error| math_error(&error))?;
            let png = encode_png(&image).map_err(|error| math_error(&error))?;
            check_output_limit(png.len(), limits.max_output_bytes)?;
            let warnings = to_json_value(&output.warnings)?;
            let data_uri = format!("data:image/png;base64,{}", encode_base64(&png));
            Ok(serde_json::json!({ "dataUri": data_uri, "warnings": warnings }))
        })();
        result.map_err(|info| error_from_info(&env, info, Some(&input), preamble.as_deref()))
    }

    /// Clears the layout cache without releasing the engine handle.
    pub fn clear_cache(&self) {
        if let Ok(guard) = self.engine.lock() {
            guard.clear_cache();
        }
    }

    /// Clears the layout cache. The shared library stays loaded for the whole process.
    pub fn dispose(&mut self) {
        if let Ok(guard) = self.engine.lock() {
            guard.clear_cache();
        }
    }
}

/// Returns the adapter version string.
#[napi]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Returns the adapter ABI version.
#[napi]
pub fn abi_version() -> u32 {
    MW_ABI_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_offsets_convert_multibyte_input() {
        assert_eq!(utf16_offset("é", 2), 1);
        assert_eq!(utf16_offset("aé", 3), 2);
        assert_eq!(utf16_offset("😀", 4), 2);
        assert_eq!(utf16_offset("é", 1), 0);
    }

    #[test]
    fn limits_partial_merge_and_literal_zero() {
        let base = Limits::default();
        let opts = LimitsOptions {
            max_cache_entries: Some(7.0),
            max_output_bytes: Some(0.0),
            ..LimitsOptions::default()
        };
        let next = apply_limits(&opts, &base).unwrap();
        assert_eq!(next.max_cache_entries, 7);
        assert_eq!(next.max_output_bytes, 0);
        assert_eq!(next.max_input_bytes, base.max_input_bytes);
        let invalid = LimitsOptions {
            max_input_bytes: Some(-1.0),
            ..LimitsOptions::default()
        };
        assert!(apply_limits(&invalid, &base).is_err());
    }

    #[test]
    fn request_options_default_tex_and_never_mutate_engine() {
        let base = Limits::default();
        let opts = LayoutOptions {
            display: Some(true),
            preamble: Some("\\newcommand{\\Q}{x}".to_string()),
            limits: Some(LimitsOptions {
                max_input_bytes: Some(128.0),
                ..LimitsOptions::default()
            }),
            sections: Some(vec!["model".to_string()]),
            limit: Some(2),
            ..LayoutOptions::default()
        };
        let parsed = parse_host_options(Some(&opts), &base).unwrap();
        assert!(parsed.display);
        assert_eq!(parsed.preamble.as_deref(), Some("\\newcommand{\\Q}{x}"));
        assert_eq!(parsed.limits.as_ref().unwrap().max_input_bytes, 128);
        assert_eq!(
            parsed.limits.as_ref().unwrap().max_cache_entries,
            base.max_cache_entries
        );
        let filter = parsed.inspect.as_ref().unwrap();
        assert_eq!(filter.sections, vec!["model".to_string()]);
        assert_eq!(filter.limit, Some(2));
        let format = resolve_format(None, &parsed, InputFormat::Tex).unwrap();
        assert_eq!(format, InputFormat::Tex);
        assert_eq!(base, Limits::default());
    }

    #[test]
    fn capabilities_declare_shared_schema_and_profiles() {
        let engine = Engine::new();
        let capabilities = build_capabilities(&engine);
        assert_eq!(capabilities.host, "ohos");
        assert_eq!(capabilities.schema_version, "capabilities/1");
        assert_eq!(capabilities.schemas.fonts, "fonts/1");
        assert_eq!(capabilities.schemas.speech, "speech/1");
        for output in ["mathml", "tex", "unicodemath", "omml", "speech"] {
            assert!(capabilities.outputs.iter().any(|item| item == output));
        }
        assert_eq!(capabilities.limits_profiles.len(), 2);
        assert_eq!(capabilities.limits_profiles[0].name, "default");
        assert_eq!(capabilities.limits_profiles[1].name, "untrusted");
        assert!(capabilities.outputs.iter().any(|item| item == "png"));
        let json = capabilities.to_json().unwrap();
        assert!(!json.contains("\"operations\""));
        assert!(!json.contains("\"features\""));
        assert!(!json.contains("\"deviations\""));
        assert!(!json.contains("\"internal\""));
        assert!(!json.contains("font_metrics"));
    }

    #[test]
    fn output_limit_error_stores_details_object() {
        let info = output_limit_error(0, 12);
        assert_eq!(info.kind, ErrorKind::ResourceLimit);
        assert_eq!(info.limit().unwrap().name, "output_bytes");
        assert_eq!(info.detail_u64("limit"), Some(0));
        assert_eq!(info.detail_u64("actual"), Some(12));
        let details = info.details.as_ref().unwrap();
        assert_eq!(details["limit_name"], "output_bytes");
        assert_eq!(details["limit"], 0);
        assert_eq!(details["actual"], 12);
    }

    #[test]
    fn host_placeholder_draw_commands_json_has_path_fields_only() {
        let commands = mathwright_render::DrawCommands {
            schema_version: "draw-commands/1".to_string(),
            units: DrawUnits::Em,
            paint: DrawPaint::Theme,
            px_per_em: None,
            width: 1.25,
            height: 2.0,
            ascent: 1.5,
            descent: 0.5,
            items: vec![mathwright_render::DrawCommand {
                d: "M0 0 L1 1".to_string(),
                fill: Some("currentColor".to_string()),
                stroke: None,
                stroke_width: None,
            }],
        };
        let value = draw_commands_json(&commands);
        assert_eq!(value["schema_version"], "draw-commands/1");
        assert_eq!(value["units"], "em");
        assert_eq!(value["paint"], "theme");
        assert!(value.get("px_per_em").is_none());
        assert_eq!(value["width"], 1.25);
        assert_eq!(value["ascent"], 1.5);
        assert_eq!(value["items"][0]["fill"], "currentColor");
        assert!(value["items"][0].get("glyph").is_none());
        assert!(value["items"][0].get("font").is_none());
    }

    #[test]
    fn host_cancelled_constants_stay_host_local() {
        assert_eq!(HOST_CANCELLED_STATUS, 0);
        assert_eq!(HOST_CANCELLED_KIND, "host_cancelled");
        assert_eq!(HOST_CANCELLED_CODE, "cancelled");
        assert_eq!(HOST_CANCELLED_STAGE, "host");
    }

    #[test]
    fn async_cancel_is_host_local_and_checked_before_layout() {
        let engine = Mutex::new(Engine::new());
        let options = parse_host_options(None, &Limits::default()).unwrap();
        let format = resolve_format(None, &options, InputFormat::Tex).unwrap();
        let failure = render_rgba_inner(&engine, "x", &options, format, 24.0, Some(u32::MAX));
        assert!(matches!(failure, Err(RenderFailure::Cancelled)));
        assert_eq!(HOST_CANCELLED_STATUS, 0);
        assert_ne!(HOST_CANCELLED_STATUS, 12);
        assert_eq!(HOST_CANCELLED_KIND, "host_cancelled");
        assert_eq!(HOST_CANCELLED_CODE, "cancelled");
        assert_eq!(HOST_CANCELLED_STAGE, "host");
    }
}
