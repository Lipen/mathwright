//! WASM adapter for Mathwright built with wasm-bindgen.
//!
//! The JavaScript class [`MathwrightEngine`] wraps the Rust engine for browser and SSR hosts.
//! Errors are thrown as `Error` instances named `MathwrightError` carrying `status`, `kind`, `code`, `stage`, `message` and optional `offset`, `span`, `format`, `path` and `details` properties.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::sync::Arc;

use js_sys::{ArrayBuffer, Error, Reflect, Uint8Array};
use mathwright_core::{
    Engine, ErrorInfo, InputFormat, LayoutOptions, Limits, MathwrightError, ParseOptions,
    parse_input_format, to_math_ml_document_with_display,
};
use mathwright_pdf::PdfOptions;
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{RenderOptions, scene_to_commands};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgOptions};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Deserialize, Default)]
#[serde(default)]
struct LayoutOpts {
    display: bool,
    format: Option<String>,
    color: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct EngineOpts {
    cache_entries: Option<u32>,
}

struct RequestOptions {
    layout: LayoutOptions,
    format: InputFormat,
    default_color: Option<Color>,
}

#[derive(Serialize)]
struct SceneInfo {
    width: f64,
    ascent: f64,
    descent: f64,
}

fn set_property(target: &JsValue, name: &str, value: JsValue) {
    let _ = Reflect::set(target, &JsValue::from_str(name), &value);
}

fn throw_error_info(info: &ErrorInfo) -> JsValue {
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
    if let Some(span) = info.span {
        set_property(&base, "offset", JsValue::from_f64(span.start as f64));
        if let Ok(value) = serde_wasm_bindgen::to_value(&span) {
            set_property(&base, "span", value);
        }
    }
    if let Some(format) = &info.format {
        set_property(&base, "format", JsValue::from_str(format));
    }
    if let Some(path) = &info.path {
        set_property(&base, "path", JsValue::from_str(path));
    }
    if let Some(details) = &info.details
        && let Ok(value) = serde_wasm_bindgen::to_value(details)
    {
        set_property(&base, "details", value);
    }
    base
}

fn throw_error(error: &MathwrightError) -> JsValue {
    throw_error_info(&error.info(None))
}

fn invalid_argument(message: &str) -> JsValue {
    throw_error_info(&ErrorInfo::invalid_argument(message))
}

fn parse_format(format: &str) -> Result<mathwright_core::InputFormat, JsValue> {
    parse_input_format(format).map_err(|message| invalid_argument(&message))
}

fn parse_format_opt(format: Option<String>, fallback: InputFormat) -> Result<InputFormat, JsValue> {
    match format {
        Some(text) => parse_format(&text),
        None => Ok(fallback),
    }
}

fn parse_request_options(
    opts: Option<JsValue>,
    default_format: InputFormat,
) -> Result<RequestOptions, JsValue> {
    let Some(opts) = opts.filter(|value| !value.is_undefined() && !value.is_null()) else {
        return Ok(RequestOptions {
            layout: LayoutOptions::default(),
            format: default_format,
            default_color: None,
        });
    };
    let parsed: LayoutOpts = serde_wasm_bindgen::from_value(opts)
        .map_err(|error| invalid_argument(&error.to_string()))?;
    let format = match parsed.format.as_deref() {
        Some(format) => parse_format(format)?,
        None => default_format,
    };
    let default_color = match parsed.color.as_deref() {
        Some(text) => Some(
            Color::parse_hex(text)
                .ok_or_else(|| invalid_argument(&format!("invalid color {text:?}")))?,
        ),
        None => None,
    };
    Ok(RequestOptions {
        layout: LayoutOptions {
            display: parsed.display,
        },
        format,
        default_color,
    })
}

fn to_js_value<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
    serde_wasm_bindgen::to_value(value).map_err(|error| invalid_argument(&error.to_string()))
}

fn render_options(px_per_em: f64, default_color: Option<Color>) -> Result<RenderOptions, JsValue> {
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(invalid_argument("pxPerEm must be finite and positive"));
    }
    Ok(RenderOptions {
        px_per_em,
        default_color: default_color.unwrap_or(Color::BLACK),
        viewport: None,
    })
}

fn bytes_to_array_buffer(data: &[u8]) -> ArrayBuffer {
    let array = Uint8Array::new_with_length(data.len() as u32);
    array.copy_from(data);
    array.buffer()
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
            .map_err(|error| throw_error(&error))?;
        if self.engine.fonts().default_math_id().is_none() {
            self.engine
                .set_default_math_font(id)
                .map_err(|error| throw_error(&error))?;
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
            .map_err(|error| throw_error(&error))?;
        if self.engine.fonts().default_text_font_id().is_none() {
            self.engine
                .set_default_text_font(id)
                .map_err(|error| throw_error(&error))?;
        }
        Ok(id)
    }

    /// Selects the default text font by id.
    #[wasm_bindgen(js_name = setDefaultTextFont)]
    pub fn set_default_text_font(&mut self, id: u32) -> Result<(), JsValue> {
        self.engine
            .set_default_text_font(id)
            .map_err(|error| throw_error(&error))
    }

    /// Sets the default math font by id.
    #[wasm_bindgen(js_name = setDefaultMathFont)]
    pub fn set_default_math_font(&mut self, id: u32) -> Result<(), JsValue> {
        self.engine
            .set_default_math_font(id)
            .map_err(|error| throw_error(&error))
    }

    /// Sets or clears the active TeX preamble.
    #[wasm_bindgen(js_name = setPreamble)]
    pub fn set_preamble(&mut self, preamble: &str) -> Result<(), JsValue> {
        let compiled = self
            .engine
            .compile_preamble(preamble)
            .map_err(|error| throw_error(&error))?;
        self.engine.set_preamble(compiled);
        Ok(())
    }

    /// Returns machine-readable host capabilities.
    #[wasm_bindgen(unchecked_return_type = "Capabilities")]
    pub fn capabilities(&self) -> Result<JsValue, JsValue> {
        let mut capabilities = self
            .engine
            .host_capabilities("wasm-browser")
            .with_output("svg")
            .with_output("pdf")
            .with_output("rgba")
            .with_output("canvas-commands")
            .with_output("mathml")
            .with_operation("render")
            .with_operation("registerTextFont")
            .with_operation("setDefaultTextFont");
        capabilities.thread_model = mathwright_core::ThreadModel {
            parallel_calls: false,
            serialized_access: true,
            notes: "WASM adapter runs on the JavaScript thread and owns one engine per instance"
                .to_string(),
        };
        to_js_value(&capabilities)
    }

    /// Parses any supported input format into canonical Math IR and diagnostics.
    #[wasm_bindgen(unchecked_return_type = "ParseResult")]
    pub fn parse(
        &self,
        input: &str,
        format: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts, InputFormat::Auto)?;
        let format = parse_format_opt(format, request.format)?;
        let parsed = self
            .engine
            .parse_input_text(
                input,
                format,
                ParseOptions {
                    display: request.layout.display,
                },
            )
            .map_err(|error| throw_error(&error))?;
        to_js_value(&parsed)
    }

    /// Returns IR, virtual model, font metrics, diagnostics and losses without rendering.
    #[wasm_bindgen(unchecked_return_type = "Inspection")]
    pub fn inspect(
        &self,
        input: &str,
        format: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts, InputFormat::Auto)?;
        let format = parse_format_opt(format, request.format)?;
        let inspection = self
            .engine
            .inspect_with_format(input, format, request.layout)
            .map_err(|error| throw_error(&error))?;
        to_js_value(&inspection)
    }

    /// Returns inline measurements without rendering.
    #[wasm_bindgen(unchecked_return_type = "Measurements")]
    pub fn measure(
        &self,
        input: &str,
        format: Option<String>,
        opts: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts, InputFormat::Auto)?;
        let format = parse_format_opt(format, request.format)?;
        let measurements = self
            .engine
            .measure_with_format(input, format, request.layout)
            .map_err(|error| throw_error(&error))?;
        to_js_value(&measurements)
    }

    /// Validates input and returns a structured report without layout or rendering.
    #[wasm_bindgen(unchecked_return_type = "ValidationReport")]
    pub fn validate(&self, input: &str, format: Option<String>) -> Result<JsValue, JsValue> {
        let format = parse_format_opt(format, InputFormat::Auto)?;
        let report = self.engine.validate_input(input.as_bytes(), format);
        to_js_value(&report)
    }

    /// Lays out any input format and returns Scene metrics in em.
    #[wasm_bindgen(unchecked_return_type = "SceneInfo")]
    pub fn layout(&self, input: &str, opts: Option<JsValue>) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts, InputFormat::Tex)?;
        let output = self
            .engine
            .layout_with_format(input, request.format, request.layout)
            .map_err(|error| throw_error(&error))?;
        to_js_value(&SceneInfo {
            width: output.scene.width,
            ascent: output.scene.ascent,
            descent: output.scene.descent,
        })
    }

    /// Lays out any input format and returns canvas draw commands in pixels.
    ///
    /// The optional `color` field in `opts` overrides the default color for items without an explicit color.
    #[wasm_bindgen(js_name = sceneToCommands, unchecked_return_type = "DrawCommands")]
    #[allow(non_snake_case)]
    pub fn scene_to_commands(
        &self,
        input: &str,
        opts: Option<JsValue>,
        pxPerEm: f64,
    ) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts, InputFormat::Tex)?;
        let render_opts = render_options(pxPerEm, request.default_color)?;
        let output = self
            .engine
            .layout_with_format(input, request.format, request.layout)
            .map_err(|error| throw_error(&error))?;
        let commands = scene_to_commands(&output.scene, self.engine.fonts(), &render_opts)
            .map_err(|error| throw_error(&error))?;
        to_js_value(&commands)
    }

    /// Parses any input format and returns a MathML Core element for accessibility.
    #[wasm_bindgen(js_name = renderMathMl)]
    pub fn render_mathml(&self, input: &str, opts: Option<JsValue>) -> Result<String, JsValue> {
        let request = parse_request_options(opts, InputFormat::Tex)?;
        let parsed = self
            .engine
            .parse_input_text(
                input,
                request.format,
                ParseOptions {
                    display: request.layout.display,
                },
            )
            .map_err(|error| throw_error(&error))?;
        Ok(to_math_ml_document_with_display(
            &parsed.document,
            request.layout.display,
        ))
    }

    /// Lays out any input format and renders a complete vector PDF document.
    #[wasm_bindgen(js_name = renderPdf)]
    #[allow(non_snake_case)]
    pub fn render_pdf(
        &self,
        input: &str,
        opts: Option<JsValue>,
        ptPerEm: f64,
    ) -> Result<Vec<u8>, JsValue> {
        let request = parse_request_options(opts, InputFormat::Tex)?;
        if !(ptPerEm.is_finite() && ptPerEm > 0.0) {
            return Err(invalid_argument("ptPerEm must be finite and positive"));
        }
        let output = self
            .engine
            .layout_with_format(input, request.format, request.layout)
            .map_err(|error| throw_error(&error))?;
        let pdf_options = PdfOptions {
            pt_per_em: ptPerEm,
            default_color: request.default_color.unwrap_or(Color::BLACK),
            ..PdfOptions::default()
        };
        mathwright_pdf::render_pdf(&output.scene, self.engine.fonts(), &pdf_options)
            .map_err(|error| throw_error(&error))
    }

    /// Lays out any input format and renders a self-contained SVG string.
    #[wasm_bindgen(js_name = renderSvg)]
    #[allow(non_snake_case)]
    pub fn render_svg(
        &self,
        input: &str,
        opts: Option<JsValue>,
        pxPerEm: f64,
    ) -> Result<String, JsValue> {
        let request = parse_request_options(opts, InputFormat::Tex)?;
        let render_opts = render_options(pxPerEm, request.default_color)?;
        let output = self
            .engine
            .layout_with_format(input, request.format, request.layout)
            .map_err(|error| throw_error(&error))?;
        mathwright_render::render_scene(
            &output.scene,
            self.engine.fonts(),
            SvgBackend::new(SvgOptions::default()),
            &render_opts,
        )
        .map_err(|error| throw_error(&error))
    }

    /// Clears the layout cache.
    #[wasm_bindgen(js_name = clearCache)]
    pub fn clear_cache(&self) {
        self.engine.clear_cache();
    }

    /// Lays out any input format and renders straight RGBA pixels into an object with an `ArrayBuffer`.
    #[wasm_bindgen(js_name = renderRgba, unchecked_return_type = "RgbaResult")]
    #[allow(non_snake_case)]
    pub fn render_rgba(
        &self,
        input: &str,
        opts: Option<JsValue>,
        pxPerEm: f64,
    ) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts, InputFormat::Tex)?;
        let render_opts = render_options(pxPerEm, request.default_color)?;
        let output = self
            .engine
            .layout_with_format(input, request.format, request.layout)
            .map_err(|error| throw_error(&error))?;
        let image = mathwright_render::render_scene(
            &output.scene,
            self.engine.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &render_opts,
        )
        .map_err(|error| throw_error(&error))?;
        let object = js_sys::Object::new();
        let _ = Reflect::set(
            &object,
            &JsValue::from_str("width"),
            &JsValue::from_f64(f64::from(image.width)),
        );
        let _ = Reflect::set(
            &object,
            &JsValue::from_str("height"),
            &JsValue::from_f64(f64::from(image.height)),
        );
        let buffer: JsValue = bytes_to_array_buffer(&image.data).into();
        let _ = Reflect::set(&object, &JsValue::from_str("data"), &buffer);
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
  | "ast-json"
  | "auto";

export interface EngineOptions {
  /** Maximum layout cache entries. */
  cacheEntries?: number;
}

export interface LayoutOptions {
  /** Display style at the root formula. */
  display?: boolean;
  /** Input format; defaults to tex for rendering and auto for parsing. */
  format?: InputFormat;
  /** Default color as a CSS hex string for rendering. */
  color?: string;
}

export interface SceneInfo {
  width: number;
  ascent: number;
  descent: number;
}

export interface RgbaResult {
  width: number;
  height: number;
  data: ArrayBuffer;
}

export interface DrawCommand {
  d: string;
  fill?: string;
  stroke?: string;
  strokeWidth?: number;
}

export interface DrawCommands {
  width: number;
  height: number;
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
  input_format: string | null;
  details: unknown;
}

export interface Loss {
  kind: string;
  code: string;
  message: string;
  span: SourceSpan | null;
  path: string | null;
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
  format: string;
  document: MathIrDocument;
  diagnostics: Diagnostic[];
  source_map: SourceMapEntry[];
  losses: Loss[];
}

export interface Inspection {
  document: MathIrDocument;
  model: Record<string, unknown>;
  font_metrics: Record<string, unknown>;
  diagnostics: Diagnostic[];
  losses: Loss[];
}

export interface Measurements {
  units: string;
  width: number;
  ascent: number;
  descent: number;
  height: number;
  baseline: number;
  ink_bounds: Record<string, unknown> | null;
  layout_version: number;
  layout_fingerprint: string;
}

export interface ValidationReport {
  valid: boolean;
  format: string | null;
  diagnostics: Diagnostic[];
}

export interface SchemaVersions {
  math_ir: string;
  model: string;
  font_metrics: string;
  tex: string;
  ast_json: string;
  mathml: string;
  unicode_math: string;
  typst_math: string;
  omml: string;
  scene_internal: number;
  layout: number;
  diagnostic: string;
  measurements: string;
}

export interface InputCapability {
  format: string;
  versions: string[];
  supported: string[];
  unsupported: string[];
  unknown_attribute_policy: string;
  loss_codes: string[];
}

export interface CapabilityDeviation {
  platform: string;
  capability: string;
  reason: string;
  impact: string;
}

export interface Capabilities {
  schema_version: string;
  host: string;
  engine_version: string;
  schemas: SchemaVersions;
  inputs: InputCapability[];
  outputs: string[];
  operations: string[];
  features: string[];
  limits: Record<string, number>;
  thread_model: Record<string, unknown>;
  deterministic: boolean;
  deviations: CapabilityDeviation[];
}

export interface MathwrightError extends Error {
  name: "MathwrightError";
  code: number;
  kind: string;
  offset?: number;
}
"#;

/// Returns the adapter version string.
#[wasm_bindgen(js_name = version)]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
