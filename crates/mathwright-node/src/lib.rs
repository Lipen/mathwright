//! Node.js N-API adapter for Mathwright.
//!
//! This crate is a native Node addon that wraps the Mathwright engine for Node.js, Electron and server-side JavaScript.
//! It is intentionally independent from the OpenHarmony N-API adapter and exposes structured JSON results for IR, inspection, measurement and validation.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::sync::{Arc, Mutex};

use mathwright_core::{
    Engine, InputFormat, LayoutOptions as CoreLayoutOptions, Limits, MathwrightError,
    parse_input_format,
};
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{RenderOptions, scene_to_commands};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgOptions};
use napi::bindgen_prelude::*;
use napi_derive::napi;

const MW_ABI_VERSION: u32 = 1;

fn error_code(error: &MathwrightError) -> (u32, Option<usize>) {
    match error {
        MathwrightError::Parse { offset, .. } => (2, Some(*offset)),
        MathwrightError::Unsupported { offset, .. } => (3, Some(*offset)),
        MathwrightError::MissingGlyph { .. } => (4, None),
        MathwrightError::Font { .. } => (5, None),
        MathwrightError::ResourceLimit { .. } => (6, None),
        MathwrightError::Frontend { offset, .. } => (11, *offset),
        MathwrightError::Ir { .. } => (10, None),
        MathwrightError::Scene { .. } => (7, None),
        MathwrightError::Render { .. } => (8, None),
        MathwrightError::Internal { .. } => (9, None),
    }
}

fn napi_error(error: &MathwrightError) -> Error {
    let (code, offset) = error_code(error);
    let message = match offset {
        Some(offset) => format!("MW:{code}@{offset}:{}", error.message()),
        None => format!("MW:{code}:{}", error.message()),
    };
    Error::new(Status::GenericFailure, message)
}

fn invalid_argument(message: &str) -> Error {
    Error::new(Status::InvalidArg, format!("MW:1:{message}"))
}

fn lock_engine(engine: &Mutex<Engine>) -> Result<std::sync::MutexGuard<'_, Engine>> {
    engine
        .lock()
        .map_err(|_| Error::new(Status::GenericFailure, "MW:9:engine lock poisoned"))
}

fn parse_format(format: Option<String>) -> Result<InputFormat> {
    match format {
        None => Ok(InputFormat::Auto),
        Some(text) => parse_input_format(&text).map_err(|message| invalid_argument(&message)),
    }
}

fn request_options(
    opts: Option<LayoutOptions>,
    default_format: InputFormat,
) -> Result<RequestOptions> {
    let (display, format, color) = match opts {
        Some(value) => (value.display.unwrap_or(false), value.format, value.color),
        None => (false, None, None),
    };
    let format = match format {
        Some(text) => parse_input_format(&text).map_err(|message| invalid_argument(&message))?,
        None => default_format,
    };
    let default_color = match color {
        Some(text) => Some(
            Color::parse_hex(&text)
                .ok_or_else(|| invalid_argument(&format!("invalid color {text:?}")))?,
        ),
        None => None,
    };
    Ok(RequestOptions {
        layout: CoreLayoutOptions { display },
        format,
        default_color,
    })
}

fn render_options(px_per_em: f64, default_color: Option<Color>) -> Result<RenderOptions> {
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(invalid_argument("pxPerEm must be finite and positive"));
    }
    Ok(RenderOptions {
        px_per_em,
        default_color: default_color.unwrap_or(Color::BLACK),
        viewport: None,
    })
}

fn to_json_value<T: serde::Serialize>(value: &T) -> Result<serde_json::Value> {
    serde_json::to_value(value)
        .map_err(|error| Error::new(Status::GenericFailure, format!("MW:9:{error}")))
}

struct RequestOptions {
    layout: CoreLayoutOptions,
    format: InputFormat,
    default_color: Option<Color>,
}

/// Engine constructor options.
#[napi(object)]
pub struct EngineOptions {
    /// Maximum layout cache entries.
    pub cache_entries: Option<u32>,
}

/// Layout and render options.
#[napi(object)]
pub struct LayoutOptions {
    /// Display style at the root formula.
    pub display: Option<bool>,
    /// Input format. Defaults to TeX for rendering and auto-detection for parsing.
    pub format: Option<String>,
    /// Optional default color as a CSS hex string for rendering.
    pub color: Option<String>,
}

/// Scene metrics in em.
#[napi(object)]
pub struct SceneInfo {
    /// Total advance width in em.
    pub width: f64,
    /// Height above baseline in em.
    pub ascent: f64,
    /// Depth below baseline in em.
    pub descent: f64,
}

/// Straight RGBA raster output.
#[napi(object)]
pub struct RgbaResult {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Straight RGBA bytes.
    pub data: Uint8Array,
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
    pub fn register_font(&mut self, name: String, data: Uint8Array) -> Result<u32> {
        let bytes: Arc<[u8]> = Arc::from(&data[..]);
        let mut engine = lock_engine(&self.engine)?;
        let id = engine
            .register_math_font(&name, bytes)
            .map_err(|error| napi_error(&error))?;
        if engine.fonts().default_math_id().is_none() {
            engine
                .set_default_math_font(id)
                .map_err(|error| napi_error(&error))?;
        }
        Ok(id)
    }

    /// Registers a text font used by `\text{}` shaping.
    #[napi]
    pub fn register_text_font(&mut self, name: String, data: Uint8Array) -> Result<u32> {
        let bytes: Arc<[u8]> = Arc::from(&data[..]);
        let mut engine = lock_engine(&self.engine)?;
        engine
            .register_text_font(&name, bytes)
            .map_err(|error| napi_error(&error))
    }

    /// Selects the default math font by id.
    #[napi]
    pub fn set_default_math_font(&mut self, id: u32) -> Result<()> {
        let mut engine = lock_engine(&self.engine)?;
        engine
            .set_default_math_font(id)
            .map_err(|error| napi_error(&error))
    }

    /// Sets or clears the active TeX preamble.
    #[napi]
    pub fn set_preamble(&mut self, preamble: String) -> Result<()> {
        let mut engine = lock_engine(&self.engine)?;
        let compiled = engine
            .compile_preamble(&preamble)
            .map_err(|error| napi_error(&error))?;
        engine.set_preamble(compiled);
        Ok(())
    }

    /// Returns machine-readable host capabilities.
    #[napi]
    pub fn capabilities(&self) -> Result<serde_json::Value> {
        let engine = lock_engine(&self.engine)?;
        let mut capabilities = engine
            .host_capabilities("node-napi")
            .with_output("svg")
            .with_output("pdf")
            .with_output("rgba")
            .with_output("canvas-commands")
            .with_output("mathml")
            .with_operation("render")
            .with_feature("node-napi");
        capabilities.thread_model = mathwright_core::ThreadModel {
            parallel_calls: true,
            serialized_access: true,
            notes:
                "Node addon shares one Mutex<Engine>; independent engines may run in worker threads"
                    .to_string(),
        };
        to_json_value(&capabilities)
    }

    /// Parses input in any format and returns the parsed JSON envelope.
    #[napi]
    pub fn parse(
        &self,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let request = request_options(opts, InputFormat::Auto)?;
        let format = match format {
            Some(_) => parse_format(format)?,
            None => request.format,
        };
        let engine = lock_engine(&self.engine)?;
        let parsed = engine
            .parse_input_text(
                &input,
                format,
                mathwright_core::ParseOptions {
                    display: request.layout.display,
                },
            )
            .map_err(|error| napi_error(&error))?;
        to_json_value(&parsed)
    }

    /// Inspects input in any format without rendering.
    #[napi]
    pub fn inspect(
        &self,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let request = request_options(opts, InputFormat::Auto)?;
        let format = match format {
            Some(_) => parse_format(format)?,
            None => request.format,
        };
        let engine = lock_engine(&self.engine)?;
        let inspection = engine
            .inspect_with_format(&input, format, request.layout)
            .map_err(|error| napi_error(&error))?;
        to_json_value(&inspection)
    }

    /// Measures input in any format without rendering.
    #[napi]
    pub fn measure(
        &self,
        input: String,
        format: Option<String>,
        opts: Option<LayoutOptions>,
    ) -> Result<serde_json::Value> {
        let request = request_options(opts, InputFormat::Auto)?;
        let format = match format {
            Some(_) => parse_format(format)?,
            None => request.format,
        };
        let engine = lock_engine(&self.engine)?;
        let measurements = engine
            .measure_with_format(&input, format, request.layout)
            .map_err(|error| napi_error(&error))?;
        to_json_value(&measurements)
    }

    /// Validates input in any format and returns a structured report.
    #[napi]
    pub fn validate(&self, input: String, format: Option<String>) -> Result<serde_json::Value> {
        let format = parse_format(format)?;
        let engine = lock_engine(&self.engine)?;
        let report = engine.validate_input(input.as_bytes(), format);
        to_json_value(&report)
    }

    /// Lays out any input format and returns Scene metrics in em.
    #[napi]
    pub fn layout(&self, input: String, opts: Option<LayoutOptions>) -> Result<SceneInfo> {
        let request = request_options(opts, InputFormat::Tex)?;
        let engine = lock_engine(&self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(&error))?;
        Ok(SceneInfo {
            width: output.scene.width,
            ascent: output.scene.ascent,
            descent: output.scene.descent,
        })
    }

    /// Lays out any input format and returns canvas draw commands as JSON.
    #[napi]
    pub fn scene_to_commands(
        &self,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: f64,
    ) -> Result<serde_json::Value> {
        let request = request_options(opts, InputFormat::Tex)?;
        let render_opts = render_options(px_per_em, request.default_color)?;
        let engine = lock_engine(&self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(&error))?;
        let commands = scene_to_commands(&output.scene, engine.fonts(), &render_opts)
            .map_err(|error| napi_error(&error))?;
        to_json_value(&commands)
    }

    /// Lays out any input format and renders a self-contained SVG string.
    #[napi]
    pub fn render_svg(
        &self,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: f64,
    ) -> Result<String> {
        let request = request_options(opts, InputFormat::Tex)?;
        let render_opts = render_options(px_per_em, request.default_color)?;
        let engine = lock_engine(&self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(&error))?;
        mathwright_render::render_scene(
            &output.scene,
            engine.fonts(),
            SvgBackend::new(SvgOptions::default()),
            &render_opts,
        )
        .map_err(|error| napi_error(&error))
    }

    /// Parses any input format and returns a MathML Core element for accessibility.
    #[napi(js_name = "renderMathMl")]
    pub fn render_mathml(&self, input: String, opts: Option<LayoutOptions>) -> Result<String> {
        let request = request_options(opts, InputFormat::Tex)?;
        let engine = lock_engine(&self.engine)?;
        let parsed = engine
            .parse_input_text(
                &input,
                request.format,
                mathwright_core::ParseOptions {
                    display: request.layout.display,
                },
            )
            .map_err(|error| napi_error(&error))?;
        Ok(mathwright_core::to_math_ml_document_with_display(
            &parsed.document,
            request.layout.display,
        ))
    }

    /// Lays out any input format and renders straight RGBA pixels.
    #[napi]
    pub fn render_rgba(
        &self,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: f64,
    ) -> Result<RgbaResult> {
        let request = request_options(opts, InputFormat::Tex)?;
        let render_opts = render_options(px_per_em, request.default_color)?;
        let engine = lock_engine(&self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(&error))?;
        let image = mathwright_render::render_scene(
            &output.scene,
            engine.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &render_opts,
        )
        .map_err(|error| napi_error(&error))?;
        Ok(RgbaResult {
            width: image.width,
            height: image.height,
            data: Uint8Array::from(image.data),
        })
    }

    /// Lays out any input format and returns a complete vector PDF document.
    #[napi]
    pub fn render_pdf(
        &self,
        input: String,
        opts: Option<LayoutOptions>,
        pt_per_em: f64,
    ) -> Result<Buffer> {
        if !(pt_per_em.is_finite() && pt_per_em > 0.0) {
            return Err(invalid_argument("ptPerEm must be finite and positive"));
        }
        let request = request_options(opts, InputFormat::Tex)?;
        let engine = lock_engine(&self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(&error))?;
        let pdf_options = mathwright_pdf::PdfOptions {
            pt_per_em,
            default_color: request.default_color.unwrap_or(Color::BLACK),
            ..mathwright_pdf::PdfOptions::default()
        };
        let bytes = mathwright_pdf::render_pdf(&output.scene, engine.fonts(), &pdf_options)
            .map_err(|error| napi_error(&error))?;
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
