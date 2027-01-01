//! WASM adapter for Mathwright built with wasm-bindgen.
//!
//! The JavaScript class [`MathwrightEngine`] wraps the Rust engine for browser and SSR hosts.
//! Errors are thrown as `Error` instances named `MathwrightError` carrying `status`, `kind`, `code`, `stage`, `message`, UTF-16 `span`, `byte_span` and `details`.
//! All convenience APIs default to TeX; pass `format: "auto"` explicitly to auto-detect.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::sync::Arc;

#[cfg(feature = "raster")]
use js_sys::{ArrayBuffer, Uint8Array};
use js_sys::{Error, Reflect};
use mathwright_core::{
    BlockRole, Diagnostic, DiagnosticStage, Engine, ErrorInfo, ErrorKind, InkBounds, InputFormat,
    InspectionFilter, LayoutRequestOptions, Limits, LimitsProfile, MathwrightError, RequestOptions,
    TextExportFormat, TextExportLoss, TextExportOptions, WrapAlign, WrapOptions,
    parse_input_format, source_regions, to_math_ml_document_with_display, to_omml_document,
    to_tex_document, to_unicode_math_document,
};
#[cfg(feature = "pdf")]
use mathwright_pdf::{PdfOptions, PdfTextMode};
#[cfg(feature = "raster")]
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{
    ColorMode, DrawOptions, DrawPaint, DrawUnits, Rect, RenderOptions,
    scene_to_commands_with_options,
};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgMode, SvgOptions};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const MW_ABI_VERSION: u32 = 1;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn set_property(target: &JsValue, name: &str, value: JsValue) {
    let _ = Reflect::set(target, &JsValue::from_str(name), &value);
}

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

fn throw_error_info(info: &ErrorInfo, source: Option<&str>, preamble: Option<&str>) -> JsValue {
    let js_error = Error::new(&info.message);
    let base: JsValue = js_error.into();
    set_property(&base, "name", JsValue::from_str("MathwrightError"));
    set_property(
        &base,
        "status",
        JsValue::from_f64(f64::from(info.status_code())),
    );
    set_property(&base, "kind", JsValue::from_str(info.kind.as_str()));
    set_property(&base, "code", JsValue::from_str(&info.code));
    set_property(&base, "stage", JsValue::from_str(info.stage.as_str()));
    set_property(
        &base,
        "line",
        info.line
            .map(|value| JsValue::from_f64(f64::from(value)))
            .unwrap_or(JsValue::NULL),
    );
    set_property(
        &base,
        "column",
        info.column
            .map(|value| JsValue::from_f64(f64::from(value)))
            .unwrap_or(JsValue::NULL),
    );
    match info.span {
        Some(span) => {
            let span_source = if error_uses_preamble(info) {
                preamble.or(source)
            } else {
                source
            };
            let (start, end) = match span_source {
                Some(text) => (utf16_offset(text, span.start), utf16_offset(text, span.end)),
                None => (span.start as u32, span.end as u32),
            };
            let span_object = js_sys::Object::new();
            set_property(&span_object, "start", JsValue::from_f64(f64::from(start)));
            set_property(&span_object, "end", JsValue::from_f64(f64::from(end)));
            set_property(&base, "span", span_object.into());
            let byte_span = js_sys::Object::new();
            set_property(&byte_span, "start", JsValue::from_f64(span.start as f64));
            set_property(&byte_span, "end", JsValue::from_f64(span.end as f64));
            set_property(&base, "byte_span", byte_span.into());
        }
        None => {
            set_property(&base, "span", JsValue::NULL);
            set_property(&base, "byte_span", JsValue::NULL);
        }
    }
    set_property(
        &base,
        "format",
        info.format
            .as_deref()
            .map(JsValue::from_str)
            .unwrap_or(JsValue::NULL),
    );
    set_property(
        &base,
        "path",
        info.path
            .as_deref()
            .map(JsValue::from_str)
            .unwrap_or(JsValue::NULL),
    );
    let details = match &info.details {
        Some(details) => to_js_value(details).unwrap_or(JsValue::NULL),
        None => JsValue::NULL,
    };
    set_property(&base, "details", details);
    base
}

fn throw_error(error: &MathwrightError, source: Option<&str>, preamble: Option<&str>) -> JsValue {
    throw_error_info(&error.info(None), source, preamble)
}

fn invalid_argument(message: &str) -> JsValue {
    throw_error_info(&ErrorInfo::invalid_argument(message), None, None)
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

fn check_output_limit(actual: usize, limit: u64) -> Result<(), JsValue> {
    if actual as u64 > limit {
        return Err(throw_error_info(
            &output_limit_error(limit, actual),
            None,
            None,
        ));
    }
    Ok(())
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

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct LimitsInput {
    max_input_bytes: Option<f64>,
    max_scene_items: Option<f64>,
    max_recursion_depth: Option<f64>,
    max_depth: Option<f64>,
    max_nodes: Option<f64>,
    max_source_map_entries: Option<f64>,
    max_fonts: Option<f64>,
    max_font_bytes: Option<f64>,
    max_grid_rows: Option<f64>,
    max_grid_columns: Option<f64>,
    max_output_bytes: Option<f64>,
    max_assembly_extenders: Option<f64>,
    max_dimension_px: Option<f64>,
    max_pixels: Option<f64>,
    max_font_size_px: Option<f64>,
    max_cache_entries: Option<f64>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct InspectInput {
    sections: Option<Vec<String>>,
    depth: Option<u32>,
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ViewportInput {
    x: Option<f64>,
    y: Option<f64>,
    width: Option<f64>,
    height: Option<f64>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct LayoutOpts {
    display: Option<bool>,
    wrap_width: Option<f64>,
    wrap_align: Option<String>,
    format: Option<String>,
    color: Option<String>,
    preamble: Option<String>,
    limits: Option<LimitsInput>,
    inspect: Option<InspectInput>,
    sections: Option<Vec<String>>,
    depth: Option<u32>,
    limit: Option<u32>,
    offset: Option<u32>,
    color_mode: Option<String>,
    background: Option<String>,
    precision_digits: Option<u32>,
    include_title_tex: Option<bool>,
    include_title: Option<bool>,
    role_img_aria: Option<bool>,
    units: Option<String>,
    paint: Option<String>,
    cull: Option<bool>,
    viewport: Option<ViewportInput>,
    px_per_em: Option<f64>,
    width_px: Option<u32>,
    height_px: Option<u32>,
    premultiplied: Option<bool>,
    title: Option<String>,
    padding_pt: Option<f64>,
    pdf_text: Option<bool>,
    mode: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct EngineOpts {
    cache_entries: Option<u32>,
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
    #[cfg_attr(not(feature = "raster"), allow(dead_code))]
    width_px: Option<u32>,
    #[cfg_attr(not(feature = "raster"), allow(dead_code))]
    height_px: Option<u32>,
    #[cfg_attr(not(feature = "raster"), allow(dead_code))]
    premultiplied: bool,
    #[cfg_attr(not(feature = "pdf"), allow(dead_code))]
    title: Option<String>,
    #[cfg_attr(not(feature = "pdf"), allow(dead_code))]
    padding_pt: Option<f64>,
    #[cfg_attr(not(feature = "pdf"), allow(dead_code))]
    pdf_text: bool,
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

    fn reject_wrap(&self, operation: &str) -> Result<(), JsValue> {
        if self.wrap.is_some() {
            return Err(invalid_argument(&format!(
                "{operation} does not lay out math and rejects wrapWidth or wrapAlign"
            )));
        }
        Ok(())
    }
}

fn limit_value(field: &str, value: Option<f64>, fallback: u64) -> Result<u64, JsValue> {
    match value {
        None => Ok(fallback),
        Some(value) => {
            if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value > MAX_SAFE_INTEGER
            {
                return Err(invalid_argument(&format!(
                    "limit {field} must be a non-negative safe integer"
                )));
            }
            Ok(value as u64)
        }
    }
}

fn apply_limits(opts: &LimitsInput, base: &Limits) -> Result<Limits, JsValue> {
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

fn parse_color(field: &str, value: &str) -> Result<Color, JsValue> {
    Color::parse_hex(value)
        .ok_or_else(|| invalid_argument(&format!("invalid {field} color {value:?}")))
}

fn parse_color_mode(value: &str) -> Result<ColorMode, JsValue> {
    match value {
        "resolved" => Ok(ColorMode::Resolved),
        "currentColor" | "current_color" => Ok(ColorMode::CurrentColor),
        other => Err(invalid_argument(&format!(
            "unknown colorMode {other:?}, expected resolved or currentColor"
        ))),
    }
}

fn parse_units(value: &str) -> Result<DrawUnits, JsValue> {
    match value {
        "px" => Ok(DrawUnits::Px),
        "em" => Ok(DrawUnits::Em),
        other => Err(invalid_argument(&format!(
            "unknown draw units {other:?}, expected px or em"
        ))),
    }
}

fn parse_paint(value: &str) -> Result<DrawPaint, JsValue> {
    match value {
        "resolved" => Ok(DrawPaint::Resolved),
        "theme" => Ok(DrawPaint::Theme),
        other => Err(invalid_argument(&format!(
            "unknown draw paint {other:?}, expected resolved or theme"
        ))),
    }
}

fn parse_viewport(value: &ViewportInput) -> Result<Rect, JsValue> {
    let x = value
        .x
        .ok_or_else(|| invalid_argument("viewport requires x"))?;
    let y = value
        .y
        .ok_or_else(|| invalid_argument("viewport requires y"))?;
    let width = value
        .width
        .ok_or_else(|| invalid_argument("viewport requires width"))?;
    let height = value
        .height
        .ok_or_else(|| invalid_argument("viewport requires height"))?;
    if !(x.is_finite()
        && y.is_finite()
        && width.is_finite()
        && height.is_finite()
        && width > 0.0
        && height > 0.0)
    {
        return Err(invalid_argument(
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

fn inline_fragments_value(
    fragments: &mathwright_core::InlineFragments,
    input: &str,
) -> Result<serde_json::Value, JsValue> {
    let mut value = serde_json::to_value(fragments).map_err(|error| {
        invalid_argument(&format!("inline fragments serialization failed: {error}"))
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

fn parse_host_options(
    opts: Option<JsValue>,
    engine_limits: &Limits,
) -> Result<HostOptions, JsValue> {
    let Some(opts) = opts.filter(|value| !value.is_undefined() && !value.is_null()) else {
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
            pdf_text: false,
        });
    };
    let opts: LayoutOpts = serde_wasm_bindgen::from_value(opts)
        .map_err(|error| invalid_argument(&error.to_string()))?;
    let format = match opts.format.as_deref() {
        Some(text) => Some(parse_input_format(text).map_err(|message| invalid_argument(&message))?),
        None => None,
    };
    let limits = match opts.limits.as_ref() {
        Some(limits) => Some(apply_limits(limits, engine_limits)?),
        None => None,
    };
    let wrap_align = match opts.wrap_align.as_deref() {
        Some(text) => Some(
            WrapAlign::parse(text)
                .ok_or_else(|| invalid_argument("wrapAlign must be left or center"))?,
        ),
        None => None,
    };
    let wrap = match (opts.wrap_width, wrap_align) {
        (Some(width), align) => Some(
            WrapOptions::from_em_with_align(width, align.unwrap_or_default()).ok_or_else(|| {
                invalid_argument(
                    "wrapWidth must be finite, positive and representable in em hundredths",
                )
            })?,
        ),
        (None, Some(_)) => return Err(invalid_argument("wrapAlign requires wrapWidth")),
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
        return Err(invalid_argument("pxPerEm must be finite and positive"));
    }
    if let Some(padding_pt) = opts.padding_pt
        && !(padding_pt.is_finite() && padding_pt >= 0.0)
    {
        return Err(invalid_argument(
            "paddingPt must be finite and non-negative",
        ));
    }
    if let Some(mode) = opts.mode.as_deref()
        && mode != "path"
    {
        return Err(invalid_argument(&format!(
            "unsupported SVG mode {mode:?}, expected path"
        )));
    }
    Ok(HostOptions {
        format,
        display: opts.display.unwrap_or(false),
        wrap,
        preamble: opts.preamble,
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
        title: opts.title,
        padding_pt: opts.padding_pt,
        pdf_text: opts.pdf_text.unwrap_or(false),
    })
}

fn resolve_format(
    explicit: Option<String>,
    options: &HostOptions,
    default_format: InputFormat,
) -> Result<InputFormat, JsValue> {
    match explicit {
        Some(text) => parse_input_format(&text).map_err(|message| invalid_argument(&message)),
        None => Ok(options.format.unwrap_or(default_format)),
    }
}

fn effective_limits(options: &HostOptions, engine: &Engine) -> Limits {
    options
        .limits
        .clone()
        .unwrap_or_else(|| engine.limits().clone())
}

#[cfg(feature = "raster")]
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
    positional: Option<f64>,
    options: &HostOptions,
    fallback: f64,
) -> Result<f64, JsValue> {
    let px_per_em = options.px_per_em.or(positional).unwrap_or(fallback);
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(invalid_argument("pxPerEm must be finite and positive"));
    }
    Ok(px_per_em)
}

fn to_js_value<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
    let serializer = serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true);
    value
        .serialize(&serializer)
        .map_err(|error| invalid_argument(&error.to_string()))
}

fn to_js_value_checked<T: Serialize>(value: &T, limit: u64) -> Result<JsValue, JsValue> {
    let js = to_js_value(value)?;
    let text = js_sys::JSON::stringify(&js)
        .map_err(|_| invalid_argument("failed to serialize JSON output"))?;
    let bytes = text.as_string().map_or(0, |text| text.len());
    check_output_limit(bytes, limit)?;
    Ok(js)
}

#[cfg(feature = "raster")]
fn bytes_to_array_buffer(data: &[u8]) -> ArrayBuffer {
    let array = Uint8Array::new_with_length(data.len() as u32);
    array.copy_from(data);
    array.buffer()
}

#[derive(Serialize)]
struct SceneInfo {
    width: f64,
    ascent: f64,
    descent: f64,
    warnings: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct SourceRegionView {
    block_id: u32,
    ir_node: Option<u32>,
    role: BlockRole,
    depth: u32,
    span: PartialSpanView,
    byte_span: PartialSpanView,
    bounds: InkBounds,
}

#[derive(Serialize)]
struct SourceRegionsView {
    width: f64,
    ascent: f64,
    descent: f64,
    warnings: Vec<Diagnostic>,
    regions: Vec<SourceRegionView>,
}

#[derive(Serialize)]
struct SvgOutput {
    svg: String,
    warnings: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct PartialSpanView {
    start: u32,
    end: u32,
}

#[derive(Serialize)]
struct PartialIncompleteView {
    code: String,
    message: String,
    span: Option<PartialSpanView>,
    byte_span: Option<PartialSpanView>,
}

#[derive(Serialize)]
struct PartialSceneInfo {
    complete: bool,
    incomplete: Vec<PartialIncompleteView>,
    width: f64,
    ascent: f64,
    descent: f64,
    warnings: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct PartialSvgOutput {
    svg: String,
    warnings: Vec<Diagnostic>,
    complete: bool,
    incomplete: Vec<PartialIncompleteView>,
    width: f64,
    ascent: f64,
    descent: f64,
}

fn partial_incomplete_views(
    incomplete: &[mathwright_core::IncompletePart],
    source: &str,
) -> Vec<PartialIncompleteView> {
    incomplete
        .iter()
        .map(|part| {
            let byte_span = part.span.map(|span| PartialSpanView {
                start: u32::try_from(span.start).unwrap_or(u32::MAX),
                end: u32::try_from(span.end).unwrap_or(u32::MAX),
            });
            let span = part.span.map(|span| PartialSpanView {
                start: utf16_offset(source, span.start),
                end: utf16_offset(source, span.end),
            });
            PartialIncompleteView {
                code: part.code.clone(),
                message: part.message.clone(),
                span,
                byte_span,
            }
        })
        .collect()
}

#[derive(Serialize)]
struct MathMlOutput {
    mathml: String,
    warnings: Vec<Diagnostic>,
}

#[derive(Serialize)]
struct TextExportOutput {
    text: String,
    format: TextExportFormat,
    losses: Vec<TextExportLoss>,
    warnings: Vec<Diagnostic>,
}

fn parse_text_export_target(target: Option<&str>) -> Result<TextExportFormat, JsValue> {
    let target = target.unwrap_or("tex");
    TextExportFormat::parse(target).ok_or_else(|| {
        invalid_argument(&format!(
            "unsupported text export target {target:?}, expected tex, unicodemath or omml"
        ))
    })
}

/// JavaScript engine wrapper.
#[wasm_bindgen]
pub struct MathwrightEngine {
    engine: Engine,
}

#[wasm_bindgen]
impl MathwrightEngine {
    /// Creates an engine with optional cache limits.
    #[wasm_bindgen(constructor)]
    pub fn new(opts: Option<JsValue>) -> Result<MathwrightEngine, JsValue> {
        let mut engine = Engine::new();
        if let Some(opts) = opts.filter(|value| !value.is_undefined() && !value.is_null()) {
            let parsed: EngineOpts = serde_wasm_bindgen::from_value(opts)
                .map_err(|error| invalid_argument(&error.to_string()))?;
            if let Some(cache_entries) = parsed.cache_entries {
                engine.set_limits(Limits {
                    max_cache_entries: u64::from(cache_entries),
                    ..Limits::default()
                });
            }
        }
        Ok(MathwrightEngine { engine })
    }

    /// Registers an OpenType math font and returns its font id.
    #[wasm_bindgen(js_name = registerFont)]
    pub fn register_font(&mut self, name: &str, data: &[u8]) -> Result<u32, JsValue> {
        let bytes: Arc<[u8]> = Arc::from(data);
        let id = self
            .engine
            .register_math_font(name, bytes)
            .map_err(|error| throw_error(&error, None, None))?;
        if self.engine.fonts().default_math_id().is_none() {
            self.engine
                .set_default_math_font(id)
                .map_err(|error| throw_error(&error, None, None))?;
        }
        Ok(id)
    }

    /// Registers a text font used for `\text{}` shaping and returns its font id.
    #[wasm_bindgen(js_name = registerTextFont)]
    pub fn register_text_font(&mut self, name: &str, data: &[u8]) -> Result<u32, JsValue> {
        let bytes: Arc<[u8]> = Arc::from(data);
        let id = self
            .engine
            .register_text_font(name, bytes)
            .map_err(|error| throw_error(&error, None, None))?;
        if self.engine.fonts().default_text_font_id().is_none() {
            self.engine
                .set_default_text_font(id)
                .map_err(|error| throw_error(&error, None, None))?;
        }
        Ok(id)
    }

    /// Selects the default text font by id.
    #[wasm_bindgen(js_name = setDefaultTextFont)]
    pub fn set_default_text_font(&mut self, id: u32) -> Result<(), JsValue> {
        self.engine
            .set_default_text_font(id)
            .map_err(|error| throw_error(&error, None, None))
    }

    /// Clears the default text font selection.
    #[wasm_bindgen(js_name = clearDefaultTextFont)]
    pub fn clear_default_text_font(&mut self) {
        self.engine.clear_default_text_font();
    }

    /// Selects the default math font by id.
    #[wasm_bindgen(js_name = setDefaultMathFont)]
    pub fn set_default_math_font(&mut self, id: u32) -> Result<(), JsValue> {
        self.engine
            .set_default_math_font(id)
            .map_err(|error| throw_error(&error, None, None))
    }

    /// Adds a text font to the end of the fallback chain.
    #[wasm_bindgen(js_name = addTextFontFallback)]
    pub fn add_text_font_fallback(&mut self, id: u32) -> Result<(), JsValue> {
        self.engine
            .add_text_font_fallback(id)
            .map_err(|error| throw_error(&error, None, None))
    }

    /// Replaces the explicit text font fallback chain with a JS array of ids.
    #[wasm_bindgen(js_name = setTextFontFallbacks)]
    pub fn set_text_font_fallbacks(&mut self, ids: JsValue) -> Result<(), JsValue> {
        let ids: Vec<u32> = serde_wasm_bindgen::from_value(ids).map_err(|error| {
            invalid_argument(&format!("font ids must be an array of integers: {error}"))
        })?;
        self.engine
            .set_text_font_fallbacks(&ids)
            .map_err(|error| throw_error(&error, None, None))
    }

    /// Clears the explicit text font fallback chain.
    #[wasm_bindgen(js_name = clearTextFontFallbacks)]
    pub fn clear_text_font_fallbacks(&mut self) {
        self.engine.clear_text_font_fallbacks();
    }

    /// Returns the compact `fonts/1` introspection report.
    #[wasm_bindgen(unchecked_return_type = "FontsReport")]
    pub fn fonts(&self) -> Result<JsValue, JsValue> {
        let report = self.engine.fonts_report();
        report
            .validate()
            .map_err(|error| invalid_argument(error.message()))?;
        to_js_value_checked(&report, self.engine.limits().max_output_bytes)
    }

    /// Returns the active resource limits as a complete camelCase object.
    #[wasm_bindgen(unchecked_return_type = "Limits")]
    pub fn limits(&self) -> Result<JsValue, JsValue> {
        to_js_value(&LimitsView::from(self.engine.limits()))
    }

    /// Replaces the active resource limits and clears the layout cache.
    #[wasm_bindgen(js_name = setLimits)]
    pub fn set_limits(&mut self, limits: JsValue) -> Result<(), JsValue> {
        let parsed: LimitsInput = serde_wasm_bindgen::from_value(limits)
            .map_err(|error| invalid_argument(&error.to_string()))?;
        let next = apply_limits(&parsed, self.engine.limits())?;
        self.engine.set_limits(next);
        Ok(())
    }

    /// Returns the compiled default resource limits.
    #[wasm_bindgen(js_name = defaultLimits, unchecked_return_type = "Limits")]
    pub fn default_limits(&self) -> Result<JsValue, JsValue> {
        to_js_value(&LimitsView::from(&Limits::default()))
    }

    /// Resets the engine to the compiled default resource limits.
    #[wasm_bindgen(js_name = resetLimits)]
    pub fn reset_limits(&mut self) {
        self.engine.reset_limits();
    }

    /// Returns all named limits profiles with their complete limits objects.
    #[wasm_bindgen(js_name = limitsProfiles, unchecked_return_type = "LimitsProfileInfo[]")]
    pub fn limits_profiles(&self) -> Result<JsValue, JsValue> {
        to_js_value(&limits_profiles_view())
    }

    /// Sets or clears the active TeX preamble.
    #[wasm_bindgen(js_name = setPreamble)]
    pub fn set_preamble(&mut self, preamble: &str) -> Result<(), JsValue> {
        let compiled = self
            .engine
            .compile_preamble(preamble)
            .map_err(|error| throw_error(&error, Some(preamble), None))?;
        self.engine.set_preamble(compiled);
        Ok(())
    }

    /// Returns machine-readable host capabilities.
    #[wasm_bindgen(unchecked_return_type = "Capabilities")]
    pub fn capabilities(&self) -> Result<JsValue, JsValue> {
        let mut capabilities = self
            .engine
            .host_capabilities("wasm-browser")
            .with_output("svg");
        #[cfg(feature = "pdf")]
        {
            capabilities = capabilities.with_output("pdf");
        }
        #[cfg(feature = "raster")]
        {
            capabilities = capabilities.with_output("rgba");
        }
        capabilities = capabilities
            .with_output("canvas-commands")
            .with_output("mathml")
            .with_output("tex")
            .with_output("unicodemath")
            .with_output("omml")
            .with_output("inline-fragments");
        capabilities.thread_model = mathwright_core::ThreadModel {
            parallel_calls: false,
            serialized_access: true,
            notes: "WASM adapter runs on the JavaScript thread and owns one engine per instance"
                .to_string(),
        };
        to_js_value_checked(&capabilities, self.engine.limits().max_output_bytes)
    }

    /// Parses any supported input format into canonical Math IR and diagnostics.
    #[wasm_bindgen(js_name = parse, unchecked_return_type = "ParseResult")]
    pub fn parse(
        &self,
        input: &str,
        format: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        options.reject_wrap("parse")?;
        let format = resolve_format(format, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let parsed = self
            .engine
            .parse_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(&parsed, limit)
    }

    /// Returns IR, virtual model, fonts, diagnostics and losses without rendering.
    #[wasm_bindgen(unchecked_return_type = "Inspection")]
    pub fn inspect(
        &self,
        input: &str,
        format: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(format, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        if request.request.inspect.is_some() {
            let value = self
                .engine
                .inspect_request_json(input.as_bytes(), &request)
                .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
            let limit = effective_limits(&options, &self.engine).max_output_bytes;
            return to_js_value_checked(&value, limit);
        }
        let inspection = self
            .engine
            .inspect_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(&inspection, limit)
    }

    /// Returns inline measurements without rendering.
    #[wasm_bindgen(unchecked_return_type = "Measurements")]
    pub fn measure(
        &self,
        input: &str,
        format: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(format, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let measurements = self
            .engine
            .measure_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(&measurements, limit)
    }

    /// Validates input and returns a structured report without layout or rendering.
    #[wasm_bindgen(unchecked_return_type = "ValidationReport")]
    pub fn validate(
        &self,
        input: &str,
        format: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        options.reject_wrap("validate")?;
        let format = resolve_format(format, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let report = self.engine.validate_request(input.as_bytes(), &request);
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(&report, limit)
    }

    /// Lays out any input format and returns Scene metrics and warnings in em.
    #[wasm_bindgen(unchecked_return_type = "SceneInfo")]
    pub fn layout(&self, input: &str, opts: Option<JsValue>) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let output = self
            .engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(
            &SceneInfo {
                width: output.scene.width,
                ascent: output.scene.ascent,
                descent: output.scene.descent,
                warnings: output.warnings,
            },
            limit,
        )
    }

    /// Lays out any input format as self-contained breakable inline fragments.
    #[wasm_bindgen(js_name = "inlineFragments", unchecked_return_type = "InlineFragments")]
    pub fn inline_fragments(
        &self,
        input: &str,
        format: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        if options.wrap.is_some() {
            return Err(invalid_argument(
                "inlineFragments does not support wrapWidth or wrapAlign",
            ));
        }
        let format = resolve_format(format, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let fragments = self
            .engine
            .layout_inline_fragments_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        let value = inline_fragments_value(&fragments, input)?;
        to_js_value_checked(&value, limit)
    }

    /// Opt-in: lays out any input format and returns absolute source regions in em.
    ///
    /// `span` offsets are UTF-16 code units for JavaScript, while `byte_span` carries UTF-8 bytes.
    #[wasm_bindgen(js_name = sourceRegions, unchecked_return_type = "SourceRegionsResult")]
    pub fn source_regions(&self, input: &str, opts: Option<JsValue>) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let output = self
            .engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let regions = source_regions(&output, self.engine.fonts())
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let view = SourceRegionsView {
            width: regions.width,
            ascent: regions.ascent,
            descent: regions.descent,
            warnings: output.warnings,
            regions: regions
                .regions
                .into_iter()
                .map(|region| SourceRegionView {
                    block_id: region.block_id,
                    ir_node: region.ir_node,
                    role: region.role,
                    depth: region.depth,
                    span: PartialSpanView {
                        start: utf16_offset(input, region.span.start),
                        end: utf16_offset(input, region.span.end),
                    },
                    byte_span: PartialSpanView {
                        start: u32::try_from(region.span.start).unwrap_or(u32::MAX),
                        end: u32::try_from(region.span.end).unwrap_or(u32::MAX),
                    },
                    bounds: region.bounds,
                })
                .collect(),
        };
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(&view, limit)
    }

    /// Opt-in: lays out TeX or Typst math input and reports incomplete end constructs.
    ///
    /// Only explicit `tex` and `typst-math` formats are supported.
    /// Complete input takes the strict path, and incomplete input returns structured markers.
    #[wasm_bindgen(js_name = layoutPartial, unchecked_return_type = "PartialSceneInfo")]
    pub fn layout_partial(&self, input: &str, opts: Option<JsValue>) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let partial = self
            .engine
            .layout_partial_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(
            &PartialSceneInfo {
                complete: partial.complete,
                incomplete: partial_incomplete_views(&partial.incomplete, input),
                width: partial.output.scene.width,
                ascent: partial.output.scene.ascent,
                descent: partial.output.scene.descent,
                warnings: partial.output.warnings,
            },
            limit,
        )
    }

    /// Lays out any input format and returns `draw-commands/1` JSON.
    #[wasm_bindgen(js_name = sceneToCommands, unchecked_return_type = "DrawCommands")]
    #[allow(non_snake_case)]
    pub fn scene_to_commands(
        &self,
        input: &str,
        opts: Option<JsValue>,
        pxPerEm: Option<f64>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let px = render_px(pxPerEm, &options, 1.0)?;
        let output = self
            .engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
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
            scene_to_commands_with_options(&output.scene, self.engine.fonts(), &draw_options)
                .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(&commands, limit)
    }

    /// Parses any input format and returns a MathML Core element with warnings.
    #[wasm_bindgen(js_name = renderMathMl, unchecked_return_type = "MathMlResult")]
    pub fn render_mathml(&self, input: &str, opts: Option<JsValue>) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        options.reject_wrap("renderMathml")?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let parsed = self
            .engine
            .parse_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let mathml = to_math_ml_document_with_display(&parsed.document, request.display);
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        check_output_limit(mathml.len(), limit)?;
        to_js_value(&MathMlOutput {
            mathml,
            warnings: parsed.diagnostics,
        })
    }

    /// Exports any input format to canonical TeX, UnicodeMath or OMML text with losses and warnings.
    #[wasm_bindgen(js_name = exportText, unchecked_return_type = "TextExportResult")]
    pub fn export_text(
        &self,
        input: &str,
        target: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        options.reject_wrap("exportText")?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.request(format);
        let target = parse_text_export_target(target.as_deref())?;
        let parsed = self
            .engine
            .parse_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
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
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        to_js_value_checked(
            &TextExportOutput {
                text: export.text,
                format: export.format,
                losses: export.losses,
                warnings: parsed.diagnostics,
            },
            limit,
        )
    }

    /// Lays out any input format and renders a complete vector PDF document.
    #[cfg(feature = "pdf")]
    #[wasm_bindgen(js_name = renderPdf)]
    #[allow(non_snake_case)]
    pub fn render_pdf(
        &self,
        input: &str,
        opts: Option<JsValue>,
        ptPerEm: Option<f64>,
    ) -> Result<Vec<u8>, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let pt_per_em = ptPerEm.unwrap_or(24.0);
        if !(pt_per_em.is_finite() && pt_per_em > 0.0) {
            return Err(invalid_argument("ptPerEm must be finite and positive"));
        }
        if options.color_mode == Some(ColorMode::CurrentColor) {
            return Err(invalid_argument(
                "PDF backend requires resolved colors; currentColor is not supported",
            ));
        }
        if options.viewport.is_some() {
            return Err(invalid_argument(
                "PDF backend does not support viewport clipping",
            ));
        }
        let output = self
            .engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let mut pdf_options = PdfOptions {
            pt_per_em,
            default_color: options.default_color.unwrap_or(Color::BLACK),
            background: options.background,
            title: options.title.clone(),
            text: if options.pdf_text {
                PdfTextMode::Text
            } else {
                PdfTextMode::PathOnly
            },
            ..PdfOptions::default()
        };
        if let Some(precision) = options.precision_digits {
            pdf_options.precision_digits = precision;
        }
        if let Some(padding) = options.padding_pt {
            pdf_options.padding_pt = padding;
        }
        let pdf = mathwright_pdf::render_pdf(&output.scene, self.engine.fonts(), &pdf_options)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        check_output_limit(pdf.len(), limit)?;
        Ok(pdf)
    }

    /// Lays out any input format and renders a self-contained SVG string with warnings.
    #[wasm_bindgen(js_name = renderSvg, unchecked_return_type = "SvgResult")]
    #[allow(non_snake_case)]
    pub fn render_svg(
        &self,
        input: &str,
        opts: Option<JsValue>,
        pxPerEm: Option<f64>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let px = render_px(pxPerEm, &options, 1.0)?;
        let output = self
            .engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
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
            self.engine.fonts(),
            SvgBackend::new(svg_options),
            &render_opts,
        )
        .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        check_output_limit(svg.len(), limit)?;
        to_js_value(&SvgOutput {
            svg,
            warnings: output.warnings,
        })
    }

    /// Opt-in: renders a partial SVG for unfinished TeX or Typst math input.
    ///
    /// Only explicit `tex` and `typst-math` formats are supported.
    /// Complete input matches strict rendering, and incomplete input returns structured markers.
    #[wasm_bindgen(js_name = renderSvgPartial, unchecked_return_type = "PartialSvgResult")]
    #[allow(non_snake_case)]
    pub fn render_svg_partial(
        &self,
        input: &str,
        opts: Option<JsValue>,
        pxPerEm: Option<f64>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let px = render_px(pxPerEm, &options, 1.0)?;
        let partial = self
            .engine
            .layout_partial_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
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
            &partial.output.scene,
            self.engine.fonts(),
            SvgBackend::new(svg_options),
            &render_opts,
        )
        .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limit = effective_limits(&options, &self.engine).max_output_bytes;
        check_output_limit(svg.len(), limit)?;
        let width = partial.output.scene.width;
        let ascent = partial.output.scene.ascent;
        let descent = partial.output.scene.descent;
        to_js_value(&PartialSvgOutput {
            svg,
            warnings: partial.output.warnings,
            complete: partial.complete,
            incomplete: partial_incomplete_views(&partial.incomplete, input),
            width,
            ascent,
            descent,
        })
    }

    /// Clears the layout cache.
    #[wasm_bindgen(js_name = clearCache)]
    pub fn clear_cache(&self) {
        self.engine.clear_cache();
    }

    /// Lays out any input format and renders straight RGBA pixels with metadata and warnings.
    #[cfg(feature = "raster")]
    #[wasm_bindgen(js_name = renderRgba, unchecked_return_type = "RgbaResult")]
    #[allow(non_snake_case)]
    pub fn render_rgba(
        &self,
        input: &str,
        opts: Option<JsValue>,
        pxPerEm: Option<f64>,
    ) -> Result<JsValue, JsValue> {
        let options = parse_host_options(opts, self.engine.limits())?;
        let format = resolve_format(None, &options, InputFormat::Tex)?;
        let request = options.layout_request(format);
        let px = render_px(pxPerEm, &options, 1.0)?;
        let output = self
            .engine
            .layout_request(input.as_bytes(), &request)
            .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        let limits = effective_limits(&options, &self.engine);
        let render_opts = RenderOptions {
            px_per_em: px,
            default_color: options.default_color.unwrap_or(Color::BLACK),
            viewport: options.viewport,
            color_mode: options.color_mode.unwrap_or(ColorMode::Resolved),
        };
        let image = mathwright_render::render_scene(
            &output.scene,
            self.engine.fonts(),
            RasterBackend::new(raster_options(&options, &limits)),
            &render_opts,
        )
        .map_err(|error| throw_error(&error, Some(input), options.preamble.as_deref()))?;
        check_output_limit(image.data.len(), limits.max_output_bytes)?;
        let object = js_sys::Object::new();
        let set = |name: &str, value: JsValue| set_property(&object, name, value);
        set("width", JsValue::from_f64(f64::from(image.width)));
        set("height", JsValue::from_f64(f64::from(image.height)));
        set("row_stride", JsValue::from_f64(f64::from(image.row_stride)));
        set("pixel_format", JsValue::from_str(&image.pixel_format));
        set("color_space", JsValue::from_str(&image.color_space));
        set("premultiplied", JsValue::from_bool(image.premultiplied));
        let buffer: JsValue = bytes_to_array_buffer(&image.data).into();
        set("data", buffer);
        let warnings = to_js_value(&output.warnings)?;
        set("warnings", warnings);
        Ok(object.into())
    }
}

impl Default for MathwrightEngine {
    fn default() -> Self {
        MathwrightEngine {
            engine: Engine::new(),
        }
    }
}

/// TypeScript result interfaces appended to the generated declaration file.
#[wasm_bindgen(typescript_custom_section)]
const TS_TYPES: &'static str = r#"
export type InputFormat =
  | "tex"
  | "typst-math"
  | "unicodemath"
  | "mathml"
  | "omml"
  | "asciimath"
  | "ast-json"
  | "auto";

export interface EngineOptions {
  /** Maximum layout cache entries. */
  cacheEntries?: number;
}

export interface Limits {
  maxInputBytes: number;
  maxSceneItems: number;
  maxRecursionDepth: number;
  maxDepth: number;
  maxNodes: number;
  maxSourceMapEntries: number;
  maxFonts: number;
  maxFontBytes: number;
  maxGridRows: number;
  maxGridColumns: number;
  maxOutputBytes: number;
  maxAssemblyExtenders: number;
  maxDimensionPx: number;
  maxPixels: number;
  maxFontSizePx: number;
  maxCacheEntries: number;
}

export type LimitsInput = Partial<Limits>;
export interface LimitsOptions extends LimitsInput {}

export interface LimitsProfileInfo {
  name: "default" | "untrusted";
  limits: Limits;
}

export interface InspectOptions {
  sections?: string[];
  depth?: number;
  limit?: number;
  offset?: number;
}

export interface Viewport {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface ViewportOptions {
  x?: number;
  y?: number;
  width?: number;
  height?: number;
}

export interface LayoutOptions extends RequestOptions {
  /** Default color as a CSS hex string for rendering. */
  color?: string;
  /** Optional display root row wrapping width in em; requires display. */
  wrapWidth?: number;
  /** Optional display wrap alignment; requires wrapWidth. */
  wrapAlign?: "left" | "center";
  /** Render color mode; SVG defaults to currentColor when no color is given. */
  colorMode?: "resolved" | "currentColor";
  background?: string;
  precisionDigits?: number;
  includeTitleTex?: boolean;
  includeTitle?: boolean;
  roleImgAria?: boolean;
  units?: "px" | "em";
  paint?: "resolved" | "theme";
  cull?: boolean;
  /** Viewport in scene em with y pointing up. */
  viewport?: Viewport;
  pxPerEm?: number;
  widthPx?: number;
  heightPx?: number;
  premultiplied?: boolean;
  title?: string;
  paddingPt?: number;
  /** Emit a Type3 text layer with ToUnicode for renderPdf. */
  pdfText?: boolean;
  mode?: "path";
}

export type RenderOptions = LayoutOptions;
export type DrawOptions = LayoutOptions;

export interface RequestOptions {
  /** Display style at the root formula. */
  display?: boolean;
  /** Input format; defaults to tex for every convenience API. */
  format?: InputFormat;
  /** Request-scoped TeX preamble; never mutates the engine preamble. */
  preamble?: string;
  /** Partial limits override for this request only. */
  limits?: LimitsInput;
  /** Nested inspection filter. */
  inspect?: InspectOptions;
  sections?: string[];
  depth?: number;
  limit?: number;
  offset?: number;
}


export interface SceneInfo {
  width: number;
  ascent: number;
  descent: number;
  warnings: Diagnostic[];
}

export interface SourceRegion {
  block_id: number;
  ir_node: number | null;
  role: string;
  depth: number;
  /** Source range in UTF-16 code units. */
  span: SourceSpan;
  /** Source range in UTF-8 bytes. */
  byte_span: SourceSpan;
  /** Absolute scene bounds in `em` with y pointing up. */
  bounds: InkBounds;
}

export interface SourceRegionsResult {
  width: number;
  ascent: number;
  descent: number;
  warnings: Diagnostic[];
  regions: SourceRegion[];
}

export interface SvgResult {
  svg: string;
  warnings: Diagnostic[];
}

/** Incomplete construct reported by partial rendering. */
export interface PartialIncomplete {
  code: string;
  message: string;
  /** Source range in UTF-16 code units. */
  span: SourceSpan | null;
  /** Source range in UTF-8 bytes. */
  byte_span: SourceSpan | null;
}

/** Result of layoutPartial. */
export interface PartialSceneInfo {
  complete: boolean;
  incomplete: PartialIncomplete[];
  width: number;
  ascent: number;
  descent: number;
  warnings: Diagnostic[];
}

/** Result of renderSvgPartial. */
export interface PartialSvgResult {
  svg: string;
  warnings: Diagnostic[];
  complete: boolean;
  incomplete: PartialIncomplete[];
  width: number;
  ascent: number;
  descent: number;
}

export interface MathMlResult {
  mathml: string;
  warnings: Diagnostic[];
}

export type TextExportFormat = "tex" | "unicodemath" | "omml";

export interface TextExportLoss {
  code: string;
  node_id: number;
  message: string;
}

export interface TextExportResult {
  text: string;
  format: TextExportFormat;
  losses: TextExportLoss[];
  warnings: Diagnostic[];
}

export interface DrawCommand {
  d: string;
  fill?: string;
  stroke?: string;
  stroke_width?: number;
}

export interface DrawCommands {
  schema_version: string;
  units: "px" | "em";
  paint: "resolved" | "theme";
  px_per_em?: number;
  width: number;
  height: number;
  ascent: number;
  descent: number;
  items: DrawCommand[];
}

export interface SourceSpan {
  start: number;
  end: number;
}

export interface Diagnostic {
  code: string;
  stage: string;
  severity: "warning" | "info" | "error";
  message: string;
  span: SourceSpan | null;
  line?: number;
  column?: number;
  format?: string;
  path?: string;
  details?: unknown;
}

export interface SourceMapEntry {
  node_id: number;
  span: SourceSpan;
  input_format: string | null;
}

export interface MathIrNode {
  id: number;
  kind: { type: string } & Record<string, unknown>;
  presentation?: Record<string, unknown>;
  extensions?: Record<string, unknown>;
}

export interface MathIrDocument {
  schema_version: string;
  expression: MathIrNode;
  source_map: SourceMapEntry[];
  diagnostics: Diagnostic[];
  metadata: Record<string, unknown>;
  extensions: Record<string, unknown>;
}

export interface ParseResult {
  schema_version: string;
  format: string;
  document: MathIrDocument;
  diagnostics: Diagnostic[];
  source_map: SourceMapEntry[];
}

export interface Inspection {
  schema_version: string;
  document: MathIrDocument;
  model: Record<string, unknown>;
  fonts: FontsReport;
  diagnostics: Diagnostic[];
  pagination?: Record<string, unknown>;
}

export interface InkBounds {
  left: number;
  right: number;
  bottom: number;
  top: number;
}

export interface Measurements {
  schema_version: string;
  units: string;
  width: number;
  ascent: number;
  descent: number;
  height: number;
  baseline: number;
  ink_bounds: InkBounds | null;
  layout_fingerprint: string;
}

export interface ValidationReport {
  schema_version: string;
  valid: boolean;
  format: string | null;
  diagnostics: Diagnostic[];
}

export interface FontDescription {
  id: number;
  name: string;
  role: "math" | "text";
  has_math_table: boolean;
  fingerprint: string;
  units_per_em: number;
  glyph_count: number;
  code_point_count: number;
  variant_count: number | null;
  assembly_count: number | null;
  math_constants: Record<string, number> | null;
  coverage: Array<{
    ch: string;
    variant: string;
    covered: boolean;
    glyph: number | null;
  }>;
  in_text_fallback_chain: boolean;
  fallback_position: number | null;
}

export interface FontsReport {
  schema_version: string;
  default_math_font_id: number | null;
  default_text_font_id: number | null;
  text_font_fallbacks: number[];
  fonts: FontDescription[];
}

export interface RgbaResult {
  width: number;
  height: number;
  row_stride: number;
  pixel_format: string;
  color_space: string;
  premultiplied: boolean;
  data: ArrayBuffer;
  warnings: Diagnostic[];
}

export interface SchemaVersions {
  math_ir: string;
  model: string;
  fonts: string;
  tex: string;
  ast_json: string;
  mathml: string;
  unicode_math: string;
  typst_math: string;
  omml: string;
  ascii_math: string;
  diagnostic: string;
  measurements: string;
  draw_commands: string;
  parsed_input: string;
  inspection: string;
  validation: string;
  speech: string;
}

export interface InputCapability {
  format: string;
  profile: string;
  versions: string[];
  supported: string[];
  unsupported: string[];
  unknown_attribute_policy: string;
  loss_codes: string[];
}

export interface CapabilityLimits {
  max_input_bytes: number;
  max_scene_items: number;
  max_recursion_depth: number;
  max_depth: number;
  max_nodes: number;
  max_source_map_entries: number;
  max_fonts: number;
  max_font_bytes: number;
  max_grid_rows: number;
  max_grid_columns: number;
  max_output_bytes: number;
  max_assembly_extenders: number;
  max_dimension_px: number;
  max_pixels: number;
  max_font_size_px: number;
  max_cache_entries: number;
}

export interface Capabilities {
  schema_version: string;
  host: string;
  engine_version: string;
  schemas: SchemaVersions;
  inputs: InputCapability[];
  outputs: string[];
  limits: CapabilityLimits;
  limits_profiles: Array<{ name: "default" | "untrusted"; limits: CapabilityLimits }>;
  thread_model: { parallel_calls: boolean; serialized_access: boolean; notes: string };
  deterministic: boolean;
}

export interface MathwrightError extends Error {
  name: "MathwrightError";
  status: number;
  kind: string;
  code: string;
  stage: string;
  line: number | null;
  column: number | null;
  span: SourceSpan | null;
  byte_span: SourceSpan | null;
  format: string | null;
  path: string | null;
  details: unknown | null;
}
"#;

/// Returns the adapter version string.
#[wasm_bindgen(js_name = version)]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Returns the adapter ABI version.
#[wasm_bindgen(js_name = abiVersion)]
pub fn abi_version() -> u32 {
    MW_ABI_VERSION
}
