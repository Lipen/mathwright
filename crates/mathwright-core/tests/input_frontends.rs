//! Multi-format frontend integration tests through the core engine.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{
    Engine, InputFormat, LayoutOptions, Limits, MathIrDocument, ParseOptions, layout_ir,
    parse_input_text, to_math_ml_document,
};
use mathwright_font::FontData;
use mathwright_scene::{SceneFormat, serialize};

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

fn ast_json(document: &MathIrDocument) -> String {
    serde_json::json!({
        "input_schema": mathwright_core::AST_JSON_SCHEMA_VERSION,
        "expression": document.expression,
        "source_map": [],
        "diagnostics": [],
        "extensions": {},
    })
    .to_string()
}

fn layout_bytes(engine: &Engine, document: &MathIrDocument) -> Vec<u8> {
    let output = engine
        .layout_ir(document, LayoutOptions::default())
        .unwrap();
    serialize(&output.scene, SceneFormat::Postcard).unwrap()
}

#[test]
fn engine_accepts_all_frontend_formats_and_reports_limits_and_losses() {
    let engine = engine_with_lm();
    let tex = engine
        .parse_input_text(r"\frac{a+b}{c}", InputFormat::Tex, ParseOptions::default())
        .unwrap();
    let mathml = engine
        .parse_input_text(
            "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>",
            InputFormat::MathMl,
            ParseOptions::default(),
        )
        .unwrap();
    let unicode = engine
        .parse_input_text("{a+b}/c", InputFormat::UnicodeMath, ParseOptions::default())
        .unwrap();
    let typst = engine
        .parse_input_text("(a+b)/c", InputFormat::TypstMath, ParseOptions::default())
        .unwrap();
    let ast = engine
        .parse_input_text(
            &ast_json(&tex.document),
            InputFormat::AstJson,
            ParseOptions::default(),
        )
        .unwrap();
    let omml = engine
        .parse_input_text(
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a+b</m:t></m:r></m:num><m:den><m:r><m:t>c</m:t></m:r></m:den></m:f></m:oMath>"#,
            InputFormat::Omml,
            ParseOptions::default(),
        )
        .unwrap();

    assert_eq!(mathml.format, InputFormat::MathMl);
    assert_eq!(unicode.format, InputFormat::UnicodeMath);
    assert_eq!(typst.format, InputFormat::TypstMath);
    assert_eq!(ast.format, InputFormat::AstJson);
    assert_eq!(omml.format, InputFormat::Omml);
    let reference = layout_bytes(&engine, &tex.document);
    assert_eq!(layout_bytes(&engine, &mathml.document), reference);
    assert_eq!(layout_bytes(&engine, &unicode.document), reference);
    assert_eq!(layout_bytes(&engine, &typst.document), reference);
    assert_eq!(layout_bytes(&engine, &ast.document), reference);
    assert_eq!(layout_bytes(&engine, &omml.document), reference);

    let lossy = engine
        .parse_input_text("x <= 1", InputFormat::UnicodeMath, ParseOptions::default())
        .unwrap();
    assert_eq!(lossy.losses.len(), 1);
    let output = engine
        .layout_with_format("x <= 1", InputFormat::UnicodeMath, LayoutOptions::default())
        .unwrap();
    assert!(
        output
            .diagnostics
            .iter()
            .any(|d| d.severity == mathwright_core::DiagnosticSeverity::Warning)
    );
    let inspection = engine
        .inspect_with_format("x <= 1", InputFormat::UnicodeMath, LayoutOptions::default())
        .unwrap();
    assert_eq!(inspection.losses.len(), 1);
    assert!(
        inspection
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.stage == mathwright_core::DiagnosticStage::Input)
    );

    let error = engine
        .layout_with_format("x+1", InputFormat::Auto, LayoutOptions::default())
        .unwrap_err();
    assert_eq!(error.code(), "auto_format_ambiguous");
    assert_eq!(error.stage(), mathwright_core::DiagnosticStage::Input);
    let diagnostic = error.to_diagnostic(None);
    assert_eq!(diagnostic.code, "auto_format_ambiguous");
    assert_eq!(diagnostic.format.as_deref(), Some("auto"));

    let limits = mathwright_core::Limits {
        max_input_bytes: 4,
        ..mathwright_core::Limits::default()
    };
    let error = mathwright_core::parse_input_text(
        "{\"input_schema\":\"ast-json/1\",\"expression\":{}}",
        InputFormat::AstJson,
        ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code(), "resource_limit");
    assert_eq!(error.stage(), mathwright_core::DiagnosticStage::Input);
    let diagnostic = error.to_diagnostic(None);
    assert_eq!(diagnostic.stage, mathwright_core::DiagnosticStage::Input);

    let omml_lossy = engine
        .parse_input_text(
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:rPr><m:scr m:val="script"/><m:sty m:val="i"/></m:rPr><m:t>x</m:t></m:r></m:oMath>"#,
            InputFormat::Omml,
            ParseOptions::default(),
        )
        .unwrap();
    assert_eq!(omml_lossy.losses.len(), 1);
    assert_eq!(omml_lossy.losses[0].code, "approximated_style");
    let inspection = engine
        .inspect_with_format(
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:rPr><m:scr m:val="script"/><m:sty m:val="i"/></m:rPr><m:t>x</m:t></m:r></m:oMath>"#,
            InputFormat::Omml,
            LayoutOptions::default(),
        )
        .unwrap();
    assert_eq!(inspection.losses.len(), 1);
    let output = engine
        .layout_with_format(
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:rPr><m:scr m:val="script"/><m:sty m:val="i"/></m:rPr><m:t>x</m:t></m:r></m:oMath>"#,
            InputFormat::Omml,
            LayoutOptions::default(),
        )
        .unwrap();
    assert!(
        output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "approximated_style"
                && diagnostic.format.as_deref() == Some("omml"))
    );
}

#[test]
fn asciimath_layout_matches_tex_reference_cases() {
    let engine = engine_with_lm();
    let cases = [
        (
            "fraction and radical",
            r"\frac{a+b}{c} + \sqrt{x^2+1}",
            "(a+b)/c + sqrt(x^2 + 1)",
        ),
        (
            "sum and function",
            r"\sum_{i=1}^{n} i^2 = \frac{n\left(n+1\right)\left(2n+1\right)}{6}",
            "sum_(i=1)^n i^2 = (n(n+1)(2n+1))/6",
        ),
        (
            "parenthesized matrix",
            r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
            "((a,b),(c,d))",
        ),
        ("hat accent", r"\hat{x} + \vec{v}", "hat(x) + vec(v)"),
    ];
    for (name, tex, ascii) in cases {
        let reference = engine
            .parse_input_text(tex, InputFormat::Tex, ParseOptions::default())
            .unwrap_or_else(|error| panic!("{name}: TeX parse failed: {error}"));
        let parsed = engine
            .parse_input_text(ascii, InputFormat::AsciiMath, ParseOptions::default())
            .unwrap_or_else(|error| panic!("{name}: AsciiMath parse failed: {error}"));
        assert_eq!(parsed.format, InputFormat::AsciiMath, "{name}");
        assert!(parsed.losses.is_empty(), "{name}");
        assert_eq!(
            layout_bytes(&engine, &parsed.document),
            layout_bytes(&engine, &reference.document),
            "{name}"
        );
    }

    for ascii in [
        "[[a,b,|,c],[d,e,|,f]]",
        "{(x, x >= 0),(-x, x < 0):}",
        "obrace(a+b) + ubrace(c)_(d)",
        "overset(x)(=) + underset(y)(~)",
        "color(red)(x+1) + cancel(y)",
        "bb \"Ab\" + text(hello)",
    ] {
        let parsed = engine
            .parse_input_text(ascii, InputFormat::AsciiMath, ParseOptions::default())
            .unwrap_or_else(|error| panic!("{ascii}: parse failed: {error}"));
        let output = engine
            .layout_ir(&parsed.document, LayoutOptions::default())
            .unwrap_or_else(|error| panic!("{ascii}: layout failed: {error}"));
        output.scene.validate().unwrap();
        assert!(output.scene.width.is_finite() && output.scene.width > 0.0);
    }
}

#[test]
fn mathml_exporter_and_parser_preserve_layout_for_supported_constructs() {
    let engine = engine_with_lm();
    let formulas = [
        "x + 1",
        r"\frac{a+b}{c}",
        "x_i^2",
        r"\sqrt{x^2 + 1}",
        r"\sqrt[3]{x}",
        r"\left(a+b\right)",
        r"\sum_{i=1}^{n} i",
        r"\sin x",
        r"\hat{x}",
        r"\vec{v}",
        r"\overline{a+b}",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\begin{array}{lcr} a & b & c \end{array}",
        r"\begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases}",
        r"\text{distance} = v \cdot t",
        r"\textcolor{red}{x}",
        r"\boxed{x+1}",
        r"\fbox{x+1}",
        r"\colorbox{#ffe0b2}{x+1}",
        r"\cancel{x}",
        r"\bcancel{x}",
        r"\xcancel{x}",
        r"\left( a \middle| b \right)",
        r"\left\lang \frac{a}{b} \middle| c \right\rang",
        r"\boldsymbol{x+y}",
        r"\cfrac[l]{a}{b}",
        r"\cfrac[r]{a+b}{c}",
        r"\genfrac{(}{)}{0pt}{}{n}{k}",
        r"\genfrac{}{}{0pt}{}{a}{b}",
        r"\genfrac{}{}{1pt}{}{a}{b}",
        r"\lang x \rang",
        r"\phantom{x} y",
    ];
    for tex in formulas {
        let reference = engine
            .parse_input_text(tex, InputFormat::Tex, ParseOptions::default())
            .unwrap();
        let expected = layout_bytes(&engine, &reference.document);
        let mathml = to_math_ml_document(&reference.document);
        let parsed = engine
            .parse_input_text(&mathml, InputFormat::MathMl, ParseOptions::default())
            .unwrap_or_else(|error| panic!("parse failed for {tex}: {mathml}: {error}"));
        assert_eq!(
            layout_bytes(&engine, &parsed.document),
            expected,
            "scene mismatch for {tex}; mathml={mathml}"
        );
    }
}

#[test]
fn free_functions_parse_all_formats_and_enforce_ir_validity() {
    let document = parse_input_text(
        "x^2",
        InputFormat::UnicodeMath,
        ParseOptions::default(),
        &Limits::default(),
    )
    .unwrap();
    document.document.validate().unwrap();
    let engine = engine_with_lm();
    let output = layout_ir(
        &document.document,
        engine.fonts(),
        &Limits::default(),
        false,
    )
    .unwrap();
    assert!(output.scene.width > 0.0);
}
