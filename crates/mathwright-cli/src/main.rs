//! Command-line interface for Mathwright: render, golden, verify-font and corpus.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use mathwright::{
    Engine, GlyphChoice, InputFormat, LayoutOptions, MathConstant, MathFontProvider, MathStyle,
    MathwrightError, ParseOptions, PdfOptions, RasterBackend, RasterOptions, RenderOptions,
    SvgBackend, SvgOptions, encode_png, render_pdf, render_scene, to_math_ml_document_with_display,
};
use mathwright_scene::{Color, Scene, SceneFormat, serialize, serialize_json_pretty};
use rayon::prelude::*;

#[cfg(feature = "bundled-lm-math")]
const BUNDLED_LM_MATH: &[u8] = include_bytes!("../fonts/latinmodern-math.otf");

#[derive(Parser, Debug)]
#[command(name = "mathwright", version, about = "Mathwright math rendering CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Render a formula in any supported input format to SVG, PNG, PDF, Scene, MathML or metrics.
    Render(RenderArgs),
    /// Run the golden corpus through insta snapshots.
    Golden(GoldenArgs),
    /// Report MATH table coverage and stretchy constructions of a font.
    VerifyFont(VerifyFontArgs),
    /// Lay out the golden corpus and print statistics.
    Corpus(CorpusArgs),
    /// Generate a self-contained HTML contact sheet of the corpus.
    Report(ReportArgs),
    /// Print machine-readable host capabilities as JSON.
    Capabilities,
}

#[derive(Parser, Debug)]
struct RenderArgs {
    /// Formula source in the selected input format.
    input: String,
    /// Input format: tex, ast-json, mathml, unicodemath or auto.
    #[arg(long, default_value = "tex")]
    format: String,
    /// Print IR, diagnostics, losses and metrics as JSON without rendering.
    #[arg(long)]
    inspect: bool,
    /// Path to an OpenType math font.
    #[arg(long)]
    font: Option<PathBuf>,
    /// Use display style at the root.
    #[arg(long)]
    display: bool,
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
    /// Write accessibility MathML to this path.
    #[arg(long)]
    mathml: Option<PathBuf>,
    /// Write the Scene to this path (postcard, or JSON when the extension is .json).
    #[arg(long)]
    scene: Option<PathBuf>,
    /// Print scene metrics as JSON instead of SVG.
    #[arg(long)]
    json: bool,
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

fn load_font(font: &Option<PathBuf>) -> Result<Arc<[u8]>, String> {
    match font {
        Some(path) => std::fs::read(path)
            .map(Arc::from)
            .map_err(|error| format!("cannot read font {}: {error}", path.display())),
        None => bundled_font(),
    }
}

#[cfg(feature = "bundled-lm-math")]
fn bundled_font() -> Result<Arc<[u8]>, String> {
    Ok(Arc::from(BUNDLED_LM_MATH))
}

#[cfg(not(feature = "bundled-lm-math"))]
fn bundled_font() -> Result<Arc<[u8]>, String> {
    Err("no --font given and the bundled-lm-math feature is disabled".to_string())
}

fn build_engine(font: &Option<PathBuf>) -> Result<Engine, String> {
    let data = load_font(font)?;
    let mut engine = Engine::new();
    let id = engine
        .register_math_font("primary-math", data)
        .map_err(|error| format!("font registration failed: {error}"))?;
    engine
        .set_default_math_font(id)
        .map_err(|error| format!("font selection failed: {error}"))?;
    Ok(engine)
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

fn print_error_json(error: &MathwrightError) {
    let (kind, code, offset) = error_code(error);
    let mut value = serde_json::json!({
        "error": kind,
        "code": code,
        "code_name": error.code(),
        "stage": error.stage().as_str(),
        "message": error.message(),
        "offset": offset,
    });
    if let MathwrightError::Frontend { path, format, .. } = error {
        if let Some(path) = path {
            value["path"] = serde_json::Value::String(path.clone());
        }
        if let Some(format) = format {
            value["format"] = serde_json::Value::String(format.clone());
        }
    }
    eprintln!("{value}");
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
    })
}

fn render_svg(
    scene: &Scene,
    engine: &Engine,
    opts: &RenderOptions,
    inherit: bool,
) -> Result<String, MathwrightError> {
    let options = SvgOptions {
        inherit_color: inherit,
        ..SvgOptions::default()
    };
    mathwright::render_scene(scene, engine.fonts(), SvgBackend::new(options), opts)
}

fn run_capabilities() -> ExitCode {
    let engine = Engine::new();
    let capabilities = engine
        .host_capabilities("cli")
        .with_output("svg")
        .with_output("pdf")
        .with_output("png")
        .with_output("rgba")
        .with_output("canvas-commands")
        .with_output("scene")
        .with_output("json")
        .with_operation("render")
        .with_feature("bundled-lm-math");
    match serde_json::to_string_pretty(&capabilities) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mathwright: cannot serialize capabilities: {error}");
            ExitCode::from(2)
        }
    }
}

fn run_render(args: RenderArgs) -> ExitCode {
    let engine = match build_engine(&args.font) {
        Ok(engine) => engine,
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
    };
    let color = match parse_color_arg(&args.color) {
        Ok(color) => color,
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
    };
    let opts = match render_options(color, args.size) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
    };
    let Some(format) = InputFormat::parse(&args.format) else {
        eprintln!("mathwright: unsupported input format {:?}", args.format);
        return ExitCode::from(2);
    };
    let layout_options = LayoutOptions {
        display: args.display,
    };
    let parsed = match engine.parse_input_text(
        &args.input,
        format,
        ParseOptions {
            display: args.display,
        },
    ) {
        Ok(parsed) => parsed,
        Err(error) => {
            print_error_json(&error);
            return ExitCode::from(1);
        }
    };
    if args.inspect {
        let inspection = match engine.inspect_ir(&parsed.document, layout_options) {
            Ok(mut inspection) => {
                inspection.losses = parsed.losses.clone();
                inspection
            }
            Err(error) => {
                print_error_json(&error);
                return ExitCode::from(1);
            }
        };
        match serde_json::to_string_pretty(&inspection) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("mathwright: cannot serialize inspection: {error}");
                return ExitCode::from(2);
            }
        }
        return ExitCode::SUCCESS;
    }
    let mut output = match engine.layout_ir(&parsed.document, layout_options) {
        Ok(output) => output,
        Err(error) => {
            print_error_json(&error);
            return ExitCode::from(1);
        }
    };
    if let Some(group) = output.scene.groups.first_mut() {
        group.tex = Some(Arc::from(args.input.as_str()));
    }
    output.warnings.extend(parsed.diagnostics.clone());
    output.diagnostics.extend(parsed.diagnostics);
    let svg = match render_svg(&output.scene, &engine, &opts, args.color.is_none()) {
        Ok(svg) => svg,
        Err(error) => {
            print_error_json(&error);
            return ExitCode::from(1);
        }
    };
    if let Some(path) = &args.svg
        && let Err(error) = std::fs::write(path, &svg)
    {
        eprintln!("mathwright: cannot write {}: {error}", path.display());
        return ExitCode::from(2);
    }
    if let Some(path) = &args.mathml {
        let mathml = to_math_ml_document_with_display(&parsed.document, args.display);
        if let Err(error) = std::fs::write(path, mathml) {
            eprintln!("mathwright: cannot write {}: {error}", path.display());
            return ExitCode::from(2);
        }
    }
    if let Some(path) = &args.png {
        let image = match render_scene(
            &output.scene,
            engine.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &opts,
        )
        .and_then(|image| encode_png(&image))
        {
            Ok(bytes) => bytes,
            Err(error) => {
                print_error_json(&error);
                return ExitCode::from(1);
            }
        };
        if let Err(error) = std::fs::write(path, image) {
            eprintln!("mathwright: cannot write {}: {error}", path.display());
            return ExitCode::from(2);
        }
    }
    if let Some(path) = &args.pdf {
        let options = PdfOptions {
            pt_per_em: args.size,
            default_color: color.unwrap_or(Color::BLACK),
            ..PdfOptions::default()
        };
        match render_pdf(&output.scene, engine.fonts(), &options) {
            Ok(bytes) => {
                if let Err(error) = std::fs::write(path, bytes) {
                    eprintln!("mathwright: cannot write {}: {error}", path.display());
                    return ExitCode::from(2);
                }
            }
            Err(error) => {
                print_error_json(&error);
                return ExitCode::from(1);
            }
        }
    }
    if let Some(path) = &args.scene {
        let json = path
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
        let result = if json {
            serialize_json_pretty(&output.scene).map(|text| text.into_bytes())
        } else {
            serialize(&output.scene, SceneFormat::Postcard)
        };
        match result {
            Ok(bytes) => {
                if let Err(error) = std::fs::write(path, bytes) {
                    eprintln!("mathwright: cannot write {}: {error}", path.display());
                    return ExitCode::from(2);
                }
            }
            Err(error) => {
                eprintln!("mathwright: cannot serialize scene: {error}");
                return ExitCode::from(2);
            }
        }
    }
    if args.json {
        let metrics = serde_json::json!({
            "format": parsed.format.as_str(),
            "width": output.scene.width,
            "ascent": output.scene.ascent,
            "descent": output.scene.descent,
            "items": output.scene.items.len(),
            "warnings": output.diagnostics.iter().map(|warning| serde_json::json!({
                "code": warning.code,
                "stage": warning.stage.as_str(),
                "severity": warning.severity.as_str(),
                "message": warning.message,
                "offset": warning.offset(),
                "span": warning.span,
                "details": warning.details,
            })).collect::<Vec<_>>(),
            "losses": parsed.losses,
        });
        println!("{metrics}");
    } else if args.svg.is_none()
        && args.png.is_none()
        && args.pdf.is_none()
        && args.scene.is_none()
        && args.mathml.is_none()
    {
        print!("{svg}");
    }
    ExitCode::SUCCESS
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
        let output = match engine.layout(
            &formula.tex,
            LayoutOptions {
                display: formula.display,
            },
        ) {
            Ok(output) => output,
            Err(error) => {
                eprintln!("mathwright: {}: {error}", path.display());
                print_error_json(&error);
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
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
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
        let output = match engine.layout(
            &formula.tex,
            LayoutOptions {
                display: formula.display,
            },
        ) {
            Ok(output) => output,
            Err(error) => {
                eprintln!("mathwright: {}: {error}", path.display());
                print_error_json(&error);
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
        let svg = match render_svg(&output.scene, &engine, &render_opts, true) {
            Ok(svg) => svg,
            Err(error) => {
                print_error_json(&error);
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
        let options = LayoutOptions {
            display: formula.display,
        };
        let reference_scene = match reference.layout(&formula.tex, options) {
            Ok(output) => serialize(&output.scene, SceneFormat::Postcard)
                .map_err(|error| error.to_string())?,
            Err(error) => {
                mismatching.push(format!("{}: reference failed: {error}", formula.stem));
                continue;
            }
        };
        match candidate.layout(&formula.tex, options) {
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
            print_error_json(&error);
            return ExitCode::from(2);
        }
    };
    let styles = [
        MathStyle::Bold,
        MathStyle::Italic,
        MathStyle::Blackboard,
        MathStyle::Calligraphic,
        MathStyle::Fraktur,
        MathStyle::SansSerif,
        MathStyle::Typewriter,
    ];
    let mut style_coverage = BTreeMap::new();
    for style in styles {
        let mut covered = 0usize;
        let mut total = 0usize;
        for ch in ('A'..='Z').chain('a'..='z').chain('0'..='9') {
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
            Err(message) => {
                eprintln!("mathwright: {message}");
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
    let report = serde_json::json!({
        "font": args.font.display().to_string(),
        "glyphs": font.num_glyphs(),
        "unicode_code_points": font.charmap_len(),
        "plane1_coverage": style_coverage,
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
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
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
        let result = engine.layout(
            &formula.tex,
            LayoutOptions {
                display: formula.display,
            },
        );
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
        Err(message) => {
            eprintln!("mathwright: {message}");
            return ExitCode::from(2);
        }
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
        inherit_color: true,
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
        let layout = engine.layout(
            &formula.tex,
            LayoutOptions {
                display: formula.display,
            },
        );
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
    let cli = Cli::parse();
    match cli.command {
        Command::Render(args) => run_render(args),
        Command::Golden(args) => run_golden(args),
        Command::VerifyFont(args) => run_verify_font(args),
        Command::Corpus(args) => run_corpus(args),
        Command::Report(args) => run_report(args),
        Command::Capabilities => run_capabilities(),
    }
}
