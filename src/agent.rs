//! Agent-first response contracts and shared engine operations.
//!
//! This module owns the stable JSON envelope, artifact metadata, deterministic hashes,
//! inspection filters and the shared render operation used by the CLI and MCP hosts.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use mathwright_core::{
    Diagnostic, Engine, InputFormat, Inspection, LayoutOptions, Loss, MathwrightError,
    Measurements, ParseOptions, SchemaVersions,
};
use mathwright_scene::Color;

pub use mathwright_core::DiagnosticStage;

/// Schema version of the common agent response envelope.
pub const AGENT_RESPONSE_SCHEMA_VERSION: &str = "agent-response/1";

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
    let mut capabilities = engine
        .host_capabilities(host)
        .with_output("svg")
        .with_output("pdf")
        .with_output("png")
        .with_output("rgba")
        .with_output("canvas-commands")
        .with_output("mathml")
        .with_output("json")
        .with_operation("version")
        .with_operation("capabilities")
        .with_operation("parse")
        .with_operation("validate")
        .with_operation("inspect")
        .with_operation("measure")
        .with_operation("render")
        .with_operation("verify")
        .with_operation("hash")
        .with_feature("agent-response/1");
    if bundled_lm_math {
        capabilities = capabilities.with_feature("bundled-lm-math");
    }
    capabilities
}

/// Scales em measurements into pixels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PixelMeasurements {
    /// Unit of this payload, always `px`.
    pub units: String,
    /// Pixel scale used for conversion.
    pub px_per_em: f64,
    /// Advance width in pixels.
    pub width: f64,
    /// Height above baseline in pixels.
    pub ascent: f64,
    /// Depth below baseline in pixels.
    pub descent: f64,
    /// Total height in pixels.
    pub height: f64,
    /// Baseline offset in pixels.
    pub baseline: f64,
    /// Optional ink bounds in pixels.
    pub ink_bounds: Option<mathwright_core::InkBounds>,
    /// Layout version.
    pub layout_version: u32,
    /// Deterministic layout and font fingerprint.
    pub layout_fingerprint: String,
}

/// Converts em measurements to pixel measurements.
pub fn scale_measurements(
    measurements: &Measurements,
    px_per_em: f64,
) -> Result<PixelMeasurements, MathwrightError> {
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(MathwrightError::render(format!(
            "px_per_em must be finite and positive, got {px_per_em}"
        )));
    }
    let scale = |value: f64| value * px_per_em;
    let ink_bounds = measurements
        .ink_bounds
        .map(|ink| mathwright_core::InkBounds {
            left: scale(ink.left),
            right: scale(ink.right),
            bottom: scale(ink.bottom),
            top: scale(ink.top),
        });
    Ok(PixelMeasurements {
        units: "px".to_string(),
        px_per_em,
        width: scale(measurements.width),
        ascent: scale(measurements.ascent),
        descent: scale(measurements.descent),
        height: scale(measurements.height),
        baseline: scale(measurements.baseline),
        ink_bounds,
        layout_version: measurements.layout_version,
        layout_fingerprint: measurements.layout_fingerprint.clone(),
    })
}

/// Filtering and pagination options for inspection output.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InspectionFilter {
    /// Selected sections; empty means all sections.
    pub sections: Vec<String>,
    /// Maximum virtual-model tree depth from the root.
    pub depth: Option<usize>,
    /// Maximum number of entries retained in each list.
    pub limit: Option<usize>,
    /// Number of entries skipped from the start of each list.
    pub offset: usize,
}

/// Valid inspection section names in stable output order.
pub const INSPECTION_SECTIONS: [&str; 5] =
    ["document", "model", "font_metrics", "diagnostics", "losses"];

/// Applies section, depth and list pagination filters to one inspection result.
pub fn filter_inspection(
    inspection: &Inspection,
    filter: &InspectionFilter,
) -> Result<serde_json::Value, String> {
    for section in &filter.sections {
        if !INSPECTION_SECTIONS.contains(&section.as_str()) {
            return Err(format!(
                "unknown inspection section {section:?}, expected one of {}",
                INSPECTION_SECTIONS.join(", ")
            ));
        }
    }
    let mut full = serde_json::to_value(inspection)
        .map_err(|error| format!("inspection serialization failed: {error}"))?;
    let object = full
        .as_object_mut()
        .ok_or_else(|| "inspection serialization is not an object".to_string())?;
    if !filter.sections.is_empty() {
        let mut filtered = serde_json::Map::new();
        for section in INSPECTION_SECTIONS {
            if filter.sections.iter().any(|item| item == section)
                && let Some(value) = object.get(section).cloned()
            {
                filtered.insert(section.to_string(), value);
            }
        }
        full = serde_json::Value::Object(filtered);
    }
    let mut truncated = false;
    if let Some(depth) = filter.depth {
        truncated |= prune_model_depth(&mut full, depth);
    }
    if filter.limit.is_some() || filter.offset > 0 {
        truncated |= paginate_lists(&mut full, filter.offset, filter.limit);
    }
    if let Some(object) = full.as_object_mut()
        && (filter.depth.is_some() || filter.limit.is_some() || filter.offset > 0)
    {
        object.insert(
            "pagination".to_string(),
            serde_json::json!({
                "offset": filter.offset,
                "limit": filter.limit,
                "depth": filter.depth,
                "truncated": truncated,
            }),
        );
    }
    Ok(full)
}

fn prune_model_depth(value: &mut serde_json::Value, max_depth: usize) -> bool {
    let Some(blocks) = value
        .get("model")
        .and_then(|model| model.get("blocks"))
        .and_then(serde_json::Value::as_array)
    else {
        return false;
    };
    let mut children: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    let mut root = None;
    for block in blocks {
        let Some(id) = block.get("id").and_then(serde_json::Value::as_u64) else {
            continue;
        };
        let kids = block
            .get("children")
            .and_then(serde_json::Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(serde_json::Value::as_u64)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        children.insert(id, kids);
    }
    if let Some(id) = value
        .get("model")
        .and_then(|model| model.get("root"))
        .and_then(serde_json::Value::as_u64)
    {
        root = Some(id);
    }
    let Some(root) = root else {
        return false;
    };
    let mut queue = VecDeque::from([(root, 0usize)]);
    let mut kept = BTreeMap::new();
    while let Some((id, depth)) = queue.pop_front() {
        if depth > max_depth || kept.contains_key(&id) {
            continue;
        }
        kept.insert(id, depth);
        if depth < max_depth {
            for child in children.get(&id).into_iter().flatten() {
                queue.push_back((*child, depth + 1));
            }
        }
    }
    let mut truncated = kept.len() < blocks.len();
    if let Some(model) = value
        .get_mut("model")
        .and_then(serde_json::Value::as_object_mut)
    {
        if let Some(array) = model
            .get_mut("blocks")
            .and_then(serde_json::Value::as_array_mut)
        {
            let before = array.len();
            array.retain(|block| {
                block
                    .get("id")
                    .and_then(serde_json::Value::as_u64)
                    .is_some_and(|id| kept.contains_key(&id))
            });
            truncated |= before != array.len();
            for block in array {
                if let Some(kids) = block
                    .get_mut("children")
                    .and_then(serde_json::Value::as_array_mut)
                {
                    kids.retain(|child| child.as_u64().is_some_and(|id| kept.contains_key(&id)));
                }
            }
        }
        if let Some(spans) = model
            .get_mut("source_spans")
            .and_then(serde_json::Value::as_array_mut)
        {
            let before = spans.len();
            spans.retain(|entry| {
                entry
                    .get("block_id")
                    .and_then(serde_json::Value::as_u64)
                    .is_some_and(|id| kept.contains_key(&id))
            });
            truncated |= before != spans.len();
        }
    }
    truncated
}

fn paginate_lists(value: &mut serde_json::Value, offset: usize, limit: Option<usize>) -> bool {
    let mut truncated = false;
    let Some(object) = value.as_object_mut() else {
        return false;
    };
    for key in ["diagnostics", "losses"] {
        if let Some(array) = object
            .get_mut(key)
            .and_then(serde_json::Value::as_array_mut)
        {
            truncated |= slice_array(array, offset, limit);
        }
    }
    if let Some(document) = object
        .get_mut("document")
        .and_then(serde_json::Value::as_object_mut)
    {
        for key in ["source_map", "diagnostics"] {
            if let Some(array) = document
                .get_mut(key)
                .and_then(serde_json::Value::as_array_mut)
            {
                truncated |= slice_array(array, offset, limit);
            }
        }
    }
    if let Some(model) = object
        .get_mut("model")
        .and_then(serde_json::Value::as_object_mut)
    {
        for key in ["blocks", "source_spans", "diagnostics"] {
            if let Some(array) = model.get_mut(key).and_then(serde_json::Value::as_array_mut) {
                truncated |= slice_array(array, offset, limit);
            }
        }
    }
    if let Some(fonts) = object
        .get_mut("font_metrics")
        .and_then(|report| report.get_mut("fonts"))
        .and_then(serde_json::Value::as_array_mut)
    {
        truncated |= slice_array(fonts, offset, limit);
        for font in fonts {
            if let Some(coverage) = font
                .get_mut("coverage")
                .and_then(serde_json::Value::as_array_mut)
            {
                truncated |= slice_array(coverage, offset, limit);
            }
        }
    }
    truncated
}

fn slice_array(array: &mut Vec<serde_json::Value>, offset: usize, limit: Option<usize>) -> bool {
    let total = array.len();
    let start = offset.min(total);
    let end = limit
        .map(|limit| start.saturating_add(limit).min(total))
        .unwrap_or(total);
    if start != 0 || end != total {
        *array = array[start..end].to_vec();
        true
    } else {
        false
    }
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
    /// Input format.
    pub format: InputFormat,
    /// Display style at the root.
    pub display: bool,
    /// Pixels per em.
    pub px_per_em: f64,
    /// Explicit default color; absent lets SVG inherit the host color.
    pub color: Option<Color>,
}

impl Default for AgentRenderOptions {
    fn default() -> Self {
        Self {
            format: InputFormat::Tex,
            display: false,
            px_per_em: 24.0,
            color: None,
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
    /// Combined parse and layout diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Explicit frontend losses.
    pub losses: Vec<Loss>,
    /// Rendered artifacts in requested order.
    pub artifacts: Vec<AgentArtifact>,
}

/// Result of verifying one input for validity, expectation and determinism.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyReport {
    /// Whether the input produced valid Scene output.
    pub valid: bool,
    /// Whether validity matched the caller's expectation.
    pub matched: bool,
    /// Whether repeated layout produced identical postcard bytes.
    pub deterministic: Option<bool>,
    /// Structured diagnostics collected during verification.
    pub diagnostics: Vec<Diagnostic>,
}

impl VerifyReport {
    /// Whether verification met all requested expectations.
    pub fn ok(&self) -> bool {
        self.matched && self.deterministic.unwrap_or(true)
    }
}

/// Verifies one input for validity, expected success or failure and deterministic layout.
pub fn verify_bytes(
    engine: &Engine,
    input: &[u8],
    format: InputFormat,
    display: bool,
    expect_error: bool,
) -> VerifyReport {
    let attempt = engine
        .parse_input(input, format, ParseOptions { display })
        .and_then(|parsed| {
            let first = engine.layout_ir(&parsed.document, LayoutOptions { display })?;
            first.scene.validate().map_err(MathwrightError::from)?;
            let second = engine.parse_input(input, format, ParseOptions { display })?;
            let second_output = engine.layout_ir(&second.document, LayoutOptions { display })?;
            let first_bytes =
                mathwright_scene::serialize(&first.scene, mathwright_scene::SceneFormat::Postcard)
                    .map_err(MathwrightError::from)?;
            let second_bytes = mathwright_scene::serialize(
                &second_output.scene,
                mathwright_scene::SceneFormat::Postcard,
            )
            .map_err(MathwrightError::from)?;
            Ok((parsed, first_bytes == second_bytes))
        });
    match attempt {
        Ok((parsed, deterministic)) => {
            let matched = !expect_error;
            let mut diagnostics = parsed.diagnostics;
            if expect_error {
                diagnostics.push(verify_diagnostic(
                    "verify_unexpected_success",
                    "input was expected to fail but succeeded",
                ));
            }
            if !deterministic {
                diagnostics.push(verify_diagnostic(
                    "verify_non_deterministic",
                    "repeated layout produced different Scene bytes",
                ));
            }
            VerifyReport {
                valid: true,
                matched,
                deterministic: Some(deterministic),
                diagnostics,
            }
        }
        Err(error) => VerifyReport {
            valid: false,
            matched: expect_error,
            deterministic: None,
            diagnostics: error_diagnostics(&error, Some(format.as_str())),
        },
    }
}

fn verify_diagnostic(code: &str, message: &str) -> Diagnostic {
    Diagnostic {
        code: code.to_string(),
        stage: DiagnosticStage::Layout,
        severity: mathwright_core::DiagnosticSeverity::Error,
        message: message.to_string(),
        span: None,
        input_format: None,
        details: None,
    }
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
    if options.px_per_em > engine.limits().max_font_size_px as f64 {
        return Err(MathwrightError::ResourceLimit {
            kind: mathwright_core::LimitKind::FontSize,
            limit: engine.limits().max_font_size_px,
            actual: options.px_per_em.ceil() as u64,
        });
    }
    if engine.fonts().default_math().is_none() {
        return Err(MathwrightError::font("no default math font registered"));
    }
    let parsed = engine.parse_input(
        input,
        options.format,
        ParseOptions {
            display: options.display,
        },
    )?;
    let mut layout_output = engine.layout_ir(
        &parsed.document,
        LayoutOptions {
            display: options.display,
        },
    )?;
    if let Some(group) = layout_output.scene.groups.first_mut()
        && let Ok(text) = std::str::from_utf8(input)
    {
        group.tex = Some(std::sync::Arc::from(text));
    }
    let scene = &layout_output.scene;
    let mut diagnostics = parsed.diagnostics.clone();
    for diagnostic in &layout_output.diagnostics {
        if !diagnostics.contains(diagnostic) {
            diagnostics.push(diagnostic.clone());
        }
    }
    let default_color = options.color.unwrap_or(Color::BLACK);
    let render_options = mathwright_render::RenderOptions {
        px_per_em: options.px_per_em,
        default_color,
        viewport: None,
    };
    let mut artifacts = Vec::with_capacity(requested.len());
    for kind in requested {
        let (bytes, width, height) = match kind {
            ArtifactKind::Svg => {
                #[cfg(feature = "svg")]
                {
                    let svg_options = mathwright_svg::SvgOptions {
                        inherit_color: options.color.is_none(),
                        ..mathwright_svg::SvgOptions::default()
                    };
                    let svg = mathwright_render::render_scene(
                        scene,
                        engine.fonts(),
                        mathwright_svg::SvgBackend::new(svg_options),
                        &render_options,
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
                        default_color,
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
                    let image = mathwright_render::render_scene(
                        scene,
                        engine.fonts(),
                        mathwright_raster::RasterBackend::new(
                            mathwright_raster::RasterOptions::default(),
                        ),
                        &render_options,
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
                let commands =
                    mathwright_render::scene_to_commands(scene, engine.fonts(), &render_options)?;
                let width = Some(commands.width.ceil().max(1.0) as u32);
                let height = Some(commands.height.ceil().max(1.0) as u32);
                let bytes = serde_json::to_vec(&commands)
                    .map_err(|error| MathwrightError::render(format!("commands json: {error}")))?;
                (bytes, width, height)
            }
            ArtifactKind::Mathml => {
                let mathml = mathwright_core::to_math_ml_document_with_display(
                    &parsed.document,
                    options.display,
                );
                (mathml.into_bytes(), None, None)
            }
        };
        if bytes.len() as u64 > engine.limits().max_output_bytes {
            return Err(MathwrightError::ResourceLimit {
                kind: mathwright_core::LimitKind::OutputBytes,
                limit: engine.limits().max_output_bytes,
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
        input_format: parsed.format,
        display: options.display,
        width: scene.width,
        ascent: scene.ascent,
        descent: scene.descent,
        items: scene.items.len(),
        diagnostics,
        losses: parsed.losses,
        artifacts,
    })
}
