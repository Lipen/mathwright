//! OpenHarmony N-API adapter for Mathwright.
//!
//! The module name is `mathwright_ohos` and the built library is `libmathwright_ohos.so`.
//! Errors are returned as N-API errors whose message starts with `MW:<code>:` and may
//! include `@<offset>` before the colon to carry the error code and byte offset.
//! The module must never be unloaded because OHOS emulated TLS makes `dlclose` of a Rust
//! library crash. `dispose()` only clears the layout cache.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::sync::{Arc, Mutex};

use mathwright_core::{
    Engine, LayoutOptions as CoreLayoutOptions, Limits, MathwrightError, parse_input_format,
};
use mathwright_raster::{RasterBackend, RasterOptions, encode_png};
use mathwright_render::{RenderOptions, scene_to_commands};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgOptions};
use napi_derive_ohos::napi;
use napi_ohos::bindgen_prelude::*;
use napi_ohos::{Env, Error, Result, Status, Task};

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

fn tagged_message(error: &MathwrightError) -> String {
    let (code, offset) = error_code(error);
    match offset {
        Some(offset) => format!("MW:{code}@{offset}:{}", error.message()),
        None => format!("MW:{code}:{}", error.message()),
    }
}

fn napi_error(error: &MathwrightError) -> Error {
    Error::new(Status::GenericFailure, tagged_message(error))
}

fn parse_format(format: Option<&str>) -> Result<mathwright_core::InputFormat> {
    match format {
        None => Ok(mathwright_core::InputFormat::Auto),
        Some(text) => parse_input_format(text)
            .map_err(|message| Error::new(Status::InvalidArg, format!("MW:1:{message}"))),
    }
}

fn lock_engine(engine: &Mutex<Engine>) -> Result<std::sync::MutexGuard<'_, Engine>> {
    engine
        .lock()
        .map_err(|_| Error::new(Status::GenericFailure, "MW:9:engine lock poisoned"))
}

fn render_options(px_per_em: f64) -> Result<RenderOptions> {
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(Error::new(
            Status::InvalidArg,
            "MW:1:pxPerEm must be finite and positive",
        ));
    }
    Ok(RenderOptions {
        px_per_em,
        default_color: Color::BLACK,
        viewport: None,
    })
}

/// Engine constructor options.
#[napi(object)]
pub struct EngineOptions {
    /// Maximum layout cache entries.
    pub cache_entries: Option<u32>,
}

/// Layout options passed from ArkTS.
#[napi(object)]
pub struct LayoutOptions {
    /// Display style at the root formula.
    pub display: Option<bool>,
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

fn core_options(opts: &LayoutOptions) -> CoreLayoutOptions {
    CoreLayoutOptions {
        display: opts.display.unwrap_or(false),
    }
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
    tex: &str,
    opts: &LayoutOptions,
    px_per_em: f64,
    expected_generation: Option<u32>,
) -> Result<(u32, u32, Vec<u8>)> {
    let render_opts = render_options(px_per_em)?;
    let guard = lock_engine(engine)?;
    if let Some(generation) = expected_generation
        && guard.fonts().version() != generation
    {
        return Err(Error::new(Status::GenericFailure, "MW:6:cancelled"));
    }
    let output = guard
        .layout(tex, core_options(opts))
        .map_err(|error| napi_error(&error))?;
    let image = mathwright_render::render_scene(
        &output.scene,
        guard.fonts(),
        RasterBackend::new(RasterOptions::default()),
        &render_opts,
    )
    .map_err(|error| napi_error(&error))?;
    Ok((image.width, image.height, image.data))
}

/// Worker task for asynchronous RGBA rendering.
pub struct RenderRgbaTask {
    engine: Arc<Mutex<Engine>>,
    tex: String,
    display: bool,
    px_per_em: f64,
    generation: u32,
}

impl Task for RenderRgbaTask {
    type Output = (u32, u32, Vec<u8>);
    type JsValue = RgbaResult;

    fn compute(&mut self) -> Result<Self::Output> {
        let opts = LayoutOptions {
            display: Some(self.display),
        };
        render_rgba_inner(
            &self.engine,
            &self.tex,
            &opts,
            self.px_per_em,
            Some(self.generation),
        )
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        let (width, height, data) = output;
        Ok(RgbaResult {
            width,
            height,
            data: Uint8Array::from(data),
        })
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

    /// Sets the default math font by id.
    pub fn set_default_math_font(&mut self, id: u32) -> Result<()> {
        let mut engine = lock_engine(&self.engine)?;
        engine
            .set_default_math_font(id)
            .map_err(|error| napi_error(&error))
    }

    /// Returns machine-readable host capabilities as JSON.
    pub fn capabilities_json(&self) -> Result<String> {
        let guard = lock_engine(&self.engine)?;
        let mut capabilities = guard
            .host_capabilities("ohos")
            .with_output("svg")
            .with_output("png")
            .with_output("rgba")
            .with_output("canvas-commands")
            .with_output("mathml")
            .with_operation("render")
            .with_operation("renderRgbaAsync")
            .with_feature("ohos-napi");
        capabilities.thread_model = mathwright_core::ThreadModel {
            parallel_calls: true,
            serialized_access: true,
            notes:
                "ArkTS calls share one Arc<Mutex<Engine>>; async RGBA work runs on a worker thread"
                    .to_string(),
        };
        serde_json::to_string(&capabilities)
            .map_err(|error| Error::new(Status::GenericFailure, format!("MW:9:{error}")))
    }

    /// Parses text in any supported format and returns the parsed JSON envelope.
    pub fn parse_json(&self, input: String, format: Option<String>) -> Result<String> {
        let format = parse_format(format.as_deref())?;
        let guard = lock_engine(&self.engine)?;
        let parsed = guard
            .parse_input_text(&input, format, Default::default())
            .map_err(|error| napi_error(&error))?;
        serde_json::to_string(&parsed)
            .map_err(|error| Error::new(Status::GenericFailure, format!("MW:9:{error}")))
    }

    /// Inspects text in any supported format and returns JSON without rendering.
    pub fn inspect_json(
        &self,
        input: String,
        format: Option<String>,
        opts: LayoutOptions,
    ) -> Result<String> {
        let format = parse_format(format.as_deref())?;
        let guard = lock_engine(&self.engine)?;
        let inspection = guard
            .inspect_with_format(&input, format, core_options(&opts))
            .map_err(|error| napi_error(&error))?;
        serde_json::to_string(&inspection)
            .map_err(|error| Error::new(Status::GenericFailure, format!("MW:9:{error}")))
    }

    /// Measures text in any supported format and returns JSON without rendering.
    pub fn measure_json(
        &self,
        input: String,
        format: Option<String>,
        opts: LayoutOptions,
    ) -> Result<String> {
        let format = parse_format(format.as_deref())?;
        let guard = lock_engine(&self.engine)?;
        let measurements = guard
            .measure_with_format(&input, format, core_options(&opts))
            .map_err(|error| napi_error(&error))?;
        serde_json::to_string(&measurements)
            .map_err(|error| Error::new(Status::GenericFailure, format!("MW:9:{error}")))
    }

    /// Validates text in any supported format and returns a JSON validation report.
    pub fn validate_json(&self, input: String, format: Option<String>) -> Result<String> {
        let format = parse_format(format.as_deref())?;
        let guard = lock_engine(&self.engine)?;
        let report = guard.validate_input(input.as_bytes(), format);
        serde_json::to_string(&report)
            .map_err(|error| Error::new(Status::GenericFailure, format!("MW:9:{error}")))
    }

    /// Lays out TeX and returns Scene metrics in em.
    pub fn layout(&self, tex: String, opts: LayoutOptions) -> Result<SceneInfo> {
        let guard = lock_engine(&self.engine)?;
        let output = guard
            .layout(&tex, core_options(&opts))
            .map_err(|error| napi_error(&error))?;
        Ok(SceneInfo {
            width: output.scene.width,
            ascent: output.scene.ascent,
            descent: output.scene.descent,
        })
    }

    /// Lays out TeX and returns draw commands for ArkUI Canvas and Path2D.
    pub fn scene_to_commands(
        &self,
        tex: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<DrawCommands> {
        let render_opts = render_options(px_per_em)?;
        let guard = lock_engine(&self.engine)?;
        let output = guard
            .layout(&tex, core_options(&opts))
            .map_err(|error| napi_error(&error))?;
        let commands = scene_to_commands(&output.scene, guard.fonts(), &render_opts)
            .map_err(|error| napi_error(&error))?;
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
    }

    /// Lays out TeX and renders a self-contained SVG string.
    pub fn render_svg(&self, tex: String, opts: LayoutOptions, px_per_em: f64) -> Result<String> {
        let render_opts = render_options(px_per_em)?;
        let guard = lock_engine(&self.engine)?;
        let output = guard
            .layout(&tex, core_options(&opts))
            .map_err(|error| napi_error(&error))?;
        mathwright_render::render_scene(
            &output.scene,
            guard.fonts(),
            SvgBackend::new(SvgOptions::default()),
            &render_opts,
        )
        .map_err(|error| napi_error(&error))
    }

    /// Lays out TeX and renders straight RGBA pixels.
    pub fn render_rgba(
        &self,
        tex: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<RgbaResult> {
        let (width, height, data) = render_rgba_inner(&self.engine, &tex, &opts, px_per_em, None)?;
        Ok(RgbaResult {
            width,
            height,
            data: Uint8Array::from(data),
        })
    }

    /// Lays out TeX and renders RGBA pixels on a worker thread as a Promise.
    pub fn render_rgba_async(
        &self,
        tex: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<AsyncTask<RenderRgbaTask>> {
        let generation = {
            let guard = lock_engine(&self.engine)?;
            guard.fonts().version()
        };
        Ok(AsyncTask::new(RenderRgbaTask {
            engine: Arc::clone(&self.engine),
            tex,
            display: opts.display.unwrap_or(false),
            px_per_em,
            generation,
        }))
    }

    /// Lays out TeX and returns a PNG data URI compatible with ArkUI Image and ImageSpan.
    pub fn render_png_data_uri(
        &self,
        tex: String,
        opts: LayoutOptions,
        px_per_em: f64,
    ) -> Result<String> {
        let render_opts = render_options(px_per_em)?;
        let guard = lock_engine(&self.engine)?;
        let output = guard
            .layout(&tex, core_options(&opts))
            .map_err(|error| napi_error(&error))?;
        let image = mathwright_render::render_scene(
            &output.scene,
            guard.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &render_opts,
        )
        .map_err(|error| napi_error(&error))?;
        let png = encode_png(&image).map_err(|error| napi_error(&error))?;
        Ok(format!("data:image/png;base64,{}", encode_base64(&png)))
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
