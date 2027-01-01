//! Command-line interface for Mathwright: render, golden, verify-font and corpus.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Args, Parser, Subcommand};
use mathwright::{
    Diagnostic, DiagnosticStage, Engine, GlyphChoice, InputFormat, InspectionFilter, Limits,
    MathConstant, MathFontProvider, MathStyle, MathwrightError, RenderOptions, SvgBackend,
    SvgOptions, TextExportFormat, TextExportOptions, VerifyReport, filter_inspection, render_scene,
    scale_measurements, to_english_text, to_omml_document, to_speech_document, to_tex_document,
    to_unicode_math_document,
};
use mathwright_agent::{
    AGENT_RESPONSE_SCHEMA_VERSION, AgentRenderOptions, Artifact, ArtifactKind, EngineInfo,
    ResponseEnvelope, capabilities_for_host, error_diagnostics, render_artifacts,
};
use mathwright_core::{
    LayoutRequestOptions, LimitsProfile, RequestOptions, WrapAlign, WrapOptions,
};
use mathwright_render::ColorMode;
use mathwright_scene::{Color, Scene, SceneFormat, serialize, serialize_json_pretty};
use rayon::prelude::*;
use serde::Serialize;

#[cfg(feature = "bundled-lm-math")]
const BUNDLED_LM_MATH: &[u8] = include_bytes!("../fonts/latinmodern-math.otf");

#[derive(Parser, Debug)]
#[command(
    name = "mathwright",
    version,
    about = "Mathwright math rendering CLI",
    after_help = "Machine-readable JSON mode uses --json with the agent-response/1 envelope.\nExit codes: 0 success, 1 input or operation failure, 2 usage, I/O or environment failure.\nResource limits apply --profile first (default or untrusted), then tighten individual fields; explicit limits cannot exceed the selected profile."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Print engine version, build hash and schema versions.
    Version(VersionArgs),
    /// Print machine-readable host capabilities as JSON.
    Capabilities(CapabilitiesArgs),
    /// Parse input into canonical Math IR with diagnostics and source map.
    Parse(ParseArgs),
    /// Validate an input document without layout.
    Validate(ValidateArgs),
    /// Inspect Math IR, virtual model, metrics, coverage and diagnostics.
    Inspect(InspectArgs),
    /// Measure an expression without rendering it.
    Measure(MeasureArgs),
    /// Split an inline formula into self-contained breakable fragments.
    Fragments(FragmentsArgs),
    /// Render an expression to SVG, PNG, PDF, RGBA, Canvas commands or MathML.
    Render(RenderArgs),
    /// Export an input expression to TeX, UnicodeMath or OMML text.
    Export(ExportArgs),
    /// Produce a neutral `speech/1` plan and basic English speech text.
    Speech(SpeechArgs),
    /// Verify a corpus or a single input file.
    Verify(VerifyArgs),
    /// Compute the deterministic SHA-256 of a standard rendered artifact.
    Hash(HashArgs),
    /// Run the golden corpus through insta snapshots.
    Golden(GoldenArgs),
    /// Report MATH table coverage and stretchy constructions of a font.
    VerifyFont(VerifyFontArgs),
    /// Lay out the golden corpus and print statistics.
    Corpus(CorpusArgs),
    /// Generate a self-contained HTML contact sheet of the corpus.
    Report(ReportArgs),
}

/// Resource limit profile and overrides that may only tighten the selected profile.
#[derive(Args, Debug, Clone, Default)]
struct LimitArgs {
    /// Limits profile: default or untrusted (applied before individual flags).
    #[arg(long, value_name = "PROFILE")]
    profile: Option<String>,
    /// Maximum input bytes.
    #[arg(long)]
    max_input_bytes: Option<u64>,
    /// Maximum Scene items.
    #[arg(long)]
    max_scene_items: Option<u64>,
    /// Maximum parser recursion depth.
    #[arg(long)]
    max_recursion_depth: Option<u64>,
    /// Maximum Math IR depth.
    #[arg(long)]
    max_depth: Option<u64>,
    /// Maximum Math IR nodes.
    #[arg(long)]
    max_nodes: Option<u64>,
    /// Maximum source map entries.
    #[arg(long)]
    max_source_map_entries: Option<u64>,
    /// Maximum registered fonts.
    #[arg(long)]
    max_fonts: Option<u64>,
    /// Maximum registered font bytes.
    #[arg(long)]
    max_font_bytes: Option<u64>,
    /// Maximum grid rows.
    #[arg(long)]
    max_grid_rows: Option<u64>,
    /// Maximum grid columns.
    #[arg(long)]
    max_grid_columns: Option<u64>,
    /// Maximum output artifact bytes.
    #[arg(long)]
    max_output_bytes: Option<u64>,
    /// Maximum assembly extenders.
    #[arg(long)]
    max_assembly_extenders: Option<u64>,
    /// Maximum raster dimension in pixels.
    #[arg(long)]
    max_dimension_px: Option<u64>,
    /// Maximum raster pixels.
    #[arg(long)]
    max_pixels: Option<u64>,
    /// Maximum raster font size in pixels per em.
    #[arg(long)]
    max_font_size_px: Option<u64>,
    /// Maximum layout cache entries.
    #[arg(long)]
    max_cache_entries: Option<u64>,
}

impl LimitArgs {
    fn resolve(&self) -> Result<Limits, String> {
        let mut limits = match &self.profile {
            Some(name) => parse_profile_arg(name).map(Limits::for_profile)?,
            None => Limits::default(),
        };
        self.apply(&mut limits)?;
        Ok(limits)
    }

    fn apply(&self, limits: &mut Limits) -> Result<(), String> {
        let base = limits.clone();
        let at_most =
            |name: &str, value: Option<u64>, limit: u64, target: &mut u64| -> Result<(), String> {
                if let Some(value) = value {
                    if value == 0 {
                        return Err(format!("{name} must be positive"));
                    }
                    if value > limit {
                        return Err(format!(
                            "{name} cannot exceed the selected profile limit {limit}, got {value}"
                        ));
                    }
                    *target = value;
                }
                Ok(())
            };
        at_most(
            "--max-input-bytes",
            self.max_input_bytes,
            base.max_input_bytes,
            &mut limits.max_input_bytes,
        )?;
        at_most(
            "--max-scene-items",
            self.max_scene_items,
            base.max_scene_items,
            &mut limits.max_scene_items,
        )?;
        at_most(
            "--max-recursion-depth",
            self.max_recursion_depth,
            base.max_recursion_depth,
            &mut limits.max_recursion_depth,
        )?;
        at_most(
            "--max-depth",
            self.max_depth,
            base.max_depth,
            &mut limits.max_depth,
        )?;
        at_most(
            "--max-nodes",
            self.max_nodes,
            base.max_nodes,
            &mut limits.max_nodes,
        )?;
        at_most(
            "--max-source-map-entries",
            self.max_source_map_entries,
            base.max_source_map_entries,
            &mut limits.max_source_map_entries,
        )?;
        at_most(
            "--max-fonts",
            self.max_fonts,
            base.max_fonts,
            &mut limits.max_fonts,
        )?;
        at_most(
            "--max-font-bytes",
            self.max_font_bytes,
            base.max_font_bytes,
            &mut limits.max_font_bytes,
        )?;
        at_most(
            "--max-grid-rows",
            self.max_grid_rows,
            base.max_grid_rows,
            &mut limits.max_grid_rows,
        )?;
        at_most(
            "--max-grid-columns",
            self.max_grid_columns,
            base.max_grid_columns,
            &mut limits.max_grid_columns,
        )?;
        at_most(
            "--max-output-bytes",
            self.max_output_bytes,
            base.max_output_bytes,
            &mut limits.max_output_bytes,
        )?;
        at_most(
            "--max-assembly-extenders",
            self.max_assembly_extenders,
            base.max_assembly_extenders,
            &mut limits.max_assembly_extenders,
        )?;
        at_most(
            "--max-dimension-px",
            self.max_dimension_px,
            base.max_dimension_px,
            &mut limits.max_dimension_px,
        )?;
        at_most(
            "--max-pixels",
            self.max_pixels,
            base.max_pixels,
            &mut limits.max_pixels,
        )?;
        at_most(
            "--max-font-size-px",
            self.max_font_size_px,
            base.max_font_size_px,
            &mut limits.max_font_size_px,
        )?;
        at_most(
            "--max-cache-entries",
            self.max_cache_entries,
            base.max_cache_entries,
            &mut limits.max_cache_entries,
        )?;
        Ok(())
    }
}

#[derive(Parser, Debug)]
struct VersionArgs {
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
}

#[derive(Parser, Debug)]
struct CapabilitiesArgs {
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
}

#[derive(Args, Debug, Clone, Default)]
struct PreambleArgs {
    /// Request-scoped TeX preamble file with macro definitions and operators.
    #[arg(long = "preamble", value_name = "FILE")]
    preamble: Option<PathBuf>,
}

#[derive(Parser, Debug)]
struct ParseArgs {
    /// Input source in the selected format.
    input: Option<String>,
    /// Read input bytes from this file instead of the positional argument.
    #[arg(long, conflicts_with = "input")]
    input_file: Option<PathBuf>,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Use display style at the root.
    #[arg(long)]
    display: bool,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct ValidateArgs {
    /// Input source in the selected format.
    input: Option<String>,
    /// Read input bytes from this file instead of the positional argument.
    #[arg(long, conflicts_with = "input")]
    input_file: Option<PathBuf>,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct InspectArgs {
    /// Input source in the selected format.
    input: Option<String>,
    /// Read input bytes from this file instead of the positional argument.
    #[arg(long, conflicts_with = "input")]
    input_file: Option<PathBuf>,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Use display style at the root.
    #[arg(long)]
    display: bool,
    /// Maximum width in em for opt-in root display row wrapping.
    #[arg(long)]
    wrap_width: Option<f64>,
    /// Alignment of wrapped display lines: left or center.
    #[arg(long)]
    wrap_align: Option<String>,
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Sections to retain: document, model, fonts or diagnostics.
    #[arg(long = "section", value_delimiter = ',')]
    sections: Vec<String>,
    /// Maximum virtual-model tree depth.
    #[arg(long)]
    depth: Option<usize>,
    /// Maximum number of entries retained in each list.
    #[arg(long)]
    limit: Option<usize>,
    /// Number of entries skipped in each list.
    #[arg(long, default_value_t = 0)]
    offset: usize,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct MeasureArgs {
    /// Input source in the selected format.
    input: Option<String>,
    /// Read input bytes from this file instead of the positional argument.
    #[arg(long, conflicts_with = "input")]
    input_file: Option<PathBuf>,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Use display style at the root.
    #[arg(long)]
    display: bool,
    /// Maximum width in em for opt-in root display row wrapping.
    #[arg(long)]
    wrap_width: Option<f64>,
    /// Alignment of wrapped display lines: left or center.
    #[arg(long)]
    wrap_align: Option<String>,
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Optional pixel scale for an additional pixel-space measurement payload.
    #[arg(long)]
    size: Option<f64>,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct FragmentsArgs {
    /// Input source in the selected format.
    input: Option<String>,
    /// Read input bytes from this file instead of the positional argument.
    #[arg(long, conflicts_with = "input")]
    input_file: Option<PathBuf>,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Use display style at the root.
    #[arg(long)]
    display: bool,
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct ExportArgs {
    /// Input source in the selected format.
    input: Option<String>,
    /// Read input bytes from this file instead of the positional argument.
    #[arg(long, conflicts_with = "input")]
    input_file: Option<PathBuf>,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, visible_alias = "from", default_value = "tex")]
    format: String,
    /// Target text format: tex, unicodemath or omml.
    #[arg(long = "to", default_value = "tex")]
    target: String,
    /// Use display style for input parsing.
    #[arg(long)]
    display: bool,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct SpeechArgs {
    /// Input source in the selected format.
    input: Option<String>,
    /// Read input bytes from this file instead of the positional argument.
    #[arg(long, conflicts_with = "input")]
    input_file: Option<PathBuf>,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, visible_alias = "from", default_value = "tex")]
    format: String,
    /// Use display style for input parsing.
    #[arg(long)]
    display: bool,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct HashArgs {
    /// Input source in the selected format.
    input: Option<String>,
    /// Read input bytes from this file instead of the positional argument.
    #[arg(long, conflicts_with = "input")]
    input_file: Option<PathBuf>,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Artifact to hash: svg, pdf, png, rgba, canvas-commands or mathml.
    #[arg(long, default_value = "svg")]
    artifact: String,
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Use display style at the root.
    #[arg(long)]
    display: bool,
    /// Maximum width in em for opt-in root display row wrapping.
    #[arg(long)]
    wrap_width: Option<f64>,
    /// Alignment of wrapped display lines: left or center.
    #[arg(long)]
    wrap_align: Option<String>,
    /// Font size in pixels per em.
    #[arg(long, default_value_t = 24.0)]
    size: f64,
    /// Default color as #RGB, #RRGGBB or #RRGGBBAA.
    #[arg(long)]
    color: Option<String>,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct VerifyArgs {
    /// Single input file to verify instead of the corpus.
    #[arg(long)]
    file: Option<PathBuf>,
    /// Corpus directory (defaults to tests/corpus when --corpus is passed without a path).
    #[arg(
        long = "corpus",
        visible_alias = "dir",
        num_args = 0..=1,
        default_missing_value = "tests/corpus"
    )]
    dir: Option<PathBuf>,
    /// Input format for --file.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Use display style for --file.
    #[arg(long)]
    display: bool,
    /// Maximum width in em for opt-in root display row wrapping.
    #[arg(long)]
    wrap_width: Option<f64>,
    /// Alignment of wrapped display lines: left or center.
    #[arg(long)]
    wrap_align: Option<String>,
    /// Require --file to fail parsing or layout.
    #[arg(long)]
    expect_error: bool,
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Emit the agent response envelope.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct RenderArgs {
    /// Formula source in the selected input format.
    input: String,
    /// Input format: tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Print IR, diagnostics and metrics as JSON without rendering.
    #[arg(long)]
    inspect: bool,
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Use display style at the root.
    #[arg(long)]
    display: bool,
    /// Maximum width in em for opt-in root display row wrapping.
    #[arg(long)]
    wrap_width: Option<f64>,
    /// Alignment of wrapped display lines: left or center.
    #[arg(long)]
    wrap_align: Option<String>,
    /// Font size in pixels (px per em).
    #[arg(long, default_value_t = 24.0)]
    size: f64,
    /// Default color as #RGB, #RRGGBB or #RRGGBBAA.
    #[arg(long)]
    color: Option<String>,
    /// Write SVG to this path.
    #[arg(long)]
    svg: Option<PathBuf>,
    /// Write a PNG raster to this path.
    #[arg(long)]
    png: Option<PathBuf>,
    /// Write a vector PDF document to this path.
    #[arg(long)]
    pdf: Option<PathBuf>,
    /// Include Type3 text layer with ToUnicode in PDF output.
    #[arg(long)]
    pdf_text: bool,
    /// Write accessibility MathML to this path.
    #[arg(long)]
    mathml: Option<PathBuf>,
    /// Write raw straight RGBA bytes to this path.
    #[arg(long)]
    rgba: Option<PathBuf>,
    /// Write Canvas draw commands as JSON to this path.
    #[arg(long, visible_alias = "canvas")]
    commands: Option<PathBuf>,
    /// Write the Scene to this path (postcard, or JSON when the extension is .json).
    #[arg(long)]
    scene: Option<PathBuf>,
    /// Emit the agent response envelope as JSON instead of SVG.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    limits: LimitArgs,
    #[command(flatten)]
    preamble: PreambleArgs,
}

#[derive(Parser, Debug)]
struct GoldenArgs {
    /// Update insta snapshots in place.
    #[arg(long)]
    update: bool,
    /// Print an aggregate SHA-256 of postcard scene serializations.
    #[arg(long)]
    hash: bool,
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Corpus directory (defaults to tests/corpus).
    #[arg(long)]
    dir: Option<PathBuf>,
}

#[derive(Parser, Debug)]
struct VerifyFontArgs {
    /// Path to an OpenType math font.
    font: PathBuf,
    /// Emit the report as JSON.
    #[arg(long)]
    json: bool,
    /// Compare Scene output against a reference font over this corpus directory.
    #[arg(long)]
    corpus: Option<PathBuf>,
    /// Reference font for corpus comparison (defaults to the bundled font).
    #[arg(long)]
    reference: Option<PathBuf>,
}

#[derive(Parser, Debug)]
struct CorpusArgs {
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Corpus directory (defaults to tests/corpus).
    #[arg(long)]
    dir: Option<PathBuf>,
    /// Lay out formulas in parallel with rayon.
    #[arg(long)]
    parallel: bool,
}

#[derive(Parser, Debug)]
struct ReportArgs {
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Corpus directory (defaults to tests/corpus).
    #[arg(long)]
    dir: Option<PathBuf>,
    /// Output HTML report path.
    #[arg(long, default_value = "mathwright-report.html")]
    out: PathBuf,
    /// Raster scale in pixels per em used for the inline SVG previews.
    #[arg(long, default_value_t = 28.0)]
    size: f64,
    /// Limit the number of formulas included.
    #[arg(long)]
    limit: Option<usize>,
}

enum SetupError {
    Host {
        code: &'static str,
        message: String,
    },
    Engine {
        error: Box<MathwrightError>,
        format: Option<&'static str>,
    },
}

impl SetupError {
    fn host(code: &'static str, message: impl Into<String>) -> Self {
        Self::Host {
            code,
            message: message.into(),
        }
    }

    fn engine(error: MathwrightError, format: Option<&'static str>) -> Self {
        Self::Engine {
            error: Box::new(error),
            format,
        }
    }

    fn message(&self) -> String {
        match self {
            SetupError::Host { message, .. } => message.clone(),
            SetupError::Engine { error, .. } => error.to_string(),
        }
    }
}

struct LoadedPreamble {
    text: String,
    path: PathBuf,
}

fn load_preamble(args: &PreambleArgs) -> Result<Option<LoadedPreamble>, SetupError> {
    let Some(path) = &args.preamble else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(path).map_err(|error| {
        SetupError::host(
            "io",
            format!("cannot read preamble {}: {error}", path.display()),
        )
    })?;
    Ok(Some(LoadedPreamble {
        text,
        path: path.clone(),
    }))
}

fn request_options(
    format: InputFormat,
    display: bool,
    preamble: Option<&LoadedPreamble>,
    inspect: Option<InspectionFilter>,
) -> RequestOptions {
    RequestOptions {
        format,
        display,
        preamble: preamble.map(|preamble| preamble.text.clone()),
        limits: None,
        inspect,
    }
}

fn wrap_options(value: Option<f64>, align: Option<&str>) -> Result<Option<WrapOptions>, String> {
    let align = match align {
        Some(text) => Some(
            WrapAlign::parse(text)
                .ok_or_else(|| "wrap alignment must be left or center".to_string())?,
        ),
        None => None,
    };
    match (value, align) {
        (Some(width), align) => WrapOptions::from_em_with_align(width, align.unwrap_or_default())
            .map(Some)
            .ok_or_else(|| {
                "wrap width must be finite, positive and representable in em hundredths".to_string()
            }),
        (None, Some(_)) => Err("wrap alignment requires wrap width".to_string()),
        (None, None) => Ok(None),
    }
}

fn with_wrap(request: RequestOptions, wrap: Option<WrapOptions>) -> LayoutRequestOptions {
    LayoutRequestOptions { request, wrap }
}

fn mark_preamble_path(diagnostics: &mut [Diagnostic], preamble: Option<&LoadedPreamble>) {
    let Some(preamble) = preamble else {
        return;
    };
    for diagnostic in diagnostics {
        let is_preamble = diagnostic
            .details
            .as_ref()
            .and_then(|details| details.get("source"))
            .and_then(serde_json::Value::as_str)
            == Some("preamble");
        if !is_preamble {
            continue;
        }
        diagnostic.path = Some(preamble.path.display().to_string());
    }
}

fn verify_request(
    engine: &Engine,
    input: &[u8],
    request: &LayoutRequestOptions,
    expect_error: bool,
    format_label: &str,
) -> VerifyReport {
    let attempt = engine.layout_request(input, request).and_then(|first| {
        first.scene.validate().map_err(MathwrightError::from)?;
        let second = engine.layout_request(input, request)?;
        let first_bytes =
            serialize(&first.scene, SceneFormat::Postcard).map_err(MathwrightError::from)?;
        let second_bytes =
            serialize(&second.scene, SceneFormat::Postcard).map_err(MathwrightError::from)?;
        Ok((first, first_bytes == second_bytes))
    });
    match attempt {
        Ok((first, deterministic)) => {
            let matched = !expect_error;
            let mut diagnostics = first.diagnostics;
            if expect_error {
                diagnostics.push(diagnostic_error(
                    "verify_unexpected_success",
                    DiagnosticStage::Layout,
                    "input was expected to fail but succeeded",
                ));
            }
            if !deterministic {
                diagnostics.push(diagnostic_error(
                    "verify_non_deterministic",
                    DiagnosticStage::Layout,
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
            diagnostics: vec![error.to_diagnostic(Some(format_label))],
        },
    }
}

fn parse_profile_arg(value: &str) -> Result<LimitsProfile, String> {
    LimitsProfile::parse(value)
        .ok_or_else(|| format!("unknown limits profile {value:?}, expected default or untrusted"))
}

fn load_font(font: &Option<PathBuf>) -> Result<Arc<[u8]>, SetupError> {
    match font {
        Some(path) => std::fs::read(path).map(Arc::from).map_err(|error| {
            SetupError::host(
                "io",
                format!("cannot read font {}: {error}", path.display()),
            )
        }),
        None => bundled_font(),
    }
}

#[cfg(feature = "bundled-lm-math")]
fn bundled_font() -> Result<Arc<[u8]>, SetupError> {
    Ok(Arc::from(BUNDLED_LM_MATH))
}

#[cfg(not(feature = "bundled-lm-math"))]
fn bundled_font() -> Result<Arc<[u8]>, SetupError> {
    Err(SetupError::host(
        "invalid_argument",
        "no --font given and the bundled-lm-math feature is disabled",
    ))
}

fn build_engine(font: &Option<PathBuf>) -> Result<Engine, SetupError> {
    let data = load_font(font)?;
    let mut engine = Engine::new();
    let id = engine
        .register_math_font("primary-math", data)
        .map_err(|error| SetupError::engine(error, None))?;
    engine
        .set_default_math_font(id)
        .map_err(|error| SetupError::engine(error, None))?;
    Ok(engine)
}

fn build_engine_with_limits(
    font: &Option<PathBuf>,
    limits: &LimitArgs,
) -> Result<Engine, SetupError> {
    let active = limits
        .resolve()
        .map_err(|message| SetupError::host("invalid_argument", message))?;
    let mut engine = build_engine(font)?;
    engine.set_limits(active);
    Ok(engine)
}

fn empty_engine_with_limits(limits: &LimitArgs) -> Result<Engine, SetupError> {
    let active = limits
        .resolve()
        .map_err(|message| SetupError::host("invalid_argument", message))?;
    let mut engine = Engine::new();
    engine.set_limits(active);
    Ok(engine)
}

fn read_input_bytes(
    input: &Option<String>,
    input_file: &Option<PathBuf>,
) -> Result<Vec<u8>, SetupError> {
    match (input, input_file) {
        (Some(text), None) => Ok(text.as_bytes().to_vec()),
        (None, Some(path)) => std::fs::read(path).map_err(|error| {
            SetupError::host(
                "io",
                format!("cannot read input file {}: {error}", path.display()),
            )
        }),
        (Some(_), Some(_)) => Err(SetupError::host(
            "invalid_argument",
            "provide either INPUT or --input-file, not both",
        )),
        (None, None) => Err(SetupError::host(
            "invalid_argument",
            "missing input; pass INPUT or --input-file PATH",
        )),
    }
}

fn parse_format_arg(value: &str) -> Result<InputFormat, SetupError> {
    InputFormat::parse(value).ok_or_else(|| {
        SetupError::host(
            "invalid_argument",
            format!("unsupported input format {value:?}, expected tex, ast-json, mathml, unicodemath, typst-math, omml, asciimath or auto"),
        )
    })
}

fn to_json_value<T: Serialize>(value: &T) -> Result<serde_json::Value, String> {
    serde_json::to_value(value).map_err(|error| format!("JSON serialization failed: {error}"))
}

fn print_json_stdout<T: Serialize>(value: &T) -> ExitCode {
    match serde_json::to_string_pretty(value) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mathwright: JSON serialization failed: {error}");
            ExitCode::from(2)
        }
    }
}

fn emit_failure_diagnostics(diagnostics: Vec<Diagnostic>, json: bool, exit_code: u8) -> ExitCode {
    if json {
        let envelope = ResponseEnvelope::<serde_json::Value>::failure(diagnostics, Vec::new());
        match envelope.to_json_pretty() {
            Ok(text) => println!("{text}"),
            Err(serialization) => {
                eprintln!("mathwright: JSON serialization failed: {serialization}");
                return ExitCode::from(2);
            }
        }
    } else {
        for diagnostic in &diagnostics {
            match serde_json::to_string(diagnostic) {
                Ok(text) => eprintln!("{text}"),
                Err(serialization) => {
                    eprintln!("mathwright: JSON serialization failed: {serialization}");
                    return ExitCode::from(2);
                }
            }
        }
    }
    ExitCode::from(exit_code)
}

fn host_failure(json: bool, code: &'static str, message: impl Into<String>) -> ExitCode {
    let message = message.into();
    if json {
        return emit_failure_diagnostics(
            vec![diagnostic_error(code, DiagnosticStage::Host, message)],
            true,
            2,
        );
    }
    eprintln!("mathwright: {message}");
    ExitCode::from(2)
}

fn fail_agent(error: &MathwrightError, format: Option<&str>, json: bool) -> ExitCode {
    emit_failure_diagnostics(error_diagnostics(error, format), json, 1)
}

fn fail_agent_with_preamble(
    error: &MathwrightError,
    format: Option<&str>,
    json: bool,
    preamble: Option<&LoadedPreamble>,
) -> ExitCode {
    let mut diagnostics = error_diagnostics(error, format);
    mark_preamble_path(&mut diagnostics, preamble);
    emit_failure_diagnostics(diagnostics, json, 1)
}

fn setup_failure(error: SetupError, json: bool) -> ExitCode {
    match error {
        SetupError::Host { code, message } => host_failure(json, code, message),
        SetupError::Engine { error, format } => fail_agent(&error, format, json),
    }
}

fn emit_success<T: Serialize>(
    result: T,
    diagnostics: Vec<Diagnostic>,
    artifacts: Vec<Artifact>,
    json: bool,
) -> ExitCode {
    if json {
        let envelope = ResponseEnvelope::success(result, diagnostics, artifacts);
        return print_json_stdout(&envelope);
    }
    print_json_stdout(&result)
}

fn diagnostic_error(code: &str, stage: DiagnosticStage, message: impl Into<String>) -> Diagnostic {
    Diagnostic::error(code, stage, message)
}

fn print_error_diagnostic(error: &MathwrightError, format: Option<&str>) {
    let diagnostic = error.to_diagnostic(format);
    match serde_json::to_string(&diagnostic) {
        Ok(text) => eprintln!("{text}"),
        Err(_) => eprintln!("mathwright: {error}"),
    }
}

fn parse_color_arg(color: &Option<String>) -> Result<Option<Color>, String> {
    match color {
        Some(spec) => Color::parse_hex(spec)
            .or_else(|| {
                // Accept the same named colors as \textcolor.
                let lowered = spec.to_ascii_lowercase();
                match lowered.as_str() {
                    "black" => Some(Color::BLACK),
                    "white" => Some(Color::rgb(255, 255, 255)),
                    "red" => Some(Color::rgb(255, 0, 0)),
                    "green" => Some(Color::rgb(0, 128, 0)),
                    "blue" => Some(Color::rgb(0, 0, 255)),
                    _ => None,
                }
            })
            .map(Some)
            .ok_or_else(|| format!("invalid color {spec:?}")),
        None => Ok(None),
    }
}

fn render_options(color: Option<Color>, size: f64) -> Result<RenderOptions, String> {
    if !(size.is_finite() && size > 0.0 && size <= 512.0) {
        return Err(format!("font size must be in (0, 512], got {size}"));
    }
    Ok(RenderOptions {
        px_per_em: size,
        default_color: color.unwrap_or(Color::BLACK),
        viewport: None,
        color_mode: ColorMode::Resolved,
    })
}

fn render_svg(
    scene: &Scene,
    engine: &Engine,
    opts: &RenderOptions,
) -> Result<String, MathwrightError> {
    let options = SvgOptions {
        color_mode: ColorMode::CurrentColor,
        ..SvgOptions::default()
    };
    mathwright::render_scene(scene, engine.fonts(), SvgBackend::new(options), opts)
}

fn run_version(args: VersionArgs) -> ExitCode {
    let info = EngineInfo::current();
    if args.json {
        let result = match to_json_value(&info) {
            Ok(value) => value,
            Err(message) => return host_failure(true, "internal", message),
        };
        let envelope = ResponseEnvelope::success(result, Vec::new(), Vec::new());
        return print_json_stdout(&envelope);
    }
    println!("mathwright {}", info.version);
    println!("build_hash: {}", info.build_hash);
    println!("schema.math_ir: {}", info.schemas.math_ir);
    println!("schema.model: {}", info.schemas.model);
    println!("schema.fonts: {}", info.schemas.fonts);
    println!("schema.tex: {}", info.schemas.tex);
    println!("schema.ast_json: {}", info.schemas.ast_json);
    println!("schema.mathml: {}", info.schemas.mathml);
    println!("schema.unicode_math: {}", info.schemas.unicode_math);
    println!("schema.typst_math: {}", info.schemas.typst_math);
    println!("schema.omml: {}", info.schemas.omml);
    println!("schema.ascii_math: {}", info.schemas.ascii_math);
    println!("schema.diagnostic: {}", info.schemas.diagnostic);
    println!("schema.measurements: {}", info.schemas.measurements);
    println!("schema.draw_commands: {}", info.schemas.draw_commands);
    println!("schema.parsed_input: {}", info.schemas.parsed_input);
    println!("schema.inspection: {}", info.schemas.inspection);
    println!("schema.validation: {}", info.schemas.validation);
    println!("schema.response: {AGENT_RESPONSE_SCHEMA_VERSION}");
    ExitCode::SUCCESS
}

fn run_capabilities(args: CapabilitiesArgs) -> ExitCode {
    let engine = match empty_engine_with_limits(&args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let capabilities = capabilities_for_host(&engine, "cli")
        .with_output("tex")
        .with_output("unicodemath")
        .with_output("omml")
        .with_output("speech")
        .with_output("inline-fragments");
    if args.json {
        let result = match to_json_value(&capabilities) {
            Ok(value) => value,
            Err(message) => return host_failure(true, "internal", message),
        };
        let envelope = ResponseEnvelope::success(result, Vec::new(), Vec::new());
        return print_json_stdout(&envelope);
    }
    print_json_stdout(&capabilities)
}

fn run_parse(args: ParseArgs) -> ExitCode {
    let engine = match empty_engine_with_limits(&args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let bytes = match read_input_bytes(&args.input, &args.input_file) {
        Ok(bytes) => bytes,
        Err(error) => return setup_failure(error, args.json),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let request = request_options(format, args.display, preamble.as_ref(), None);
    match engine.parse_request(&bytes, &request) {
        Ok(parsed) => {
            let diagnostics = parsed.diagnostics.clone();
            let result = match to_json_value(&parsed) {
                Ok(value) => value,
                Err(message) => return host_failure(args.json, "internal", message),
            };
            emit_success(result, diagnostics, Vec::new(), args.json)
        }
        Err(error) => {
            fail_agent_with_preamble(&error, Some(format.as_str()), args.json, preamble.as_ref())
        }
    }
}

fn run_validate(args: ValidateArgs) -> ExitCode {
    let engine = match empty_engine_with_limits(&args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let bytes = match read_input_bytes(&args.input, &args.input_file) {
        Ok(bytes) => bytes,
        Err(error) => return setup_failure(error, args.json),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let request = request_options(format, false, preamble.as_ref(), None);
    let mut report = engine.validate_request(&bytes, &request);
    mark_preamble_path(&mut report.diagnostics, preamble.as_ref());
    let diagnostics = report.diagnostics.clone();
    let result = match to_json_value(&report) {
        Ok(value) => value,
        Err(message) => return host_failure(args.json, "internal", message),
    };
    if args.json {
        let envelope = if report.valid {
            ResponseEnvelope::success(result, diagnostics, Vec::new())
        } else {
            ResponseEnvelope::failure_with_result(result, diagnostics, Vec::new())
        };
        let code = print_json_stdout(&envelope);
        if report.valid {
            code
        } else {
            ExitCode::from(1)
        }
    } else {
        let code = print_json_stdout(&result);
        if report.valid {
            code
        } else {
            ExitCode::from(1)
        }
    }
}

fn run_inspect(args: InspectArgs) -> ExitCode {
    let engine = match build_engine_with_limits(&args.font, &args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let bytes = match read_input_bytes(&args.input, &args.input_file) {
        Ok(bytes) => bytes,
        Err(error) => return setup_failure(error, args.json),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let filter = InspectionFilter {
        sections: args.sections.clone(),
        depth: args.depth,
        limit: args.limit,
        offset: args.offset,
    };
    let wrap = match wrap_options(args.wrap_width, args.wrap_align.as_deref()) {
        Ok(wrap) => wrap,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let request = with_wrap(
        request_options(
            format,
            args.display,
            preamble.as_ref(),
            Some(filter.clone()),
        ),
        wrap,
    );
    let inspection = match engine.inspect_request(&bytes, &request) {
        Ok(inspection) => inspection,
        Err(error) => {
            return fail_agent_with_preamble(
                &error,
                Some(format.as_str()),
                args.json,
                preamble.as_ref(),
            );
        }
    };
    let result = match filter_inspection(&inspection, &filter) {
        Ok(value) => value,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let diagnostics = inspection.diagnostics.clone();
    emit_success(result, diagnostics, Vec::new(), args.json)
}

fn run_measure(args: MeasureArgs) -> ExitCode {
    let engine = match build_engine_with_limits(&args.font, &args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let bytes = match read_input_bytes(&args.input, &args.input_file) {
        Ok(bytes) => bytes,
        Err(error) => return setup_failure(error, args.json),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let wrap = match wrap_options(args.wrap_width, args.wrap_align.as_deref()) {
        Ok(wrap) => wrap,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let request = with_wrap(
        request_options(format, args.display, preamble.as_ref(), None),
        wrap,
    );
    let measurements = match engine.measure_request(&bytes, &request) {
        Ok(measurements) => measurements,
        Err(error) => {
            return fail_agent_with_preamble(
                &error,
                Some(format.as_str()),
                args.json,
                preamble.as_ref(),
            );
        }
    };
    let mut result = match to_json_value(&measurements) {
        Ok(value) => value,
        Err(message) => return host_failure(args.json, "internal", message),
    };
    if let Some(size) = args.size {
        let pixels = match scale_measurements(&measurements, size) {
            Ok(pixels) => pixels,
            Err(error) => return fail_agent(&error, Some(format.as_str()), args.json),
        };
        let pixels = match to_json_value(&pixels) {
            Ok(value) => value,
            Err(message) => return host_failure(args.json, "internal", message),
        };
        if let Some(object) = result.as_object_mut() {
            object.insert("pixels".to_string(), pixels);
        }
    }
    emit_success(result, Vec::new(), Vec::new(), args.json)
}

fn run_fragments(args: FragmentsArgs) -> ExitCode {
    let engine = match build_engine_with_limits(&args.font, &args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let bytes = match read_input_bytes(&args.input, &args.input_file) {
        Ok(bytes) => bytes,
        Err(error) => return setup_failure(error, args.json),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let request = with_wrap(
        request_options(format, args.display, preamble.as_ref(), None),
        None,
    );
    let fragments = match engine.layout_inline_fragments_request(&bytes, &request) {
        Ok(fragments) => fragments,
        Err(error) => {
            return fail_agent_with_preamble(
                &error,
                Some(format.as_str()),
                args.json,
                preamble.as_ref(),
            );
        }
    };
    let diagnostics = fragments.warnings.clone();
    emit_success(fragments, diagnostics, Vec::new(), args.json)
}

fn parse_export_format_arg(value: &str) -> Result<TextExportFormat, SetupError> {
    TextExportFormat::parse(value).ok_or_else(|| {
        SetupError::host(
            "invalid_argument",
            format!("unsupported export format {value:?}, expected tex, unicodemath or omml"),
        )
    })
}

fn run_export(args: ExportArgs) -> ExitCode {
    let engine = match empty_engine_with_limits(&args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let bytes = match read_input_bytes(&args.input, &args.input_file) {
        Ok(bytes) => bytes,
        Err(error) => return setup_failure(error, args.json),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let target = match parse_export_format_arg(&args.target) {
        Ok(target) => target,
        Err(error) => return setup_failure(error, args.json),
    };
    let request = request_options(format, args.display, preamble.as_ref(), None);
    let parsed = match engine.parse_request(&bytes, &request) {
        Ok(parsed) => parsed,
        Err(error) => {
            return fail_agent_with_preamble(
                &error,
                Some(format.as_str()),
                args.json,
                preamble.as_ref(),
            );
        }
    };
    let options = TextExportOptions {
        display: args.display,
    };
    let export = match target {
        TextExportFormat::Tex => to_tex_document(&parsed.document, &options),
        TextExportFormat::UnicodeMath => to_unicode_math_document(&parsed.document, &options),
        TextExportFormat::Omml => to_omml_document(&parsed.document, &options),
    };
    if args.json {
        let result = serde_json::json!({
            "text": export.text,
            "format": export.format.as_str(),
            "losses": export.losses,
        });
        let envelope = ResponseEnvelope::success(result, parsed.diagnostics, Vec::new());
        print_json_stdout(&envelope)
    } else {
        println!("{}", export.text);
        ExitCode::SUCCESS
    }
}

fn run_speech(args: SpeechArgs) -> ExitCode {
    let engine = match empty_engine_with_limits(&args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let bytes = match read_input_bytes(&args.input, &args.input_file) {
        Ok(bytes) => bytes,
        Err(error) => return setup_failure(error, args.json),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let request = request_options(format, args.display, preamble.as_ref(), None);
    let parsed = match engine.parse_request(&bytes, &request) {
        Ok(parsed) => parsed,
        Err(error) => {
            return fail_agent_with_preamble(
                &error,
                Some(format.as_str()),
                args.json,
                preamble.as_ref(),
            );
        }
    };
    let speech = to_speech_document(&parsed.document);
    if let Err(error) = speech.validate() {
        return host_failure(args.json, "internal", error.message().to_string());
    }
    let text = to_english_text(&speech);
    if args.json {
        let document = match to_json_value(&speech) {
            Ok(value) => value,
            Err(message) => return host_failure(args.json, "internal", message),
        };
        let result = serde_json::json!({ "text": text, "document": document });
        let envelope = ResponseEnvelope::success(result, parsed.diagnostics, Vec::new());
        print_json_stdout(&envelope)
    } else {
        println!("{text}");
        ExitCode::SUCCESS
    }
}

fn run_hash(args: HashArgs) -> ExitCode {
    let engine = match build_engine_with_limits(&args.font, &args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let bytes = match read_input_bytes(&args.input, &args.input_file) {
        Ok(bytes) => bytes,
        Err(error) => return setup_failure(error, args.json),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let kind = match args.artifact.parse::<ArtifactKind>() {
        Ok(kind) => kind,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let color = match parse_color_arg(&args.color) {
        Ok(color) => color,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let wrap = match wrap_options(args.wrap_width, args.wrap_align.as_deref()) {
        Ok(wrap) => wrap,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let options = AgentRenderOptions {
        format,
        display: args.display,
        px_per_em: args.size,
        color,
        pdf_text: false,
        preamble: preamble.as_ref().map(|preamble| preamble.text.clone()),
        limits: None,
        wrap,
    };
    let output = match render_artifacts(&engine, &bytes, &options, &[kind]) {
        Ok(output) => output,
        Err(error) => {
            return fail_agent_with_preamble(
                &error,
                Some(format.as_str()),
                args.json,
                preamble.as_ref(),
            );
        }
    };
    let Some(rendered) = output.artifacts.first() else {
        return host_failure(args.json, "internal", "hash produced no artifact");
    };
    let result = match to_json_value(&rendered.artifact) {
        Ok(value) => value,
        Err(message) => return host_failure(args.json, "internal", message),
    };
    if args.json {
        let envelope =
            ResponseEnvelope::success(result, output.diagnostics, vec![rendered.artifact.clone()]);
        print_json_stdout(&envelope)
    } else {
        println!("{}", rendered.artifact.sha256);
        ExitCode::SUCCESS
    }
}

fn run_verify(args: VerifyArgs) -> ExitCode {
    let engine = match build_engine_with_limits(&args.font, &args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let wrap = match wrap_options(args.wrap_width, args.wrap_align.as_deref()) {
        Ok(wrap) => wrap,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    if let Some(file) = &args.file {
        let bytes = match std::fs::read(file) {
            Ok(bytes) => bytes,
            Err(error) => {
                return host_failure(
                    args.json,
                    "io",
                    format!("cannot read {}: {error}", file.display()),
                );
            }
        };
        let format = match parse_format_arg(&args.format) {
            Ok(format) => format,
            Err(error) => return setup_failure(error, args.json),
        };
        let request = with_wrap(
            request_options(format, args.display, preamble.as_ref(), None),
            wrap,
        );
        let mut report = verify_request(
            &engine,
            &bytes,
            &request,
            args.expect_error,
            format.as_str(),
        );
        mark_preamble_path(&mut report.diagnostics, preamble.as_ref());
        let result = serde_json::json!({
            "file": file.display().to_string(),
            "format": format.as_str(),
            "expect_error": args.expect_error,
            "valid": report.valid,
            "matched": report.matched,
            "deterministic": report.deterministic,
        });
        let ok = report.ok();
        if args.json {
            let envelope = if ok {
                ResponseEnvelope::success(result, report.diagnostics, Vec::new())
            } else {
                ResponseEnvelope::failure_with_result(result, report.diagnostics, Vec::new())
            };
            let _ = print_json_stdout(&envelope);
        } else {
            let _ = print_json_stdout(&result);
        }
        return ExitCode::from(if ok { 0 } else { 1 });
    }

    let dir = corpus_dir(&args.dir);
    let files = match corpus_files(&dir) {
        Ok(files) => files,
        Err(message) => return host_failure(args.json, "io", message),
    };
    let errors_dir = dir.join("errors");
    let error_files = if errors_dir.is_dir() {
        corpus_files(&errors_dir).unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut failed = 0usize;
    let mut deterministic = true;
    let mut diagnostics = Vec::new();
    for path in &files {
        let formula = match load_formula(path) {
            Ok(formula) => formula,
            Err(message) => return host_failure(args.json, "io", message),
        };
        let request = with_wrap(
            request_options(InputFormat::Tex, formula.display, preamble.as_ref(), None),
            wrap,
        );
        let first = engine.layout_request(formula.tex.as_bytes(), &request);
        let second = engine.layout_request(formula.tex.as_bytes(), &request);
        match (first, second) {
            (Ok(first), Ok(second)) => {
                if let Err(error) = first.scene.validate() {
                    failed += 1;
                    diagnostics.push(diagnostic_error(
                        "verify_invalid_scene",
                        DiagnosticStage::Scene,
                        format!("{}: {error}", path.display()),
                    ));
                    continue;
                }
                let first_bytes = match serialize(&first.scene, SceneFormat::Postcard) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        failed += 1;
                        diagnostics.push(diagnostic_error(
                            "verify_serialize",
                            DiagnosticStage::Scene,
                            format!("{}: {error}", path.display()),
                        ));
                        continue;
                    }
                };
                let second_bytes = match serialize(&second.scene, SceneFormat::Postcard) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        failed += 1;
                        diagnostics.push(diagnostic_error(
                            "verify_serialize",
                            DiagnosticStage::Scene,
                            format!("{}: {error}", path.display()),
                        ));
                        continue;
                    }
                };
                if first_bytes != second_bytes {
                    deterministic = false;
                    diagnostics.push(diagnostic_error(
                        "verify_non_deterministic",
                        DiagnosticStage::Layout,
                        format!(
                            "{}: repeated layout produced different Scene bytes",
                            path.display()
                        ),
                    ));
                }
            }
            (Err(error), _) | (_, Err(error)) => {
                failed += 1;
                let mut diagnostic = error.to_diagnostic(Some("tex"));
                diagnostic.message = format!("{}: {}", path.display(), diagnostic.message);
                diagnostics.push(diagnostic);
            }
        }
    }
    for path in &error_files {
        let formula = match load_formula(path) {
            Ok(formula) => formula,
            Err(message) => return host_failure(args.json, "io", message),
        };
        let request = with_wrap(
            request_options(InputFormat::Tex, formula.display, preamble.as_ref(), None),
            wrap,
        );
        match engine.layout_request(formula.tex.as_bytes(), &request) {
            Err(_) => {}
            Ok(_) => {
                failed += 1;
                diagnostics.push(diagnostic_error(
                    "verify_unexpected_success",
                    DiagnosticStage::Layout,
                    format!("{}: expected an error but layout succeeded", path.display()),
                ));
            }
        }
    }
    mark_preamble_path(&mut diagnostics, preamble.as_ref());
    let ok = failed == 0 && deterministic;
    let result = serde_json::json!({
        "corpus": dir.display().to_string(),
        "formulas": files.len(),
        "expected_errors": error_files.len(),
        "failed": failed,
        "deterministic": deterministic,
    });
    if args.json {
        let envelope = if ok {
            ResponseEnvelope::success(result, diagnostics, Vec::new())
        } else {
            ResponseEnvelope::failure_with_result(result, diagnostics, Vec::new())
        };
        let _ = print_json_stdout(&envelope);
    } else {
        let _ = print_json_stdout(&result);
    }
    ExitCode::from(if ok { 0 } else { 1 })
}

fn run_render(args: RenderArgs) -> ExitCode {
    let engine = match build_engine_with_limits(&args.font, &args.limits) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, args.json),
    };
    let preamble = match load_preamble(&args.preamble) {
        Ok(preamble) => preamble,
        Err(error) => return setup_failure(error, args.json),
    };
    let color = match parse_color_arg(&args.color) {
        Ok(color) => color,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let format = match parse_format_arg(&args.format) {
        Ok(format) => format,
        Err(error) => return setup_failure(error, args.json),
    };
    let wrap = match wrap_options(args.wrap_width, args.wrap_align.as_deref()) {
        Ok(wrap) => wrap,
        Err(message) => return host_failure(args.json, "invalid_argument", message),
    };
    let request = with_wrap(
        request_options(format, args.display, preamble.as_ref(), None),
        wrap,
    );
    if args.inspect {
        let inspection = match engine.inspect_request(args.input.as_bytes(), &request) {
            Ok(inspection) => inspection,
            Err(error) => {
                return fail_agent_with_preamble(
                    &error,
                    Some(format.as_str()),
                    args.json,
                    preamble.as_ref(),
                );
            }
        };
        let diagnostics = inspection.diagnostics.clone();
        let result = match to_json_value(&inspection) {
            Ok(value) => value,
            Err(message) => return host_failure(args.json, "internal", message),
        };
        return emit_success(result, diagnostics, Vec::new(), args.json);
    }
    if args.pdf_text && args.pdf.is_none() {
        return host_failure(args.json, "invalid_argument", "--pdf-text requires --pdf");
    }
    let explicit_outputs = args.svg.is_some()
        || args.png.is_some()
        || args.pdf.is_some()
        || args.mathml.is_some()
        || args.rgba.is_some()
        || args.commands.is_some()
        || args.scene.is_some();
    let mut requested = Vec::new();
    if args.svg.is_some() || !explicit_outputs {
        requested.push(ArtifactKind::Svg);
    }
    if args.pdf.is_some() {
        requested.push(ArtifactKind::Pdf);
    }
    if args.png.is_some() {
        requested.push(ArtifactKind::Png);
    }
    if args.rgba.is_some() {
        requested.push(ArtifactKind::Rgba);
    }
    if args.commands.is_some() {
        requested.push(ArtifactKind::CanvasCommands);
    }
    if args.mathml.is_some() {
        requested.push(ArtifactKind::Mathml);
    }
    let options = AgentRenderOptions {
        format,
        display: args.display,
        px_per_em: args.size,
        color,
        pdf_text: args.pdf_text,
        preamble: preamble.as_ref().map(|preamble| preamble.text.clone()),
        limits: None,
        wrap,
    };
    let output = match render_artifacts(&engine, args.input.as_bytes(), &options, &requested) {
        Ok(output) => output,
        Err(error) => {
            return fail_agent_with_preamble(
                &error,
                Some(format.as_str()),
                args.json,
                preamble.as_ref(),
            );
        }
    };
    let path_for = |kind: &str| -> Option<&PathBuf> {
        match kind {
            "svg" => args.svg.as_ref(),
            "pdf" => args.pdf.as_ref(),
            "png" => args.png.as_ref(),
            "rgba" => args.rgba.as_ref(),
            "canvas-commands" => args.commands.as_ref(),
            "mathml" => args.mathml.as_ref(),
            _ => None,
        }
    };
    let mut artifact_metadata = Vec::with_capacity(output.artifacts.len());
    for rendered in &output.artifacts {
        let mut artifact = rendered.artifact.clone();
        if let Some(path) = path_for(rendered.artifact.kind.as_str()) {
            if let Err(error) = std::fs::write(path, &rendered.bytes) {
                return host_failure(
                    args.json,
                    "io",
                    format!("cannot write {}: {error}", path.display()),
                );
            }
            artifact.path = Some(path.display().to_string());
        }
        artifact_metadata.push(artifact);
    }
    if let Some(path) = &args.scene {
        let scene_output = match engine.layout_request(args.input.as_bytes(), &request) {
            Ok(output) => output,
            Err(error) => {
                return fail_agent_with_preamble(
                    &error,
                    Some(format.as_str()),
                    args.json,
                    preamble.as_ref(),
                );
            }
        };
        let json = path
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
        let result = if json {
            serialize_json_pretty(&scene_output.scene).map(|text| text.into_bytes())
        } else {
            serialize(&scene_output.scene, SceneFormat::Postcard)
        };
        match result {
            Ok(bytes) => {
                if let Err(error) = std::fs::write(path, bytes) {
                    return host_failure(
                        args.json,
                        "io",
                        format!("cannot write {}: {error}", path.display()),
                    );
                }
            }
            Err(error) => {
                let error = MathwrightError::from(error);
                return fail_agent(&error, None, args.json);
            }
        }
    }
    if args.json {
        let result = serde_json::json!({
            "format": output.input_format.as_str(),
            "display": output.display,
            "width": output.width,
            "ascent": output.ascent,
            "descent": output.descent,
            "items": output.items,
        });
        let envelope = ResponseEnvelope::success(result, output.diagnostics, artifact_metadata);
        print_json_stdout(&envelope)
    } else if !explicit_outputs {
        let svg = output
            .artifacts
            .iter()
            .find(|rendered| rendered.artifact.kind == "svg")
            .map(|rendered| rendered.bytes.as_slice())
            .unwrap_or_default();
        match std::str::from_utf8(svg) {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(error) => host_failure(
                args.json,
                "internal",
                format!("SVG output is not UTF-8: {error}"),
            ),
        }
    } else {
        ExitCode::SUCCESS
    }
}

struct CorpusFormula {
    stem: String,
    tex: String,
    display: bool,
}

fn corpus_dir(dir: &Option<PathBuf>) -> PathBuf {
    dir.clone().unwrap_or_else(|| PathBuf::from("tests/corpus"))
}

fn load_formula(path: &Path) -> Result<CorpusFormula, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut display = true;
    let mut tex = raw.as_str();
    if let Some(rest) = tex.strip_prefix("% inline\n") {
        display = false;
        tex = rest;
    } else if let Some(rest) = tex.strip_prefix("% display\n") {
        tex = rest;
    }
    let trimmed = tex.trim();
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("formula")
        .to_string();
    Ok(CorpusFormula {
        stem,
        tex: trimmed.to_string(),
        display,
    })
}

fn corpus_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|error| format!("cannot list {}: {error}", dir.display()))?;
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|value| value.to_str()) == Some("tex") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn golden_snapshot_name(stem: &str, suffix: &str) -> String {
    let sanitized: String = stem
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect();
    format!("{sanitized}_{suffix}")
}

fn run_golden_hash(engine: &Engine, files: &[PathBuf]) -> ExitCode {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for path in files {
        let formula = match load_formula(path) {
            Ok(formula) => formula,
            Err(message) => {
                eprintln!("mathwright: {message}");
                return ExitCode::from(2);
            }
        };
        let request = with_wrap(
            request_options(InputFormat::Tex, formula.display, None, None),
            None,
        );
        let output = match engine.layout_request(formula.tex.as_bytes(), &request) {
            Ok(output) => output,
            Err(error) => {
                eprintln!("mathwright: {}: {error}", path.display());
                print_error_diagnostic(&error, Some("tex"));
                return ExitCode::from(1);
            }
        };
        let bytes = match serialize(&output.scene, SceneFormat::Postcard) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("mathwright: {}: {error}", path.display());
                return ExitCode::from(2);
            }
        };
        hasher.update(formula.stem.as_bytes());
        hasher.update([0u8]);
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }
    let digest: [u8; 32] = hasher.finalize().into();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    println!("{hex}");
    ExitCode::SUCCESS
}

fn run_golden(args: GoldenArgs) -> ExitCode {
    if args.update {
        let current = match std::env::current_exe() {
            Ok(path) => path,
            Err(error) => {
                eprintln!("mathwright: cannot locate current executable: {error}");
                return ExitCode::from(2);
            }
        };
        let mut forwarded: Vec<std::ffi::OsString> = Vec::new();
        for arg in std::env::args_os().skip(1) {
            if arg == "--update" {
                continue;
            }
            forwarded.push(arg);
        }
        let status = std::process::Command::new(current)
            .args(forwarded)
            .env("INSTA_UPDATE", "force")
            .status();
        return match status {
            Ok(status) if status.success() => ExitCode::SUCCESS,
            Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
            Err(error) => {
                eprintln!("mathwright: cannot run snapshot update: {error}");
                ExitCode::from(2)
            }
        };
    }
    let engine = match build_engine(&args.font) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, false),
    };
    let dir = corpus_dir(&args.dir);
    let files = match corpus_files(&dir) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
    };
    if files.is_empty() {
        eprintln!(
            "mathwright: corpus directory {} has no .tex files",
            dir.display()
        );
        return ExitCode::from(2);
    }
    if args.hash {
        return run_golden_hash(&engine, &files);
    }
    let render_opts = match render_options(None, 24.0) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
    };
    let mut prepared: Vec<(String, String, String)> = Vec::new();
    for path in files {
        let formula = match load_formula(&path) {
            Ok(formula) => formula,
            Err(message) => {
                eprintln!("mathwright: {message}");
                return ExitCode::from(2);
            }
        };
        let request = with_wrap(
            request_options(InputFormat::Tex, formula.display, None, None),
            None,
        );
        let output = match engine.layout_request(formula.tex.as_bytes(), &request) {
            Ok(output) => output,
            Err(error) => {
                eprintln!("mathwright: {}: {error}", path.display());
                print_error_diagnostic(&error, Some("tex"));
                return ExitCode::from(1);
            }
        };
        let scene_json = match serialize_json_pretty(&output.scene) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("mathwright: {}: {error}", path.display());
                return ExitCode::from(2);
            }
        };
        let svg = match render_svg(&output.scene, &engine, &render_opts) {
            Ok(svg) => svg,
            Err(error) => {
                print_error_diagnostic(&error, None);
                return ExitCode::from(1);
            }
        };
        prepared.push((formula.stem, scene_json, svg));
    }
    let snapshots = match std::path::absolute(dir.join("snapshots")) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("mathwright: cannot resolve snapshot path: {error}");
            return ExitCode::from(2);
        }
    };
    let mut settings = insta::Settings::clone_current();
    settings.set_snapshot_path(snapshots);
    settings.set_prepend_module_to_snapshot(false);
    settings.bind(|| {
        for (stem, scene_json, svg) in &prepared {
            let scene_name = golden_snapshot_name(stem, "scene");
            insta::assert_snapshot!(scene_name, scene_json);
            let svg_name = golden_snapshot_name(stem, "svg");
            insta::assert_snapshot!(svg_name, svg);
        }
    });
    println!("golden: {} formulas verified", prepared.len());
    ExitCode::SUCCESS
}

fn engine_from_data(data: Arc<[u8]>, name: &str) -> Result<Engine, String> {
    let mut engine = Engine::new();
    let id = engine
        .register_math_font(name, data)
        .map_err(|error| format!("font registration failed: {error}"))?;
    engine
        .set_default_math_font(id)
        .map_err(|error| format!("font selection failed: {error}"))?;
    Ok(engine)
}

fn compare_corpus(
    candidate: &Engine,
    reference: &Engine,
    corpus: &Path,
) -> Result<(usize, usize, Vec<String>), String> {
    let files = corpus_files(corpus)?;
    let mut matching = 0usize;
    let mut mismatching = Vec::new();
    for path in &files {
        let formula = load_formula(path)?;
        let request = with_wrap(
            request_options(InputFormat::Tex, formula.display, None, None),
            None,
        );
        let reference_scene = match reference.layout_request(formula.tex.as_bytes(), &request) {
            Ok(output) => serialize(&output.scene, SceneFormat::Postcard)
                .map_err(|error| error.to_string())?,
            Err(error) => {
                mismatching.push(format!("{}: reference failed: {error}", formula.stem));
                continue;
            }
        };
        match candidate.layout_request(formula.tex.as_bytes(), &request) {
            Ok(output) => {
                let candidate_scene = serialize(&output.scene, SceneFormat::Postcard)
                    .map_err(|error| error.to_string())?;
                if candidate_scene == reference_scene {
                    matching += 1;
                } else {
                    mismatching.push(format!("{}: scene differs", formula.stem));
                }
            }
            Err(error) => mismatching.push(format!("{}: {error}", formula.stem)),
        }
    }
    Ok((matching, files.len(), mismatching))
}

fn run_verify_font(args: VerifyFontArgs) -> ExitCode {
    let data: Arc<[u8]> = match std::fs::read(&args.font) {
        Ok(bytes) => Arc::from(bytes),
        Err(error) => {
            eprintln!("mathwright: cannot read {}: {error}", args.font.display());
            return ExitCode::from(2);
        }
    };
    let font = match mathwright::MathFont::new("candidate", data.clone()) {
        Ok(font) => font,
        Err(error) => {
            print_error_diagnostic(&error, None);
            return ExitCode::from(2);
        }
    };
    let styles = [
        MathStyle::Bold,
        MathStyle::BoldItalic,
        MathStyle::Italic,
        MathStyle::Blackboard,
        MathStyle::Calligraphic,
        MathStyle::Fraktur,
        MathStyle::SansSerif,
        MathStyle::SansSerifBold,
        MathStyle::Typewriter,
    ];
    let mut coverage_chars: Vec<char> = ('A'..='Z').chain('a'..='z').chain('0'..='9').collect();
    coverage_chars.extend(('\u{0391}'..='\u{03A9}').filter(|ch| *ch != '\u{03A2}'));
    coverage_chars.extend('\u{03B1}'..='\u{03C9}');
    coverage_chars.extend([
        '\u{03D1}', '\u{03D5}', '\u{03D6}', '\u{03F0}', '\u{03F1}', '\u{03F4}', '\u{03F5}',
        '\u{2202}', '\u{2207}',
    ]);
    let mut style_coverage = BTreeMap::new();
    for style in styles {
        let mut covered = 0usize;
        let mut total = 0usize;
        for &ch in &coverage_chars {
            total += 1;
            if font.glyph(ch, style).is_some() {
                covered += 1;
            }
        }
        style_coverage.insert(
            format!("{style:?}"),
            serde_json::json!({
                "covered": covered,
                "total": total,
            }),
        );
    }
    let vertical_chars = ['(', ')', '[', ']', '{', '}', '|', '√', '∑', '∫'];
    let mut vertical = Vec::new();
    for ch in vertical_chars {
        let description = match font.delimiter(ch, 3.0, MathStyle::Roman) {
            GlyphChoice::Assembly(parts) => format!("assembly({} parts)", parts.len()),
            GlyphChoice::Glyph(glyph) if glyph.glyph == 0 => "missing".to_string(),
            GlyphChoice::Glyph(glyph) => format!("glyph({})", glyph.glyph),
        };
        vertical.push(serde_json::json!({ "char": ch.to_string(), "construction": description }));
    }
    let horizontal_chars = ['⏞', '⏟', '→', '←'];
    let mut horizontal = Vec::new();
    for ch in horizontal_chars {
        let description = match font.horizontal(ch, 3.0, MathStyle::Roman) {
            GlyphChoice::Assembly(parts) => format!("assembly({} parts)", parts.len()),
            GlyphChoice::Glyph(glyph) if glyph.glyph == 0 => "missing".to_string(),
            GlyphChoice::Glyph(glyph) => format!("glyph({})", glyph.glyph),
        };
        horizontal.push(serde_json::json!({ "char": ch.to_string(), "construction": description }));
    }
    let constants = [
        MathConstant::AxisHeight,
        MathConstant::FractionRuleThickness,
        MathConstant::RadicalRuleThickness,
        MathConstant::ScriptPercentScaleDown,
        MathConstant::ScriptScriptPercentScaleDown,
        MathConstant::DisplayOperatorMinHeight,
    ]
    .into_iter()
    .map(|constant| {
        (
            format!("{constant:?}"),
            serde_json::json!(font.constant(constant)),
        )
    })
    .collect::<serde_json::Map<String, serde_json::Value>>();
    let mut subset_check: Option<serde_json::Value> = None;
    let mut subset_mismatches = 0usize;
    if let Some(corpus) = &args.corpus {
        let candidate_engine = match engine_from_data(data, "candidate") {
            Ok(engine) => engine,
            Err(message) => {
                eprintln!("mathwright: {message}");
                return ExitCode::from(2);
            }
        };
        let reference_data = match load_font(&args.reference) {
            Ok(data) => data,
            Err(error) => {
                eprintln!("mathwright: {}", error.message());
                return ExitCode::from(2);
            }
        };
        let reference_engine = match engine_from_data(reference_data, "reference") {
            Ok(engine) => engine,
            Err(message) => {
                eprintln!("mathwright: {message}");
                return ExitCode::from(2);
            }
        };
        match compare_corpus(&candidate_engine, &reference_engine, corpus) {
            Ok((matching, total, mismatching)) => {
                subset_mismatches = mismatching.len();
                for message in &mismatching {
                    eprintln!("mathwright: mismatch: {message}");
                }
                subset_check = Some(serde_json::json!({
                    "corpus": corpus.display().to_string(),
                    "formulas": total,
                    "matching": matching,
                    "mismatching": mismatching,
                }));
            }
            Err(message) => {
                eprintln!("mathwright: {message}");
                return ExitCode::from(2);
            }
        }
    }
    let symbol_entries: Vec<_> = mathwright_input::tex::all_symbols().collect();
    let symbol_missing: Vec<String> = symbol_entries
        .iter()
        .filter_map(|(name, value)| {
            let mut chars = value.chars();
            let glyph = chars.next()?;
            (chars.next().is_none() && font.glyph(glyph, MathStyle::Base).is_none())
                .then(|| (*name).to_string())
        })
        .collect();
    let symbol_coverage = serde_json::json!({
        "covered": symbol_entries.len() - symbol_missing.len(),
        "total": symbol_entries.len(),
        "missing": symbol_missing,
    });
    let report = serde_json::json!({
        "font": args.font.display().to_string(),
        "glyphs": font.num_glyphs(),
        "unicode_code_points": font.charmap_len(),
        "plane1_coverage": style_coverage,
        "tex_symbols": symbol_coverage,
        "constants": constants,
        "vertical_constructions": vertical,
        "horizontal_constructions": horizontal,
        "subset_check": subset_check,
    });
    if args.json {
        println!("{report}");
    } else {
        println!("font: {}", args.font.display());
        println!("glyphs: {}", font.num_glyphs());
        println!("unicode code points: {}", font.charmap_len());
        println!(
            "tex symbols: {}/{}",
            symbol_coverage["covered"].as_u64().unwrap_or(0),
            symbol_coverage["total"].as_u64().unwrap_or(0)
        );
        println!("plane-1 coverage:");
        for (style, value) in &style_coverage {
            println!(
                "  {style}: {}/{}",
                value["covered"].as_u64().unwrap_or(0),
                value["total"].as_u64().unwrap_or(0)
            );
        }
        println!("constants:");
        for (name, value) in &constants {
            println!("  {name}: {value}");
        }
        println!("vertical constructions:");
        for entry in &vertical {
            println!("  {}: {}", entry["char"], entry["construction"]);
        }
        println!("horizontal constructions:");
        for entry in &horizontal {
            println!("  {}: {}", entry["char"], entry["construction"]);
        }
        if let Some(check) = &subset_check {
            println!(
                "corpus comparison: {}/{} scenes match",
                check["matching"].as_u64().unwrap_or(0),
                check["formulas"].as_u64().unwrap_or(0)
            );
        }
    }
    if subset_mismatches > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn run_corpus(args: CorpusArgs) -> ExitCode {
    let engine = match build_engine(&args.font) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, false),
    };
    let dir = corpus_dir(&args.dir);
    let files = match corpus_files(&dir) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
    };
    let errors_dir = dir.join("errors");
    let error_files = if errors_dir.is_dir() {
        corpus_files(&errors_dir).unwrap_or_default()
    } else {
        Vec::new()
    };
    let run_one = |path: &Path, expect_error: bool| -> Result<(usize, usize, usize), String> {
        let formula = load_formula(path)?;
        let request = with_wrap(
            request_options(InputFormat::Tex, formula.display, None, None),
            None,
        );
        let result = engine.layout_request(formula.tex.as_bytes(), &request);
        match (expect_error, result) {
            (false, Ok(output)) => {
                if let Err(error) = output.scene.validate() {
                    return Err(format!("{}: invalid scene: {error}", path.display()));
                }
                let glyphs = output.scene.glyphs().count();
                let rules = output
                    .scene
                    .items
                    .iter()
                    .filter(|item| matches!(item, mathwright_scene::SceneItem::Rule(_)))
                    .count();
                let paths = output.scene.items.len() - glyphs - rules;
                Ok((glyphs, rules, paths))
            }
            (false, Err(error)) => Err(format!("{}: {error}", path.display())),
            (true, Err(_)) => Ok((0, 0, 0)),
            (true, Ok(_)) => Err(format!(
                "{}: expected an error but layout succeeded",
                path.display()
            )),
        }
    };
    let mut glyphs = 0usize;
    let mut rules = 0usize;
    let mut paths = 0usize;
    let mut failed = 0usize;
    let mut formulas = 0usize;
    let mut expected_errors = 0usize;
    if args.parallel {
        let results: Vec<Result<(usize, usize, usize), String>> =
            files.par_iter().map(|path| run_one(path, false)).collect();
        for result in results {
            match result {
                Ok((g, r, p)) => {
                    formulas += 1;
                    glyphs += g;
                    rules += r;
                    paths += p;
                }
                Err(message) => {
                    eprintln!("mathwright: {message}");
                    failed += 1;
                }
            }
        }
        let error_results: Vec<Result<(usize, usize, usize), String>> = error_files
            .par_iter()
            .map(|path| run_one(path, true))
            .collect();
        for result in error_results {
            match result {
                Ok(_) => expected_errors += 1,
                Err(message) => {
                    eprintln!("mathwright: {message}");
                    failed += 1;
                }
            }
        }
    } else {
        for path in &files {
            match run_one(path, false) {
                Ok((g, r, p)) => {
                    formulas += 1;
                    glyphs += g;
                    rules += r;
                    paths += p;
                }
                Err(message) => {
                    eprintln!("mathwright: {message}");
                    failed += 1;
                }
            }
        }
        for path in &error_files {
            match run_one(path, true) {
                Ok(_) => expected_errors += 1,
                Err(message) => {
                    eprintln!("mathwright: {message}");
                    failed += 1;
                }
            }
        }
    }
    let report = serde_json::json!({
        "formulas": formulas,
        "expected_errors": expected_errors,
        "failed": failed,
        "glyph_items": glyphs,
        "rule_items": rules,
        "path_items": paths,
    });
    println!("{report}");
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn run_report(args: ReportArgs) -> ExitCode {
    let engine = match build_engine(&args.font) {
        Ok(engine) => engine,
        Err(error) => return setup_failure(error, false),
    };
    let dir = corpus_dir(&args.dir);
    let mut files = match corpus_files(&dir) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
    };
    if let Some(limit) = args.limit {
        files.truncate(limit);
    }
    let render_opts = match render_options(None, args.size) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
    };
    let render_svg_opts = SvgOptions {
        color_mode: ColorMode::CurrentColor,
        ..SvgOptions::default()
    };
    let mut cards = String::new();
    let mut rendered = 0usize;
    let mut failed = 0usize;
    for path in &files {
        let formula = match load_formula(path) {
            Ok(formula) => formula,
            Err(message) => {
                eprintln!("mathwright: {message}");
                return ExitCode::from(2);
            }
        };
        let request = with_wrap(
            request_options(InputFormat::Tex, formula.display, None, None),
            None,
        );
        let layout = engine.layout_request(formula.tex.as_bytes(), &request);
        match layout {
            Ok(output) => {
                let svg = match render_scene(
                    &output.scene,
                    engine.fonts(),
                    SvgBackend::new(render_svg_opts.clone()),
                    &render_opts,
                ) {
                    Ok(svg) => svg,
                    Err(error) => {
                        eprintln!("mathwright: {}: {error}", path.display());
                        failed += 1;
                        continue;
                    }
                };
                rendered += 1;
                cards.push_str(&format!(
                    "<article class=\"card\"><header><h2>{stem}</h2><span class=\"mode\">{mode}</span></header><pre class=\"tex\">{tex}</pre><div class=\"formula\">{svg}</div><footer>{width:.3} em × {height:.3} em · {items} items · {warnings} warnings</footer></article>\n",
                    stem = escape_html(&formula.stem),
                    mode = if formula.display { "display" } else { "inline" },
                    tex = escape_html(&formula.tex),
                    svg = svg,
                    width = output.scene.width,
                    height = output.scene.ascent + output.scene.descent,
                    items = output.scene.items.len(),
                    warnings = output.warnings.len(),
                ));
            }
            Err(error) => {
                failed += 1;
                eprintln!("mathwright: {}: {error}", path.display());
                cards.push_str(&format!(
                    "<article class=\"card error\"><header><h2>{stem}</h2></header><pre class=\"tex\">{tex}</pre><p>{error}</p></article>\n",
                    stem = escape_html(&formula.stem),
                    tex = escape_html(&formula.tex),
                    error = escape_html(&error.message()),
                ));
            }
        }
    }
    let html = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>Mathwright corpus report</title>\n<style>\n:root {{ color-scheme: light dark; --bg: #f6f8fa; --panel: #fff; --ink: #1f2328; --muted: #57606a; --border: #d0d7de; --danger: #cf222e; }}\n@media (prefers-color-scheme: dark) {{ :root {{ --bg: #0d1117; --panel: #161b22; --ink: #e6edf3; --muted: #8d96a0; --border: #30363d; --danger: #ff7b72; }} }}\nbody {{ margin: 0; padding: 24px; background: var(--bg); color: var(--ink); font: 14px/1.45 ui-sans-serif, system-ui, sans-serif; }}\n.meta {{ color: var(--muted); margin-bottom: 20px; }}\n.grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(340px, 1fr)); gap: 14px; }}\n.card {{ background: var(--panel); border: 1px solid var(--border); border-radius: 10px; padding: 14px; display: flex; flex-direction: column; gap: 10px; break-inside: avoid; }}\n.card header {{ display: flex; justify-content: space-between; align-items: baseline; }}\n.card h2 {{ margin: 0; font-size: 13px; font-family: ui-monospace, monospace; }}\n.mode, footer {{ color: var(--muted); font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; }}\n.tex {{ margin: 0; padding: 8px; border-radius: 6px; background: var(--bg); font: 12px/1.45 ui-monospace, monospace; white-space: pre-wrap; word-break: break-word; }}\n.formula {{ min-height: 74px; display: flex; align-items: center; justify-content: center; overflow: auto; padding: 8px 0; }}\n.formula svg {{ max-width: 100%; height: auto; }}\n.card.error {{ border-color: var(--danger); }}\n.card.error p {{ color: var(--danger); margin: 0; font-family: ui-monospace, monospace; }}\n</style>\n</head>\n<body>\n<h1>Mathwright corpus report</h1>\n<p class=\"meta\">{rendered} rendered, {failed} failed · source: {source}</p>\n<div class=\"grid\">\n{cards}</div>\n</body>\n</html>\n",
        rendered = rendered,
        failed = failed,
        source = escape_html(&dir.display().to_string()),
        cards = cards,
    );
    if let Err(error) = std::fs::write(&args.out, html) {
        eprintln!("mathwright: cannot write {}: {error}", args.out.display());
        return ExitCode::from(2);
    }
    println!(
        "report: {} rendered, {} failed -> {}",
        rendered,
        failed,
        args.out.display()
    );
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    let raw_args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let wants_json = raw_args.iter().any(|arg| arg == "--json");
    let cli = match Cli::try_parse_from(&raw_args) {
        Ok(cli) => cli,
        Err(error) => {
            if !error.use_stderr() {
                let _ = error.print();
                return ExitCode::SUCCESS;
            }
            if wants_json {
                return host_failure(true, "invalid_argument", error.to_string());
            }
            let _ = error.print();
            return ExitCode::from(2);
        }
    };
    match cli.command {
        Command::Version(args) => run_version(args),
        Command::Capabilities(args) => run_capabilities(args),
        Command::Parse(args) => run_parse(args),
        Command::Validate(args) => run_validate(args),
        Command::Inspect(args) => run_inspect(args),
        Command::Measure(args) => run_measure(args),
        Command::Fragments(args) => run_fragments(args),
        Command::Render(args) => run_render(args),
        Command::Export(args) => run_export(args),
        Command::Speech(args) => run_speech(args),
        Command::Verify(args) => run_verify(args),
        Command::Hash(args) => run_hash(args),
        Command::Golden(args) => run_golden(args),
        Command::VerifyFont(args) => run_verify_font(args),
        Command::Corpus(args) => run_corpus(args),
        Command::Report(args) => run_report(args),
    }
}
