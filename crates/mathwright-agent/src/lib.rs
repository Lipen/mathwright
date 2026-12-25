//! Agent-first response contracts and shared operations.
//!
//! This crate owns the stable JSON envelope, artifact metadata, deterministic hashes, capabilities assembly and the shared render operation used by the CLI and MCP hosts.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use mathwright_core::{Diagnostic, InputFormat, Limits, MathwrightError, SchemaVersions};
#[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
use mathwright_core::{LayoutOptions, RequestOptions};
use mathwright_scene::Color;

pub use mathwright_core::DiagnosticStage;

/// Schema version of the common agent response envelope.
pub use mathwright_contract::AGENT_RESPONSE_SCHEMA_VERSION;

/// Returns the build hash embedded in this build, when available.
pub fn build_hash() -> &'static str {
    option_env!("MATHWRIGHT_BUILD_HASH")
        .or(option_env!("GITHUB_SHA"))
        .unwrap_or("local")
}

/// Engine identity included in every agent response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EngineInfo {
    /// Package version of the engine.
    pub version: String,
    /// Build commit or explicit build hash.
    pub build_hash: String,
    /// Schema versions implemented by this build.
    pub schemas: SchemaVersions,
}

impl EngineInfo {
    /// Returns the identity of the current build.
    pub fn current() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            build_hash: build_hash().to_string(),
            schemas: SchemaVersions::current(),
        }
    }
}

/// Metadata for one deterministic output artifact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    /// Semantic artifact kind.
    pub kind: String,
    /// Serialized format.
    pub format: String,
    /// Exact artifact size in bytes.
    pub size: u64,
    /// SHA-256 hash of the exact artifact bytes as lowercase hex.
    pub sha256: String,
    /// Engine version that produced the artifact.
    pub engine_version: String,
    /// Optional width in pixels for raster and Canvas artifacts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Optional height in pixels for raster and Canvas artifacts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Optional explicit output path when written by a CLI host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Artifact {
    /// Computes metadata for exact artifact bytes.
    pub fn from_bytes(kind: impl Into<String>, format: impl Into<String>, bytes: &[u8]) -> Self {
        Self {
            kind: kind.into(),
            format: format.into(),
            size: bytes.len() as u64,
            sha256: sha256_hex(bytes),
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            width: None,
            height: None,
            path: None,
        }
    }

    /// Attaches pixel dimensions.
    pub fn with_dimensions(mut self, width: u32, height: u32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    /// Attaches an explicit output path.
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Verifies that bytes still match the recorded metadata.
    pub fn matches(&self, bytes: &[u8]) -> bool {
        self.size == bytes.len() as u64 && self.sha256 == sha256_hex(bytes)
    }
}

/// Computes lowercase SHA-256 hex for arbitrary bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest: [u8; 32] = Sha256::digest(bytes).into();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

/// Common response envelope for every machine-readable CLI and MCP operation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseEnvelope<T = serde_json::Value> {
    /// Envelope schema version.
    pub schema_version: String,
    /// Whether the operation succeeded.
    pub ok: bool,
    /// Operation payload, absent on failures without a report.
    pub result: Option<T>,
    /// Structured diagnostics attached to this response.
    pub diagnostics: Vec<Diagnostic>,
    /// Metadata for artifacts produced by this operation.
    pub artifacts: Vec<Artifact>,
    /// Engine identity and schema versions used for this response.
    pub engine: EngineInfo,
}

impl<T> ResponseEnvelope<T> {
    /// Builds a successful response.
    pub fn success(result: T, diagnostics: Vec<Diagnostic>, artifacts: Vec<Artifact>) -> Self {
        Self {
            schema_version: AGENT_RESPONSE_SCHEMA_VERSION.to_string(),
            ok: true,
            result: Some(result),
            diagnostics,
            artifacts,
            engine: EngineInfo::current(),
        }
    }

    /// Builds a failed response without a result payload.
    pub fn failure(diagnostics: Vec<Diagnostic>, artifacts: Vec<Artifact>) -> Self {
        Self {
            schema_version: AGENT_RESPONSE_SCHEMA_VERSION.to_string(),
            ok: false,
            result: None,
            diagnostics,
            artifacts,
            engine: EngineInfo::current(),
        }
    }

    /// Builds a failed response that still carries a structured report.
    pub fn failure_with_result(
        result: T,
        diagnostics: Vec<Diagnostic>,
        artifacts: Vec<Artifact>,
    ) -> Self {
        Self {
            schema_version: AGENT_RESPONSE_SCHEMA_VERSION.to_string(),
            ok: false,
            result: Some(result),
            diagnostics,
            artifacts,
            engine: EngineInfo::current(),
        }
    }
}

impl<T: Serialize> ResponseEnvelope<T> {
    /// Serializes this envelope as pretty JSON.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Builds a diagnostic list from one engine error.
pub fn error_diagnostics(error: &MathwrightError, input_format: Option<&str>) -> Vec<Diagnostic> {
    vec![error.to_diagnostic(input_format)]
}

/// Builds the capabilities document shared by every agent host.
pub fn capabilities_for_host(
    engine: &mathwright_core::Engine,
    host: &str,
    bundled_lm_math: bool,
) -> mathwright_core::Capabilities {
    let mut capabilities = engine.host_capabilities(host);
    #[cfg(feature = "svg")]
    {
        capabilities = capabilities.with_output("svg");
    }
    #[cfg(feature = "pdf")]
    {
        capabilities = capabilities.with_output("pdf");
    }
    #[cfg(feature = "raster")]
    {
        capabilities = capabilities.with_output("png").with_output("rgba");
    }
    #[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
    {
        capabilities = capabilities.with_output("canvas-commands");
    }
    capabilities = capabilities
        .with_output("mathml")
        .with_output("json")
        .with_operations(mathwright_contract::AGENT_OPERATIONS)
        .with_feature("agent-response/1");
    #[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
    {
        capabilities = capabilities.with_operations(mathwright_contract::AGENT_RENDER_OPERATIONS);
    }
    if bundled_lm_math {
        capabilities = capabilities.with_feature("bundled-lm-math");
    }
    capabilities
}

/// Supported public artifact kinds for the agent surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArtifactKind {
    /// Self-contained SVG.
    Svg,
    /// Vector PDF.
    Pdf,
    /// PNG-encoded raster image.
    Png,
    /// Raw straight RGBA bytes.
    Rgba,
    /// Pixel-space Canvas draw commands as JSON.
    CanvasCommands,
    /// MathML Core document.
    Mathml,
}

impl ArtifactKind {
    /// Stable machine-readable artifact kind name.
    pub fn as_str(self) -> &'static str {
        match self {
            ArtifactKind::Svg => "svg",
            ArtifactKind::Pdf => "pdf",
            ArtifactKind::Png => "png",
            ArtifactKind::Rgba => "rgba",
            ArtifactKind::CanvasCommands => "canvas-commands",
            ArtifactKind::Mathml => "mathml",
        }
    }

    /// Stable serialized format name.
    pub fn format(self) -> &'static str {
        match self {
            ArtifactKind::Svg => "svg",
            ArtifactKind::Pdf => "pdf",
            ArtifactKind::Png => "png",
            ArtifactKind::Rgba => "raw-rgba",
            ArtifactKind::CanvasCommands => "json",
            ArtifactKind::Mathml => "mathml",
        }
    }
}

impl fmt::Display for ArtifactKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for ArtifactKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "svg" => Ok(ArtifactKind::Svg),
            "pdf" => Ok(ArtifactKind::Pdf),
            "png" => Ok(ArtifactKind::Png),
            "rgba" => Ok(ArtifactKind::Rgba),
            "canvas" | "canvas-commands" | "commands" => Ok(ArtifactKind::CanvasCommands),
            "mathml" | "mml" => Ok(ArtifactKind::Mathml),
            other => Err(format!(
                "unknown artifact kind {other:?}, expected svg, pdf, png, rgba, canvas-commands or mathml"
            )),
        }
    }
}

/// Shared settings for input parsing and artifact rendering.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentRenderOptions {
    /// Input format; defaults to canonical TeX.
    pub format: InputFormat,
    /// Display style at the root.
    pub display: bool,
    /// Pixels per em.
    pub px_per_em: f64,
    /// Explicit default color; absent keeps SVG and Canvas output theme-aware.
    pub color: Option<Color>,
    /// Enable Type3 text layer in PDF artifacts.
    pub pdf_text: bool,
    /// Optional request-scoped TeX preamble source.
    pub preamble: Option<String>,
    /// Optional complete resource-limit override for this render request.
    pub limits: Option<Limits>,
}

impl Default for AgentRenderOptions {
    fn default() -> Self {
        Self {
            format: InputFormat::Tex,
            display: false,
            px_per_em: 24.0,
            color: None,
            pdf_text: false,
            preamble: None,
            limits: None,
        }
    }
}

/// One rendered artifact with exact bytes and metadata.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentArtifact {
    /// Artifact metadata.
    pub artifact: Artifact,
    /// Exact artifact bytes.
    pub bytes: Vec<u8>,
}

/// Shared render result for one input across requested artifact kinds.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentRenderOutput {
    /// Selected input format.
    pub input_format: InputFormat,
    /// Display style used for layout.
    pub display: bool,
    /// Layout width in em.
    pub width: f64,
    /// Layout ascent in em.
    pub ascent: f64,
    /// Layout descent in em.
    pub descent: f64,
    /// Number of Scene paint items.
    pub items: usize,
    /// Combined parse and layout diagnostics, including frontend loss warnings.
    pub diagnostics: Vec<Diagnostic>,
    /// Rendered artifacts in requested order.
    pub artifacts: Vec<AgentArtifact>,
}

/// Renders requested artifacts in one parse and layout pass.
#[cfg(any(feature = "svg", feature = "raster", feature = "pdf"))]
pub fn render_artifacts(
    engine: &mathwright_core::Engine,
    input: &[u8],
    options: &AgentRenderOptions,
    requested: &[ArtifactKind],
) -> Result<AgentRenderOutput, MathwrightError> {
    if !(options.px_per_em.is_finite() && options.px_per_em > 0.0) {
        return Err(MathwrightError::render(format!(
            "px_per_em must be finite and positive, got {}",
            options.px_per_em
        )));
    }
    let effective_limits = options
        .limits
        .clone()
        .unwrap_or_else(|| engine.limits().clone());
    if options.px_per_em > effective_limits.max_font_size_px as f64 {
        return Err(MathwrightError::ResourceLimit {
            kind: mathwright_core::LimitKind::FontSize,
            limit: effective_limits.max_font_size_px,
            actual: options.px_per_em.ceil() as u64,
        });
    }
    if engine.fonts().default_math().is_none() {
        return Err(MathwrightError::font("no default math font registered"));
    }
    let request = RequestOptions {
        format: options.format,
        display: options.display,
        preamble: options.preamble.clone(),
        limits: options.limits.clone(),
        inspect: None,
    };
    let (input_format, layout_output, parsed_for_mathml, diagnostics) = if options.limits.is_some()
    {
        let input_format = if options.format == InputFormat::Auto {
            engine.parse_request(input, &request)?.format
        } else {
            options.format
        };
        let layout_output = engine.layout_request(input, &request)?;
        let diagnostics = layout_output.diagnostics.clone();
        (input_format, layout_output, None, diagnostics)
    } else {
        let parsed = engine.parse_request(input, &request)?;
        let input_format = parsed.format;
        let layout_output = engine.layout_ir(
            &parsed.document,
            LayoutOptions {
                display: options.display,
            },
        )?;
        let mut diagnostics = parsed.diagnostics.clone();
        for diagnostic in &layout_output.diagnostics {
            if !diagnostics.contains(diagnostic) {
                diagnostics.push(diagnostic.clone());
            }
        }
        (input_format, layout_output, Some(parsed), diagnostics)
    };
    let mut layout_output = layout_output;
    if let Some(group) = layout_output.scene.groups.first_mut()
        && let Ok(text) = std::str::from_utf8(input)
    {
        group.tex = Some(std::sync::Arc::from(text));
    }
    let scene = &layout_output.scene;
    let mathml_document = match parsed_for_mathml {
        Some(parsed) => Some(parsed.document),
        None if requested.contains(&ArtifactKind::Mathml) => {
            Some(engine.parse_request(input, &request)?.document)
        }
        None => None,
    };
    let resolved_color = options.color.unwrap_or(Color::BLACK);
    let color_mode = if options.color.is_some() {
        mathwright_render::ColorMode::Resolved
    } else {
        mathwright_render::ColorMode::CurrentColor
    };
    let theme_render_options = mathwright_render::RenderOptions {
        px_per_em: options.px_per_em,
        default_color: resolved_color,
        viewport: None,
        color_mode,
    };
    let resolved_render_options = mathwright_render::RenderOptions {
        px_per_em: options.px_per_em,
        default_color: resolved_color,
        viewport: None,
        color_mode: mathwright_render::ColorMode::Resolved,
    };
    let mut artifacts = Vec::with_capacity(requested.len());
    for kind in requested {
        let (bytes, width, height) = match kind {
            ArtifactKind::Svg => {
                #[cfg(feature = "svg")]
                {
                    let svg_options = mathwright_svg::SvgOptions {
                        color_mode,
                        ..mathwright_svg::SvgOptions::default()
                    };
                    let svg = mathwright_render::render_scene(
                        scene,
                        engine.fonts(),
                        mathwright_svg::SvgBackend::new(svg_options),
                        &theme_render_options,
                    )?;
                    (svg.into_bytes(), None, None)
                }
                #[cfg(not(feature = "svg"))]
                {
                    return Err(MathwrightError::render(
                        "SVG artifact is not enabled in this build",
                    ));
                }
            }
            ArtifactKind::Pdf => {
                #[cfg(feature = "pdf")]
                {
                    let pdf_options = mathwright_pdf::PdfOptions {
                        pt_per_em: options.px_per_em,
                        default_color: resolved_color,
                        text: if options.pdf_text {
                            mathwright_pdf::PdfTextMode::Text
                        } else {
                            mathwright_pdf::PdfTextMode::PathOnly
                        },
                        ..mathwright_pdf::PdfOptions::default()
                    };
                    let pdf = mathwright_pdf::render_pdf(scene, engine.fonts(), &pdf_options)?;
                    (pdf, None, None)
                }
                #[cfg(not(feature = "pdf"))]
                {
                    return Err(MathwrightError::render(
                        "PDF artifact is not enabled in this build",
                    ));
                }
            }
            ArtifactKind::Png | ArtifactKind::Rgba => {
                #[cfg(feature = "raster")]
                {
                    let raster_options = mathwright_raster::RasterOptions {
                        max_dimension_px: u32::try_from(effective_limits.max_dimension_px)
                            .unwrap_or(u32::MAX),
                        max_pixels: effective_limits.max_pixels,
                        max_font_size_px: effective_limits.max_font_size_px as f64,
                        ..mathwright_raster::RasterOptions::default()
                    };
                    let image = mathwright_render::render_scene(
                        scene,
                        engine.fonts(),
                        mathwright_raster::RasterBackend::new(raster_options),
                        &resolved_render_options,
                    )?;
                    let width = Some(image.width);
                    let height = Some(image.height);
                    if *kind == ArtifactKind::Png {
                        let bytes = mathwright_raster::encode_png(&image)?;
                        (bytes, width, height)
                    } else {
                        (image.data, width, height)
                    }
                }
                #[cfg(not(feature = "raster"))]
                {
                    return Err(MathwrightError::render(
                        "raster artifacts are not enabled in this build",
                    ));
                }
            }
            ArtifactKind::CanvasCommands => {
                let draw_options =
                    mathwright_render::DrawOptions::from_render_options(&theme_render_options);
                let commands = mathwright_render::scene_to_commands_with_options(
                    scene,
                    engine.fonts(),
                    &draw_options,
                )?;
                let width = Some(commands.width.ceil().max(1.0) as u32);
                let height = Some(commands.height.ceil().max(1.0) as u32);
                let bytes = serde_json::to_vec(&commands)
                    .map_err(|error| MathwrightError::render(format!("commands json: {error}")))?;
                (bytes, width, height)
            }
            ArtifactKind::Mathml => {
                let Some(document) = &mathml_document else {
                    return Err(MathwrightError::render(
                        "MathML document is unavailable for this render request",
                    ));
                };
                let mathml =
                    mathwright_core::to_math_ml_document_with_display(document, options.display);
                (mathml.into_bytes(), None, None)
            }
        };
        if bytes.len() as u64 > effective_limits.max_output_bytes {
            return Err(MathwrightError::ResourceLimit {
                kind: mathwright_core::LimitKind::OutputBytes,
                limit: effective_limits.max_output_bytes,
                actual: bytes.len() as u64,
            });
        }
        let mut artifact = Artifact::from_bytes(kind.as_str(), kind.format(), &bytes);
        if let (Some(width), Some(height)) = (width, height) {
            artifact = artifact.with_dimensions(width, height);
        }
        artifacts.push(AgentArtifact { artifact, bytes });
    }
    Ok(AgentRenderOutput {
        input_format,
        display: options.display,
        width: scene.width,
        ascent: scene.ascent,
        descent: scene.descent,
        items: scene.items.len(),
        diagnostics,
        artifacts,
    })
}
