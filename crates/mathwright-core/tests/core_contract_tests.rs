//! First-spec contract tests: canonical IR, diagnostics, limits, model and metrics.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{
    BlockRole, DiagnosticSeverity, DiagnosticStage, Engine, InputError, InputFormat, LayoutOptions,
    Limits, MATH_IR_SCHEMA_VERSION, MathIrDocument, MathRole, MathVariant, MathwrightError,
    NodeKind, SourceSpan, layout_ir, parse, to_math_ml_document, try_to_math_ml_document,
};
use mathwright_font::FontData;

fn engine_with_lm() -> Engine {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "fonts",
        "latinmodern-math.otf",
    ]
    .iter()
    .collect();
    let data: FontData = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

#[test]
fn parse_returns_canonical_ir_with_schema_and_source_map() {
    let document = parse(r"\frac{a+b}{c}", &Limits::default()).unwrap();
    assert_eq!(document.schema_version, MATH_IR_SCHEMA_VERSION);
    assert_eq!(document.metadata.input_format.as_deref(), Some("tex"));
    assert!(!document.source_map.is_empty());
    let root_span = document.expression.span.unwrap();
    assert_eq!(root_span.start, 0);
    assert_eq!(root_span.end, r"\frac{a+b}{c}".len());
    document.validate().unwrap();
    let json = document.to_json_pretty().unwrap();
    let decoded = MathIrDocument::from_json(&json).unwrap();
    assert_eq!(decoded, document);
    let NodeKind::Row { children } = &decoded.expression.kind else {
        panic!("root must be a row");
    };
    assert!(matches!(children[0].kind, NodeKind::Fraction { .. }));
}

#[test]
fn layout_ir_builds_model_and_agrees_with_scene_geometry() {
    let engine = engine_with_lm();
    let document = engine
        .parse(r"\frac{a+b}{c}", LayoutOptions { display: true })
        .unwrap();
    let output = engine
        .layout_ir(&document, LayoutOptions { display: true })
        .unwrap();
    output.model.validate().unwrap();
    assert!(output.diagnostics.is_empty());
    assert_eq!(output.warnings, output.diagnostics);
    let root = output.model.root_block().unwrap();
    assert_eq!(root.role, BlockRole::Row);
    assert!((root.geometry.width - output.scene.width).abs() < 1e-9);
    assert!((root.geometry.ascent - output.scene.ascent).abs() < 1e-9);
    assert!((root.geometry.descent - output.scene.descent).abs() < 1e-9);
    assert_eq!(output.model.bounds.width, output.scene.width);
    assert!(!output.model.blocks.is_empty());
    assert!(
        output
            .model
            .blocks
            .iter()
            .any(|block| block.role == BlockRole::Fraction)
    );
    assert!(output.model.layout_fingerprint.contains("layout/"));
}

#[test]
fn inspect_and_measure_work_without_renderer() {
    let engine = engine_with_lm();
    let inspection = engine.inspect(r"x_i^2", LayoutOptions::default()).unwrap();
    assert_eq!(inspection.document.schema_version, MATH_IR_SCHEMA_VERSION);
    inspection.model.validate().unwrap();
    inspection.font_metrics.validate().unwrap();
    let font = inspection.font_metrics.font("lm-math").unwrap();
    assert!(font.units_per_em > 0.0);
    assert_eq!(font.role, mathwright_core::FontReportRole::Math);
    assert!(
        font.math_constants
            .as_ref()
            .unwrap()
            .contains_key("AxisHeight")
    );
    assert!(font.variant_count.unwrap() > 0);
    assert!(
        font.coverage
            .iter()
            .any(|entry| entry.ch == 'x' && entry.covered)
    );
    let fonts_report = engine.fonts_report();
    fonts_report.validate().unwrap();
    let math_font = fonts_report.font(0).unwrap();
    assert_eq!(math_font.role, mathwright_core::FontReportRole::Math);
    assert!(!math_font.in_text_fallback_chain);
    assert_eq!(math_font.fallback_position, None);

    let measurements = engine.measure(r"x_i^2", LayoutOptions::default()).unwrap();
    assert!(measurements.width > 0.0);
    assert!(measurements.ascent > 0.0);
    assert_eq!(measurements.schema_version, "measurements/1");
    assert_eq!(measurements.baseline, measurements.ascent);
    assert!(measurements.ink_bounds.is_some());
    assert!(measurements.to_json_pretty().unwrap().contains("\"width\""));
}

#[test]
fn errors_have_stable_code_stage_and_span() {
    let error = parse(r"\unknowncommand{x}", &Limits::default()).unwrap_err();
    assert_eq!(error.code(), "unsupported");
    assert_eq!(error.stage(), DiagnosticStage::Input);
    let diagnostic = error.to_diagnostic(Some("tex"));
    assert_eq!(diagnostic.code, "unsupported");
    assert_eq!(diagnostic.stage, DiagnosticStage::Input);
    assert_eq!(diagnostic.severity, DiagnosticSeverity::Error);
    assert_eq!(diagnostic.span.unwrap().start, 0);

    let parse_error = parse(r"\frac{a}{b", &Limits::default()).unwrap_err();
    assert_eq!(parse_error.code(), "parse");
    assert_eq!(
        parse_error.to_diagnostic(Some("tex")).span.unwrap().start,
        8
    );
}

#[test]
fn errors_map_to_canonical_error_info() {
    let error = parse(r"\frac{a}{b", &Limits::default()).unwrap_err();
    let info = error.info(Some("tex"));
    assert_eq!(info.kind, mathwright_core::ErrorKind::Parse);
    assert_eq!(info.code, "parse");
    assert_eq!(info.status_code(), 2);
    assert_eq!(info.stage, DiagnosticStage::Input);
    assert_eq!(info.format.as_deref(), Some("tex"));
    assert_eq!(info.span.unwrap().start, info.span.unwrap().end);

    let error = parse(r"\unknowncommand{x}", &Limits::default()).unwrap_err();
    let info = error.info(Some("tex"));
    assert_eq!(info.kind, mathwright_core::ErrorKind::Unsupported);
    assert_eq!(info.code, "unsupported");
    assert_eq!(info.command.as_deref(), Some("unknowncommand"));
    assert_eq!(info.line, Some(1));
    assert_eq!(info.column, Some(1));
    assert_eq!(info.span_start(), 0);

    let input_error = InputError::new("mathml_invalid_content", "bad content")
        .with_span(SourceSpan { start: 1, end: 4 })
        .with_path("/math/mfrac")
        .with_format(InputFormat::MathMl)
        .with_details(serde_json::json!({ "node": "mfrac" }));
    let info = input_error.info();
    assert_eq!(info.kind, mathwright_core::ErrorKind::Frontend);
    assert_eq!(info.code, "mathml_invalid_content");
    assert_eq!(info.format.as_deref(), Some("mathml"));
    assert_eq!(info.span, Some(SourceSpan { start: 1, end: 4 }));
    let diagnostic = info.to_diagnostic();
    assert_eq!(diagnostic.code, "mathml_invalid_content");
    assert_eq!(diagnostic.details.as_ref().unwrap()["path"], "/math/mfrac");
    assert_eq!(diagnostic.details.as_ref().unwrap()["node"], "mfrac");

    let frontend_error = InputError::new("typst_invalid_option", "bad option")
        .with_path("/frac")
        .with_format(InputFormat::TypstMath)
        .with_details(serde_json::json!({ "token": "size: nope", "construct": "frac" }));
    let mapped = mathwright_core::map_input_error(frontend_error, b"", None);
    let info = mapped.info(Some("typst-math"));
    assert_eq!(info.kind, mathwright_core::ErrorKind::Frontend);
    assert_eq!(info.code, "typst_invalid_option");
    assert_eq!(info.details.as_ref().unwrap()["token"], "size: nope");
    assert_eq!(info.details.as_ref().unwrap()["construct"], "frac");
    assert_eq!(
        info.to_diagnostic().details.as_ref().unwrap()["path"],
        "/frac"
    );

    let frontend_invalid = InputError::new("invalid_argument", "bad option");
    let frontend_info = frontend_invalid.info();
    assert_eq!(frontend_info.kind, mathwright_core::ErrorKind::Frontend);
    assert_eq!(frontend_info.code, "invalid_argument");
    assert_eq!(frontend_info.status_code(), 11);

    let invalid = mathwright_core::ErrorInfo::invalid_argument("bad option");
    assert_eq!(invalid.status_code(), 1);
    assert_eq!(invalid.kind.as_str(), "invalid_argument");
    assert_eq!(invalid.stage, DiagnosticStage::Host);
    let io = mathwright_core::ErrorInfo::io("cannot read file");
    assert_eq!(io.status_code(), 12);
    assert_eq!(io.kind.as_str(), "io");
    assert_eq!(
        mathwright_core::ErrorKind::from_status_code(12),
        Some(mathwright_core::ErrorKind::Io)
    );
    assert!(mathwright_core::ErrorKind::from_status_code(13).is_none());
}

#[test]
fn invalid_ir_is_rejected_with_ir_stage() {
    let engine = engine_with_lm();
    let mut document = parse("x", &Limits::default()).unwrap();
    document.schema_version = "math-ir/999".to_string();
    let error = engine
        .layout_ir(&document, LayoutOptions::default())
        .unwrap_err();
    assert_eq!(error.code(), "ir");
    assert_eq!(error.stage(), DiagnosticStage::Ir);
    assert!(matches!(error, MathwrightError::Ir { .. }));
}

#[test]
fn limits_apply_to_canonical_ir_and_layout() {
    let limits = Limits {
        max_nodes: 2,
        ..Limits::default()
    };
    let error = parse(r"\frac{a+b}{c}", &limits).unwrap_err();
    assert!(matches!(
        error,
        MathwrightError::ResourceLimit {
            kind: mathwright_font::LimitKind::Nodes,
            ..
        }
    ));

    let limits = Limits {
        max_depth: 2,
        ..Limits::default()
    };
    let error = parse(r"\frac{a+b}{c}", &limits).unwrap_err();
    assert!(matches!(
        error,
        MathwrightError::ResourceLimit {
            kind: mathwright_font::LimitKind::Depth,
            ..
        }
    ));

    let limits = Limits {
        max_grid_columns: 1,
        ..Limits::default()
    };
    let error = parse(r"\begin{pmatrix} a & b \end{pmatrix}", &limits).unwrap_err();
    assert!(matches!(
        error,
        MathwrightError::ResourceLimit {
            kind: mathwright_font::LimitKind::GridColumns,
            ..
        }
    ));
}

#[test]
fn mathml_exporter_consumes_canonical_ir() {
    let document = parse(r"\frac{a}{b}", &Limits::default()).unwrap();
    let mathml = to_math_ml_document(&document);
    assert!(mathml.contains("<mfrac>"));
    let fallible = try_to_math_ml_document(&document, true).unwrap();
    assert!(fallible.contains("display=\"block\""));
}

#[test]
fn layout_accepts_deserialized_ir() {
    let engine = engine_with_lm();
    let document = parse(r"\sqrt{x^2 + y^2}", &Limits::default()).unwrap();
    let json = document.to_json().unwrap();
    let decoded = MathIrDocument::from_json(&json).unwrap();
    let output = layout_ir(&decoded, engine.fonts(), &Limits::default(), false).unwrap();
    assert!(output.scene.width > 0.0);
    assert!(!output.model.blocks.is_empty());
}

#[test]
fn engine_accepts_serialized_ir_and_enforces_font_limits() {
    let engine = engine_with_lm();
    let document = engine
        .parse(r"\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    let json = document.to_json().unwrap();
    let output = engine
        .layout_ir_json(&json, LayoutOptions::default())
        .unwrap();
    assert_eq!(output.scene.width, output.model.bounds.width);

    let mut limited = Engine::new();
    limited.set_limits(Limits {
        max_fonts: 0,
        ..Limits::default()
    });
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "fonts",
        "latinmodern-math.otf",
    ]
    .iter()
    .collect();
    let data: FontData = Arc::from(std::fs::read(path).unwrap());
    let error = limited.register_math_font("lm-math", data).unwrap_err();
    assert!(matches!(
        error,
        MathwrightError::ResourceLimit {
            kind: mathwright_font::LimitKind::Fonts,
            ..
        }
    ));
}

#[test]
fn ir_nodes_use_neutral_roles_and_variants() {
    let document = parse("x + 2", &Limits::default()).unwrap();
    let NodeKind::Row { children } = &document.expression.kind else {
        panic!("root must be a row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Identifier {
            variant: MathVariant::Italic,
            role: MathRole::Ordinary,
            ..
        }
    ));
    assert!(matches!(
        &children[1].kind,
        NodeKind::Operator {
            role: MathRole::Binary,
            ..
        }
    ));
    assert!(matches!(&children[2].kind, NodeKind::Number { .. }));
}
