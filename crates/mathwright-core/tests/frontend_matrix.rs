//! Combinatorial frontend contract matrix: all formats across core operations.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{Engine, InputFormat, LayoutOptions, Limits, ParseOptions, validate_input};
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

fn valid_input(format: InputFormat) -> &'static str {
    match format {
        InputFormat::Tex => r"\frac{a+b}{c}",
        InputFormat::AstJson => {
            r#"{"input_schema":"ast-json/1","expression":{"id":0,"kind":{"type":"number","text":"1","variant":"normal","role":"ordinary"}}}"#
        }
        InputFormat::MathMl => {
            "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>"
        }
        InputFormat::UnicodeMath => "{a+b}/c",
        InputFormat::TypstMath => "(a+b)/c",
        InputFormat::Omml => {
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a+b</m:t></m:r></m:num><m:den><m:r><m:t>c</m:t></m:r></m:den></m:f></m:oMath>"#
        }
        InputFormat::AsciiMath => "(a+b)/c",
        InputFormat::Auto => "\\frac{a+b}{c}",
    }
}

fn invalid_input(format: InputFormat) -> &'static str {
    match format {
        InputFormat::Tex => r"\frac{a}{b",
        InputFormat::AstJson => "{",
        InputFormat::MathMl => "<math><mi>x</mi>",
        InputFormat::UnicodeMath => "{",
        InputFormat::TypstMath => "frac(",
        InputFormat::Omml => {
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r>"#
        }
        InputFormat::AsciiMath => "(",
        InputFormat::Auto => "<math><mi>x</mi>",
    }
}

#[test]
fn every_explicit_format_supports_parse_inspect_measure_validate_and_layout() {
    let engine = engine_with_lm();
    for format in InputFormat::all() {
        let input = valid_input(*format);
        let parsed = engine
            .parse_input(input.as_bytes(), *format, ParseOptions::default())
            .unwrap_or_else(|error| panic!("{format} parse failed: {error}"));
        parsed.document.validate().unwrap();
        assert_eq!(parsed.format, *format);

        let inspection = engine
            .inspect_input(input.as_bytes(), *format, LayoutOptions { display: true })
            .unwrap_or_else(|error| panic!("{format} inspect failed: {error}"));
        inspection.model.validate().unwrap();
        inspection.fonts.validate().unwrap();

        let measurements = engine
            .measure_input(input.as_bytes(), *format, LayoutOptions { display: true })
            .unwrap_or_else(|error| panic!("{format} measure failed: {error}"));
        assert!(measurements.width.is_finite() && measurements.width >= 0.0);
        assert!(measurements.ascent.is_finite() && measurements.descent.is_finite());
        assert_eq!(measurements.schema_version, "measurements/1");
        assert_eq!(measurements.baseline, measurements.ascent);
        assert!(measurements.ink_bounds.is_some());

        let report = validate_input(&engine, input.as_bytes(), *format);
        assert!(report.valid, "{format}: {:?}", report.diagnostics);
        assert_eq!(report.format.as_deref(), Some(format.as_str()));

        let output = engine
            .layout_input(input.as_bytes(), *format, LayoutOptions { display: true })
            .unwrap_or_else(|error| panic!("{format} layout failed: {error}"));
        output.scene.validate().unwrap();
        assert!(output.scene.width.is_finite() && output.scene.ascent.is_finite());
    }
}

#[test]
fn every_explicit_format_rejects_invalid_input_consistently() {
    let engine = engine_with_lm();
    for format in InputFormat::all() {
        let input = invalid_input(*format);
        let parse_error = engine
            .parse_input(input.as_bytes(), *format, ParseOptions::default())
            .unwrap_err();
        assert!(!parse_error.code().is_empty(), "{format}");
        assert_eq!(parse_error.stage().as_str(), "input", "{format}");

        let inspect_error = engine
            .inspect_input(input.as_bytes(), *format, LayoutOptions::default())
            .unwrap_err();
        assert_eq!(inspect_error.code(), parse_error.code(), "{format} inspect");
        let measure_error = engine
            .measure_input(input.as_bytes(), *format, LayoutOptions::default())
            .unwrap_err();
        assert_eq!(measure_error.code(), parse_error.code(), "{format} measure");
        let layout_error = engine
            .layout_input(input.as_bytes(), *format, LayoutOptions::default())
            .unwrap_err();
        assert_eq!(layout_error.code(), parse_error.code(), "{format} layout");

        let report = validate_input(&engine, input.as_bytes(), *format);
        assert!(!report.valid, "{format}");
        assert!(!report.diagnostics.is_empty(), "{format}");
        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.severity == mathwright_core::DiagnosticSeverity::Error
        }));
    }
}

#[test]
fn auto_detection_works_across_supported_frontends() {
    let engine = engine_with_lm();
    let cases = [
        ("<math><mi>x</mi></math>", InputFormat::MathMl),
        (r"\frac{a}{b}", InputFormat::Tex),
        ("√x", InputFormat::UnicodeMath),
        ("root(3, x)", InputFormat::TypstMath),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>"#,
            InputFormat::Omml,
        ),
        (
            r#"{"input_schema":"ast-json/1","expression":{"id":0,"kind":{"type":"number","text":"1","variant":"normal","role":"ordinary"}}}"#,
            InputFormat::AstJson,
        ),
    ];
    for (input, expected) in cases {
        let parsed = engine
            .parse_input(input.as_bytes(), InputFormat::Auto, ParseOptions::default())
            .unwrap_or_else(|error| panic!("auto failed for {expected}: {error}"));
        assert_eq!(parsed.format, expected);
        let report = validate_input(&engine, input.as_bytes(), InputFormat::Auto);
        assert!(report.valid, "{expected}: {:?}", report.diagnostics);
        assert_eq!(report.format.as_deref(), Some(expected.as_str()));
        engine
            .measure_input(
                input.as_bytes(),
                InputFormat::Auto,
                LayoutOptions::default(),
            )
            .unwrap();
        engine
            .inspect_input(
                input.as_bytes(),
                InputFormat::Auto,
                LayoutOptions::default(),
            )
            .unwrap();
    }
}

#[test]
fn format_aliases_and_limits_matrix_are_stable() {
    for (alias, expected) in [
        ("tex", InputFormat::Tex),
        ("latex", InputFormat::Tex),
        ("ast-json", InputFormat::AstJson),
        ("ast_json", InputFormat::AstJson),
        ("json", InputFormat::AstJson),
        ("mathml", InputFormat::MathMl),
        ("mml", InputFormat::MathMl),
        ("unicodemath", InputFormat::UnicodeMath),
        ("unicode-math", InputFormat::UnicodeMath),
        ("unicode_math", InputFormat::UnicodeMath),
        ("typst-math", InputFormat::TypstMath),
        ("typst_math", InputFormat::TypstMath),
        ("typst", InputFormat::TypstMath),
        ("omml", InputFormat::Omml),
        ("omml-xml", InputFormat::Omml),
        ("ooxml-math", InputFormat::Omml),
        ("asciimath", InputFormat::AsciiMath),
        ("ascii-math", InputFormat::AsciiMath),
        ("ascii_math", InputFormat::AsciiMath),
        ("auto", InputFormat::Auto),
    ] {
        assert_eq!(InputFormat::parse(alias), Some(expected), "{alias}");
    }
    assert_eq!(InputFormat::parse("unknown"), None);

    let engine = engine_with_lm();
    let limits = Limits::default();
    let tight = Limits {
        max_input_bytes: 4,
        ..limits
    };
    let mut engine = engine;
    engine.set_limits(tight);
    assert_eq!(engine.limits().max_input_bytes, 4);
    let error = engine
        .parse_input_text(
            valid_input(InputFormat::Tex),
            InputFormat::Tex,
            ParseOptions::default(),
        )
        .unwrap_err();
    assert_eq!(error.code(), "resource_limit");
    engine.set_limits(limits);
    assert!(
        engine
            .parse_input_text(
                valid_input(InputFormat::Tex),
                InputFormat::Tex,
                ParseOptions::default()
            )
            .is_ok()
    );
}
