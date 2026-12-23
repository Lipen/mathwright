//! Node.js N-API adapter for Mathwright.
//!
//! This crate is a native Node addon that wraps the Mathwright engine for Node.js, Electron and server-side JavaScript.
//! It is intentionally independent from the OpenHarmony N-API adapter and exposes structured JSON results for IR, inspection, measurement and validation.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::sync::{Arc, Mutex};

use mathwright_core::{
    Engine, ErrorInfo, ErrorKind, InputFormat, LayoutOptions as CoreLayoutOptions, Limits,
    MathwrightError, parse_input_format,
};
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{RenderOptions, scene_to_commands};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgOptions};
use napi::bindgen_prelude::*;
use napi_derive::napi;

const MW_ABI_VERSION: u32 = 1;

fn error_from_info(env: Env, info: ErrorInfo) -> Error {
    let message = info.message.clone();
    let build = || -> Result<Object<'_>> {
        let mut object = env.create_error(Error::new(Status::GenericFailure, message.clone()))?;
        object.set_named_property("name", "MathwrightError")?;
        object.set_named_property("status", info.status_code())?;
        object.set_named_property("kind", info.kind.as_str())?;
        object.set_named_property("code", info.code.clone())?;
        object.set_named_property("stage", info.stage.as_str())?;
        if let Some(span) = info.span {
            object.set_named_property("offset", span.start as u32)?;
            let mut span_object = Object::new(&env)?;
            span_object.set_named_property("start", span.start as u32)?;
            span_object.set_named_property("end", span.end as u32)?;
            object.set_named_property("span", span_object)?;
        }
        if let Some(format) = &info.format {
            object.set_named_property("format", format.clone())?;
        }
        if let Some(path) = &info.path {
            object.set_named_property("path", path.clone())?;
        }
        if let Some(details) = &info.details {
            object.set_named_property("details", details.clone())?;
        }
        Ok(object)
    };
    match build().and_then(|object| object.into_unknown(&env)) {
        Ok(unknown) => Error::from_unknown_without_coercion(unknown),
        Err(_) => Error::new(Status::GenericFailure, message),
    }
}

fn napi_error(env: Env, error: &MathwrightError) -> Error {
    error_from_info(env, error.info(None))
}

fn invalid_argument(env: Env, message: &str) -> Error {
    error_from_info(env, ErrorInfo::invalid_argument(message))
}

fn internal_error(env: Env, message: impl Into<String>) -> Error {
    error_from_info(
        env,
        ErrorInfo::new(
            ErrorKind::Internal,
            mathwright_core::DiagnosticStage::Host,
            message,
        ),
    )
}

fn lock_engine(env: Env, engine: &Mutex<Engine>) -> Result<std::sync::MutexGuard<'_, Engine>> {
    engine
        .lock()
        .map_err(|_| internal_error(env, "engine lock poisoned"))
}

fn parse_format(env: Env, format: Option<String>) -> Result<InputFormat> {
    match format {
        None => Ok(InputFormat::Auto),
        Some(text) => parse_input_format(&text).map_err(|message| invalid_argument(env, &message)),
    }
}

fn request_options(
    env: Env,
    opts: Option<LayoutOptions>,
    default_format: InputFormat,
) -> Result<RequestOptions> {
    let (display, format, color) = match opts {
        Some(value) => (value.display.unwrap_or(false), value.format, value.color),
        None => (false, None, None),
    };
    let format = match format {
        Some(text) => {
            parse_input_format(&text).map_err(|message| invalid_argument(env, &message))?
        }
        None => default_format,
    };
    let default_color = match color {
        Some(text) => Some(
            Color::parse_hex(&text)
                .ok_or_else(|| invalid_argument(env, &format!("invalid color {text:?}")))?,
        ),
        None => None,
    };
    Ok(RequestOptions {
        layout: CoreLayoutOptions { display },
        format,
        default_color,
    })
}

fn render_options(env: Env, px_per_em: f64, default_color: Option<Color>) -> Result<RenderOptions> {
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(invalid_argument(env, "pxPerEm must be finite and positive"));
    }
    Ok(RenderOptions {
        px_per_em,
        default_color: default_color.unwrap_or(Color::BLACK),
        viewport: None,
    })
}

fn to_json_value<T: serde::Serialize>(env: Env, value: &T) -> Result<serde_json::Value> {
    serde_json::to_value(value).map_err(|error| internal_error(env, error.to_string()))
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
    pub fn register_font(&mut self, env: Env, name: String, data: Uint8Array) -> Result<u32> {
        let bytes: Arc<[u8]> = Arc::from(&data[..]);
        let mut engine = lock_engine(env, &self.engine)?;
        let id = engine
            .register_math_font(&name, bytes)
            .map_err(|error| napi_error(env, &error))?;
        if engine.fonts().default_math_id().is_none() {
            engine
                .set_default_math_font(id)
                .map_err(|error| napi_error(env, &error))?;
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
            .map_err(|error| napi_error(env, &error))?;
        if engine.fonts().default_text_font_id().is_none() {
            engine
                .set_default_text_font(id)
                .map_err(|error| napi_error(env, &error))?;
        }
        Ok(id)
    }

    /// Selects the default text font by id.
    #[napi]
    pub fn set_default_text_font(&mut self, env: Env, id: u32) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        engine
            .set_default_text_font(id)
            .map_err(|error| napi_error(env, &error))
    }

    /// Selects the default math font by id.
    #[napi]
    pub fn set_default_math_font(&mut self, env: Env, id: u32) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        engine
            .set_default_math_font(id)
            .map_err(|error| napi_error(env, &error))
    }

    /// Sets or clears the active TeX preamble.
    #[napi]
    pub fn set_preamble(&mut self, env: Env, preamble: String) -> Result<()> {
        let mut engine = lock_engine(env, &self.engine)?;
        let compiled = engine
            .compile_preamble(&preamble)
            .map_err(|error| napi_error(env, &error))?;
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
            .with_operation("render")
            .with_operation("registerTextFont")
            .with_operation("setDefaultTextFont")
            .with_feature("node-napi");
        capabilities.thread_model = mathwright_core::ThreadModel {
            parallel_calls: true,
            serialized_access: true,
            notes:
                "Node addon shares one Mutex<Engine>; independent engines may run in worker threads"
                    .to_string(),
        };
        to_json_value(env, &capabilities)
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
        let request = request_options(env, opts, InputFormat::Auto)?;
        let format = match format {
            Some(_) => parse_format(env, format)?,
            None => request.format,
        };
        let engine = lock_engine(env, &self.engine)?;
        let parsed = engine
            .parse_input_text(
                &input,
                format,
                mathwright_core::ParseOptions {
                    display: request.layout.display,
                },
            )
            .map_err(|error| napi_error(env, &error))?;
        to_json_value(env, &parsed)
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
        let request = request_options(env, opts, InputFormat::Auto)?;
        let format = match format {
            Some(_) => parse_format(env, format)?,
            None => request.format,
        };
        let engine = lock_engine(env, &self.engine)?;
        let inspection = engine
            .inspect_with_format(&input, format, request.layout)
            .map_err(|error| napi_error(env, &error))?;
        to_json_value(env, &inspection)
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
        let request = request_options(env, opts, InputFormat::Auto)?;
        let format = match format {
            Some(_) => parse_format(env, format)?,
            None => request.format,
        };
        let engine = lock_engine(env, &self.engine)?;
        let measurements = engine
            .measure_with_format(&input, format, request.layout)
            .map_err(|error| napi_error(env, &error))?;
        to_json_value(env, &measurements)
    }

    /// Validates input in any format and returns a structured report.
    #[napi]
    pub fn validate(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
    ) -> Result<serde_json::Value> {
        let format = parse_format(env, format)?;
        let engine = lock_engine(env, &self.engine)?;
        let report = engine.validate_input(input.as_bytes(), format);
        to_json_value(env, &report)
    }

    /// Lays out any input format and returns Scene metrics in em.
    #[napi]
    pub fn layout(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
    ) -> Result<SceneInfo> {
        let request = request_options(env, opts, InputFormat::Tex)?;
        let engine = lock_engine(env, &self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(env, &error))?;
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
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: f64,
    ) -> Result<serde_json::Value> {
        let request = request_options(env, opts, InputFormat::Tex)?;
        let render_opts = render_options(env, px_per_em, request.default_color)?;
        let engine = lock_engine(env, &self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(env, &error))?;
        let commands = scene_to_commands(&output.scene, engine.fonts(), &render_opts)
            .map_err(|error| napi_error(env, &error))?;
        to_json_value(env, &commands)
    }

    /// Lays out any input format and renders a self-contained SVG string.
    #[napi]
    pub fn render_svg(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: f64,
    ) -> Result<String> {
        let request = request_options(env, opts, InputFormat::Tex)?;
        let render_opts = render_options(env, px_per_em, request.default_color)?;
        let engine = lock_engine(env, &self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(env, &error))?;
        mathwright_render::render_scene(
            &output.scene,
            engine.fonts(),
            SvgBackend::new(SvgOptions::default()),
            &render_opts,
        )
        .map_err(|error| napi_error(env, &error))
    }

    /// Parses any input format and returns a MathML Core element for accessibility.
    #[napi(js_name = "renderMathMl")]
    pub fn render_mathml(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
    ) -> Result<String> {
        let request = request_options(env, opts, InputFormat::Tex)?;
        let engine = lock_engine(env, &self.engine)?;
        let parsed = engine
            .parse_input_text(
                &input,
                request.format,
                mathwright_core::ParseOptions {
                    display: request.layout.display,
                },
            )
            .map_err(|error| napi_error(env, &error))?;
        Ok(mathwright_core::to_math_ml_document_with_display(
            &parsed.document,
            request.layout.display,
        ))
    }

    /// Lays out any input format and renders straight RGBA pixels.
    #[napi]
    pub fn render_rgba(
        &self,
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        px_per_em: f64,
    ) -> Result<RgbaResult> {
        let request = request_options(env, opts, InputFormat::Tex)?;
        let render_opts = render_options(env, px_per_em, request.default_color)?;
        let engine = lock_engine(env, &self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(env, &error))?;
        let image = mathwright_render::render_scene(
            &output.scene,
            engine.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &render_opts,
        )
        .map_err(|error| napi_error(env, &error))?;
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
        env: Env,
        input: String,
        opts: Option<LayoutOptions>,
        pt_per_em: f64,
    ) -> Result<Buffer> {
        if !(pt_per_em.is_finite() && pt_per_em > 0.0) {
            return Err(invalid_argument(env, "ptPerEm must be finite and positive"));
        }
        let request = request_options(env, opts, InputFormat::Tex)?;
        let engine = lock_engine(env, &self.engine)?;
        let output = engine
            .layout_with_format(&input, request.format, request.layout)
            .map_err(|error| napi_error(env, &error))?;
        let pdf_options = mathwright_pdf::PdfOptions {
            pt_per_em,
            default_color: request.default_color.unwrap_or(Color::BLACK),
            ..mathwright_pdf::PdfOptions::default()
        };
        let bytes = mathwright_pdf::render_pdf(&output.scene, engine.fonts(), &pdf_options)
            .map_err(|error| napi_error(env, &error))?;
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
