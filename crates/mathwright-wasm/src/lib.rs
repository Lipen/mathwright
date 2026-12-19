//! WASM adapter for Mathwright built with wasm-bindgen.
//!
//! The JavaScript class [`MathwrightEngine`] wraps the Rust engine for browser and SSR
//! hosts. Errors are thrown as `Error` instances named `MathwrightError` carrying `code`,
//! `kind` and optional `offset` properties.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::sync::Arc;

use js_sys::{ArrayBuffer, Error, Reflect, Uint8Array};
use mathwright_core::{
    Engine, InputFormat, LayoutOptions, MathwrightError, ParseOptions, parse_input_format,
    to_math_ml_document_with_display,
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

fn error_code(error: &MathwrightError) -> (&'static str, u32, Option<usize>) {
    match error {
        MathwrightError::Parse { offset, .. } => ("parse", 2, Some(*offset)),
        MathwrightError::Unsupported { offset, .. } => ("unsupported", 3, Some(*offset)),
        MathwrightError::MissingGlyph { .. } => ("missing_glyph", 4, None),
        MathwrightError::Font { .. } => ("font", 5, None),
        MathwrightError::ResourceLimit { .. } => ("resource_limit", 6, None),
        MathwrightError::Frontend { offset, .. } => ("frontend", 11, *offset),
        MathwrightError::Ir { .. } => ("ir", 10, None),
        MathwrightError::Scene { .. } => ("scene", 7, None),
        MathwrightError::Render { .. } => ("render", 8, None),
        MathwrightError::Internal { .. } => ("internal", 9, None),
    }
}

fn throw_error(error: &MathwrightError) -> JsValue {
    let (kind, code, offset) = error_code(error);
    let js_error = Error::new(&error.message());
    let base: JsValue = js_error.into();
    let _ = Reflect::set(
        &base,
        &JsValue::from_str("name"),
        &JsValue::from_str("MathwrightError"),
    );
    let _ = Reflect::set(&base, &JsValue::from_str("kind"), &JsValue::from_str(kind));
    let _ = Reflect::set(
        &base,
        &JsValue::from_str("code"),
        &JsValue::from_f64(f64::from(code)),
    );
    if let Some(offset) = offset {
        let _ = Reflect::set(
            &base,
            &JsValue::from_str("offset"),
            &JsValue::from_f64(offset as f64),
        );
    }
    base
}

fn invalid_argument(message: &str) -> JsValue {
    let js_error = Error::new(message);
    let base: JsValue = js_error.into();
    let _ = Reflect::set(
        &base,
        &JsValue::from_str("name"),
        &JsValue::from_str("MathwrightError"),
    );
    let _ = Reflect::set(
        &base,
        &JsValue::from_str("kind"),
        &JsValue::from_str("invalid_argument"),
    );
    let _ = Reflect::set(&base, &JsValue::from_str("code"), &JsValue::from_f64(1.0));
    base
}

fn parse_format(format: &str) -> Result<mathwright_core::InputFormat, JsValue> {
    parse_input_format(format).map_err(|message| invalid_argument(&message))
}

fn parse_request_options(opts: JsValue) -> Result<RequestOptions, JsValue> {
    if opts.is_undefined() || opts.is_null() {
        return Ok(RequestOptions {
            layout: LayoutOptions::default(),
            format: InputFormat::Tex,
            default_color: None,
        });
    }
    let parsed: LayoutOpts = serde_wasm_bindgen::from_value(opts)
        .map_err(|error| invalid_argument(&error.to_string()))?;
    let format = match parsed.format.as_deref() {
        Some(format) => parse_format(format)?,
        None => InputFormat::Tex,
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
    /// Creates an empty engine with default limits.
    #[wasm_bindgen(constructor)]
    pub fn new() -> MathwrightEngine {
        MathwrightEngine {
            engine: Engine::new(),
        }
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
        self.engine
            .register_text_font(name, bytes)
            .map_err(|error| throw_error(&error))
    }

    /// Sets the default math font by id.
    #[wasm_bindgen(js_name = setDefaultMathFont)]
    pub fn set_default_math_font(&mut self, id: u32) -> Result<(), JsValue> {
        self.engine
            .set_default_math_font(id)
            .map_err(|error| throw_error(&error))
    }

    /// Returns machine-readable host capabilities.
    pub fn capabilities(&self) -> Result<JsValue, JsValue> {
        let mut capabilities = self
            .engine
            .host_capabilities("wasm-browser")
            .with_output("svg")
            .with_output("pdf")
            .with_output("rgba")
            .with_output("canvas-commands")
            .with_output("mathml")
            .with_operation("render");
        capabilities.thread_model = mathwright_core::ThreadModel {
            parallel_calls: false,
            serialized_access: true,
            notes: "WASM adapter runs on the JavaScript thread and owns one engine per instance"
                .to_string(),
        };
        to_js_value(&capabilities)
    }

    /// Parses any supported input format into canonical Math IR and diagnostics.
    pub fn parse(&self, input: &str, format: &str, opts: JsValue) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts)?;
        let format = parse_format(format)?;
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
    pub fn inspect(&self, input: &str, format: &str, opts: JsValue) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts)?;
        let format = parse_format(format)?;
        let inspection = self
            .engine
            .inspect_with_format(input, format, request.layout)
            .map_err(|error| throw_error(&error))?;
        to_js_value(&inspection)
    }

    /// Returns inline measurements without rendering.
    pub fn measure(&self, input: &str, format: &str, opts: JsValue) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts)?;
        let format = parse_format(format)?;
        let measurements = self
            .engine
            .measure_with_format(input, format, request.layout)
            .map_err(|error| throw_error(&error))?;
        to_js_value(&measurements)
    }

    /// Validates input and returns a structured report without layout or rendering.
    pub fn validate(&self, input: &str, format: &str) -> Result<JsValue, JsValue> {
        let format = parse_format(format)?;
        let report = self.engine.validate_input(input.as_bytes(), format);
        to_js_value(&report)
    }

    /// Lays out any input format and returns Scene metrics in em.
    pub fn layout(&self, input: &str, opts: JsValue) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts)?;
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
    /// The optional `color` field in `opts` overrides the default color for items without
    /// an explicit color.
    #[wasm_bindgen(js_name = sceneToCommands)]
    pub fn scene_to_commands(
        &self,
        input: &str,
        opts: JsValue,
        px_per_em: f64,
    ) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts)?;
        let render_opts = render_options(px_per_em, request.default_color)?;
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
    pub fn render_mathml(&self, input: &str, opts: JsValue) -> Result<String, JsValue> {
        let request = parse_request_options(opts)?;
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
    pub fn render_pdf(
        &self,
        input: &str,
        opts: JsValue,
        pt_per_em: f64,
    ) -> Result<Vec<u8>, JsValue> {
        let request = parse_request_options(opts)?;
        if !(pt_per_em.is_finite() && pt_per_em > 0.0) {
            return Err(invalid_argument("ptPerEm must be finite and positive"));
        }
        let output = self
            .engine
            .layout_with_format(input, request.format, request.layout)
            .map_err(|error| throw_error(&error))?;
        let pdf_options = PdfOptions {
            pt_per_em,
            default_color: request.default_color.unwrap_or(Color::BLACK),
            ..PdfOptions::default()
        };
        mathwright_pdf::render_pdf(&output.scene, self.engine.fonts(), &pdf_options)
            .map_err(|error| throw_error(&error))
    }

    /// Lays out any input format and renders a self-contained SVG string.
    #[wasm_bindgen(js_name = renderSvg)]
    pub fn render_svg(
        &self,
        input: &str,
        opts: JsValue,
        px_per_em: f64,
    ) -> Result<String, JsValue> {
        let request = parse_request_options(opts)?;
        let render_opts = render_options(px_per_em, request.default_color)?;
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

    /// Lays out any input format and renders straight RGBA pixels into an object with an `ArrayBuffer`.
    #[wasm_bindgen(js_name = renderRgba)]
    pub fn render_rgba(
        &self,
        input: &str,
        opts: JsValue,
        px_per_em: f64,
    ) -> Result<JsValue, JsValue> {
        let request = parse_request_options(opts)?;
        let render_opts = render_options(px_per_em, request.default_color)?;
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
        Self::new()
    }
}

/// Returns the adapter version string.
#[wasm_bindgen(js_name = version)]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
