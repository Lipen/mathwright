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
    DiagnosticStage, Engine, ErrorInfo, ErrorKind, InputFormat, LayoutOptions as CoreLayoutOptions,
    Limits, MathwrightError, ParseOptions, parse_input_format, to_math_ml_document_with_display,
};
use mathwright_raster::{RasterBackend, RasterOptions, encode_png};
use mathwright_render::{RenderOptions, scene_to_commands};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgOptions};
use napi_derive_ohos::napi;
use napi_ohos::bindgen_prelude::*;
use napi_ohos::{Env, Error, Result, Status, Task};

const MW_ABI_VERSION: u32 = 1;

type CoreResult<T> = std::result::Result<T, ErrorInfo>;

fn error_from_info(env: &Env, info: ErrorInfo) -> Error {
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
            let mut span_object = Object::new(env)?;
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
    match build().and_then(|object| (&object).into_unknown(env)) {
        Ok(unknown) => Error::from(unknown),
        Err(_) => Error::new(Status::GenericFailure, message),
    }
}

fn math_error(error: &MathwrightError) -> ErrorInfo {
    error.info(None)
}

fn parse_format(format: Option<&str>) -> CoreResult<InputFormat> {
    match format {
        None => Ok(InputFormat::Auto),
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

fn lock_engine(engine: &Mutex<Engine>) -> CoreResult<std::sync::MutexGuard<'_, Engine>> {
    engine.lock().map_err(|_| {
        ErrorInfo::new(
            ErrorKind::Internal,
            DiagnosticStage::Host,
            "engine lock poisoned",
        )
    })
}

fn render_options(px_per_em: f64, default_color: Option<Color>) -> CoreResult<RenderOptions> {
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(ErrorInfo::invalid_argument(
            "pxPerEm must be finite and positive",
        ));
    }
    Ok(RenderOptions {
        px_per_em,
        default_color: default_color.unwrap_or(Color::BLACK),
        viewport: None,
    })
}

struct RequestOptions {
    layout: CoreLayoutOptions,
    format: InputFormat,
    default_color: Option<Color>,
}

fn request_options(
    opts: &LayoutOptions,
    default_format: InputFormat,
) -> CoreResult<RequestOptions> {
    let format = match opts.format.as_deref() {
        Some(text) => parse_input_format(text).map_err(ErrorInfo::invalid_argument)?,
        None => default_format,
    };
    let default_color = match opts.color.as_deref() {
        Some(text) => Some(
            Color::parse_hex(text)
                .ok_or_else(|| ErrorInfo::invalid_argument(format!("invalid color {text:?}")))?,
        ),
        None => None,
    };
    Ok(RequestOptions {
        layout: CoreLayoutOptions {
            display: opts.display.unwrap_or(false),
        },
        format,
        default_color,
    })
}

/// Engine constructor options.
#[napi(object)]
pub struct EngineOptions {
    /// Maximum layout cache entries.
    pub cache_entries: Option<u32>,
}

/// Layout and render options passed from ArkTS.
#[napi(object)]
pub struct LayoutOptions {
    /// Display style at the root formula.
    pub display: Option<bool>,
    /// Input format; defaults to tex for rendering and auto for parsing.
    pub format: Option<String>,
    /// Optional default color as a CSS hex string for rendering.
    pub color: Option<String>,
}

/// Scene metrics in `em`.
#[napi(object)]
pub struct SceneInfo {
    /// Total advance width in `em`.
    pub width: f64,
    /// Height above baseline in `em`.
    pub ascent: f64,
    /// Depth below baseline in `em`.
    pub descent: f64,
}

/// One draw command for Path2D.
#[napi(object)]
pub struct DrawCommand {
    /// Path data string.
    pub d: String,
    /// Fill color as CSS hex.
    pub fill: Option<String>,
    /// Stroke color as CSS hex.
    pub stroke: Option<String>,
    /// Stroke width in pixels.
    pub stroke_width: Option<f64>,
}

/// Canvas draw commands in pixels.
#[napi(object)]
pub struct DrawCommands {
    /// Canvas width in pixels.
    pub width: f64,
    /// Canvas height in pixels.
    pub height: f64,
    /// Commands in paint order.
    pub items: Vec<DrawCommand>,
}

/// RGBA raster output.
#[napi(object)]
pub struct RgbaResult {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Straight RGBA bytes.
    pub data: Uint8Array,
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

fn render_rgba_inner(
    engine: &Mutex<Engine>,
    input: &str,
    request: &RequestOptions,
    px_per_em: f64,
    expected_generation: Option<u32>,
) -> CoreResult<(u32, u32, Vec<u8>)> {
    let render_opts = render_options(px_per_em, request.default_color)?;
    let guard = lock_engine(engine)?;
    if let Some(generation) = expected_generation
        && guard.fonts().version() != generation
    {
        return Err(ErrorInfo::cancelled("cancelled"));
    }
    let output = guard
        .layout_with_format(input, request.format, request.layout)
        .map_err(|error| math_error(&error))?;
    let image = mathwright_render::render_scene(
        &output.scene,
        guard.fonts(),
        RasterBackend::new(RasterOptions::default()),
        &render_opts,
    )
    .map_err(|error| math_error(&error))?;
    Ok((image.width, image.height, image.data))
}

/// Worker task for asynchronous RGBA rendering.
pub struct RenderRgbaTask {
    engine: Arc<Mutex<Engine>>,
    input: String,
    format: InputFormat,
    display: bool,
    default_color: Option<Color>,
    px_per_em: f64,
    generation: u32,
    error_info: Option<ErrorInfo>,
}

impl Task for RenderRgbaTask {
    type Output = (u32, u32, Vec<u8>);
    type JsValue = RgbaResult;

    fn compute(&mut self) -> Result<Self::Output> {
        let request = RequestOptions {
            layout: CoreLayoutOptions {
                display: self.display,
            },
            format: self.format,
            default_color: self.default_color,
        };
        match render_rgba_inner(
            &self.engine,
            &self.input,
            &request,
            self.px_per_em,
            Some(self.generation),
        ) {
            Ok(output) => Ok(output),
            Err(info) => {
                let message = format!("MW:{}:{}", info.status_code(), info.message);
                self.error_info = Some(info);
                Err(Error::new(Status::GenericFailure, message))
            }
        }
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        let (width, height, data) = output;
        Ok(RgbaResult {
            width,
            height,
            data: Uint8Array::from(data),
        })
    }

    fn reject(&mut self, env: Env, err: Error) -> Result<Self::JsValue> {
        match self.error_info.take() {
            Some(info) => Err(error_from_info(&env, info)),
            None => Err(err),
        }
    }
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
    pub fn new(opts: EngineOptions) -> Self {
        let mut engine = Engine::new();
        if let Some(cache_entries) = opts.cache_entries {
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
        .map_err(|info| error_from_info(&env, info))
    }

    /// Sets the default math font by id.
    pub fn set_default_math_font(&mut self, env: Env, id: u32) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            engine
                .set_default_math_font(id)
                .map_err(|error| math_error(&error))
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Sets or clears the active TeX preamble.
    pub fn set_preamble(&mut self, env: Env, preamble: String) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            let compiled = engine
                .compile_preamble(&preamble)
                .map_err(|error| math_error(&error))?;
            engine.set_preamble(compiled);
            Ok(())
        })()
        .map_err(|info| error_from_info(&env, info))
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
        .map_err(|info| error_from_info(&env, info))
    }

    /// Selects the default text font by id.
    pub fn set_default_text_font(&mut self, env: Env, id: u32) -> Result<()> {
        (|| -> CoreResult<()> {
            let mut engine = lock_engine(&self.engine)?;
            engine
                .set_default_text_font(id)
                .map_err(|error| math_error(&error))
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Returns machine-readable host capabilities as an object.
    pub fn capabilities(&self, env: Env) -> Result<serde_json::Value> {
        (|| -> CoreResult<serde_json::Value> {
            let guard = lock_engine(&self.engine)?;
            let mut capabilities = guard
                .host_capabilities("ohos")
                .with_output("svg")
                .with_output("png")
                .with_output("rgba")
                .with_output("canvas-commands")
                .with_output("mathml")
                .with_operation("render")
            .with_operation("registerTextFont")
            .with_operation("setDefaultTextFont")
                .with_operation("renderRgbaAsync")
                .with_feature("ohos-napi");
            capabilities.thread_model = mathwright_core::ThreadModel {
                parallel_calls: true,
                serialized_access: true,
                notes:
                    "ArkTS calls share one Arc<Mutex<Engine>>; async RGBA work runs on a worker thread"
                        .to_string(),
            };
            to_json_value(&capabilities)
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Parses text in any supported format and returns the parsed envelope.
    pub fn parse(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: LayoutOptions,
    ) -> Result<serde_json::Value> {
        (|| -> CoreResult<serde_json::Value> {
            let request = request_options(&opts, InputFormat::Auto)?;
            let format = match format.as_deref() {
                Some(_) => parse_format(format.as_deref())?,
                None => request.format,
            };
            let guard = lock_engine(&self.engine)?;
            let parsed = guard
                .parse_input_text(
                    &input,
                    format,
                    ParseOptions {
                        display: request.layout.display,
                    },
                )
                .map_err(|error| math_error(&error))?;
            to_json_value(&parsed)
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Inspects text in any supported format without rendering.
    pub fn inspect(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: LayoutOptions,
    ) -> Result<serde_json::Value> {
        (|| -> CoreResult<serde_json::Value> {
            let request = request_options(&opts, InputFormat::Auto)?;
            let format = match format.as_deref() {
                Some(_) => parse_format(format.as_deref())?,
                None => request.format,
            };
            let guard = lock_engine(&self.engine)?;
            let inspection = guard
                .inspect_with_format(&input, format, request.layout)
                .map_err(|error| math_error(&error))?;
            to_json_value(&inspection)
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Measures text in any supported format without rendering.
    pub fn measure(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
        opts: LayoutOptions,
    ) -> Result<serde_json::Value> {
        (|| -> CoreResult<serde_json::Value> {
            let request = request_options(&opts, InputFormat::Auto)?;
            let format = match format.as_deref() {
                Some(_) => parse_format(format.as_deref())?,
                None => request.format,
            };
            let guard = lock_engine(&self.engine)?;
            let measurements = guard
                .measure_with_format(&input, format, request.layout)
                .map_err(|error| math_error(&error))?;
            to_json_value(&measurements)
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Validates text in any supported format and returns a validation report.
    pub fn validate(
        &self,
        env: Env,
        input: String,
        format: Option<String>,
    ) -> Result<serde_json::Value> {
        (|| -> CoreResult<serde_json::Value> {
            let format = parse_format(format.as_deref())?;
            let guard = lock_engine(&self.engine)?;
            let report = guard.validate_input(input.as_bytes(), format);
            to_json_value(&report)
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Lays out any input format and returns Scene metrics in em.
    pub fn layout(&self, env: Env, input: String, opts: LayoutOptions) -> Result<SceneInfo> {
        (|| -> CoreResult<SceneInfo> {
            let request = request_options(&opts, InputFormat::Tex)?;
            let guard = lock_engine(&self.engine)?;
            let output = guard
                .layout_with_format(&input, request.format, request.layout)
                .map_err(|error| math_error(&error))?;
            Ok(SceneInfo {
                width: output.scene.width,
                ascent: output.scene.ascent,
                descent: output.scene.descent,
            })
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Lays out any input format and returns draw commands for ArkUI Canvas and Path2D.
    pub fn scene_to_commands(
        &self,
        env: Env,
        input: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<DrawCommands> {
        (|| -> CoreResult<DrawCommands> {
            let request = request_options(&opts, InputFormat::Tex)?;
            let render_opts = render_options(px_per_em, request.default_color)?;
            let guard = lock_engine(&self.engine)?;
            let output = guard
                .layout_with_format(&input, request.format, request.layout)
                .map_err(|error| math_error(&error))?;
            let commands = scene_to_commands(&output.scene, guard.fonts(), &render_opts)
                .map_err(|error| math_error(&error))?;
            Ok(DrawCommands {
                width: commands.width,
                height: commands.height,
                items: commands
                    .items
                    .into_iter()
                    .map(|item| DrawCommand {
                        d: item.d,
                        fill: item.fill,
                        stroke: item.stroke,
                        stroke_width: item.stroke_width,
                    })
                    .collect(),
            })
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Lays out any input format and renders a self-contained SVG string.
    pub fn render_svg(
        &self,
        env: Env,
        input: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<String> {
        (|| -> CoreResult<String> {
            let request = request_options(&opts, InputFormat::Tex)?;
            let render_opts = render_options(px_per_em, request.default_color)?;
            let guard = lock_engine(&self.engine)?;
            let output = guard
                .layout_with_format(&input, request.format, request.layout)
                .map_err(|error| math_error(&error))?;
            mathwright_render::render_scene(
                &output.scene,
                guard.fonts(),
                SvgBackend::new(SvgOptions::default()),
                &render_opts,
            )
            .map_err(|error| math_error(&error))
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Parses any input format and returns a MathML Core element for accessibility.
    #[napi(js_name = "renderMathMl")]
    pub fn render_mathml(&self, env: Env, input: String, opts: LayoutOptions) -> Result<String> {
        (|| -> CoreResult<String> {
            let request = request_options(&opts, InputFormat::Tex)?;
            let guard = lock_engine(&self.engine)?;
            let parsed = guard
                .parse_input_text(
                    &input,
                    request.format,
                    ParseOptions {
                        display: request.layout.display,
                    },
                )
                .map_err(|error| math_error(&error))?;
            Ok(to_math_ml_document_with_display(
                &parsed.document,
                request.layout.display,
            ))
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Lays out any input format and renders straight RGBA pixels.
    pub fn render_rgba(
        &self,
        env: Env,
        input: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<RgbaResult> {
        (|| -> CoreResult<RgbaResult> {
            let request = request_options(&opts, InputFormat::Tex)?;
            let (width, height, data) =
                render_rgba_inner(&self.engine, &input, &request, px_per_em, None)?;
            Ok(RgbaResult {
                width,
                height,
                data: Uint8Array::from(data),
            })
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Lays out any input format and renders RGBA pixels on a worker thread as a Promise.
    pub fn render_rgba_async(
        &self,
        env: Env,
        input: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<AsyncTask<RenderRgbaTask>> {
        (|| -> CoreResult<AsyncTask<RenderRgbaTask>> {
            let request = request_options(&opts, InputFormat::Tex)?;
            let generation = {
                let guard = lock_engine(&self.engine)?;
                guard.fonts().version()
            };
            Ok(AsyncTask::new(RenderRgbaTask {
                engine: Arc::clone(&self.engine),
                input,
                format: request.format,
                display: request.layout.display,
                default_color: request.default_color,
                px_per_em,
                generation,
                error_info: None,
            }))
        })()
        .map_err(|info| error_from_info(&env, info))
    }

    /// Lays out any input format and returns a PNG data URI compatible with ArkUI Image and ImageSpan.
    pub fn render_png_data_uri(
        &self,
        env: Env,
        input: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<String> {
        (|| -> CoreResult<String> {
            let request = request_options(&opts, InputFormat::Tex)?;
            let render_opts = render_options(px_per_em, request.default_color)?;
            let guard = lock_engine(&self.engine)?;
            let output = guard
                .layout_with_format(&input, request.format, request.layout)
                .map_err(|error| math_error(&error))?;
            let image = mathwright_render::render_scene(
                &output.scene,
                guard.fonts(),
                RasterBackend::new(RasterOptions::default()),
                &render_opts,
            )
            .map_err(|error| math_error(&error))?;
            let png = encode_png(&image).map_err(|error| math_error(&error))?;
            Ok(format!("data:image/png;base64,{}", encode_base64(&png)))
        })()
        .map_err(|info| error_from_info(&env, info))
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

/// Returns the adapter ABI version.
#[napi]
pub fn abi_version() -> u32 {
    MW_ABI_VERSION
}
