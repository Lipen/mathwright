//! Text export tests for TeX and UnicodeMath writers.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{
    AccentSpec, Alignment, Engine, InputFormat, IrColor, IrNode, LayoutOptions, Limits,
    MathIrDocument, MathRole, MathVariant, NodeKind, ParseOptions, Presentation, TextExportFormat,
    TextExportOptions, to_tex_document, to_unicode_math_document,
};
use mathwright_font::FontData;
use mathwright_ir::{
    BreakHint, DelimiterSize as IrDelimiterSize, DelimiterSpec as IrDelimiterSpec,
    FencedMiddle as IrFencedMiddle, GridKind as IrGridKind, TextStyle as IrTextStyle,
};
use mathwright_scene::{SceneFormat, serialize};
use serde_json::Value;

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

fn corpus_dir() -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "..", "..", "tests", "corpus"]
        .iter()
        .collect()
}

fn load_corpus_formula(path: &PathBuf) -> (String, bool) {
    let raw = std::fs::read_to_string(path).unwrap();
    let mut display = true;
    let mut tex = raw.as_str();
    if let Some(rest) = tex.strip_prefix("% inline\n") {
        display = false;
        tex = rest;
    } else if let Some(rest) = tex.strip_prefix("% display\n") {
        tex = rest;
    }
    (tex.trim().to_string(), display)
}

fn parse_tex(tex: &str, display: bool) -> mathwright_core::ParsedInput {
    mathwright_core::parse_input_text(
        tex,
        InputFormat::Tex,
        ParseOptions { display },
        &Limits::default(),
    )
    .unwrap_or_else(|error| panic!("TeX parse failed for {tex:?}: {error}"))
}

fn parse_format(text: &str, format: InputFormat, display: bool) -> mathwright_core::ParsedInput {
    mathwright_core::parse_input_text(text, format, ParseOptions { display }, &Limits::default())
        .unwrap_or_else(|error| panic!("{format} parse failed for {text:?}: {error}"))
}

fn strip_node_metadata(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, item) in map {
                if matches!(key.as_str(), "id" | "span" | "extensions") {
                    continue;
                }
                out.insert(key.clone(), strip_node_metadata(item));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(strip_node_metadata).collect()),
        other => other.clone(),
    }
}

fn normalized_expression(document: &MathIrDocument) -> Value {
    let raw = serde_json::to_value(&document.expression).unwrap();
    strip_node_metadata(&raw)
}

fn scene_bytes(engine: &Engine, document: &MathIrDocument, display: bool) -> Vec<u8> {
    let output = engine
        .layout_ir(document, LayoutOptions { display })
        .unwrap_or_else(|error| panic!("layout failed: {error}"));
    serialize(&output.scene, SceneFormat::Postcard).unwrap()
}

fn assert_tex_round_trip(engine: &Engine, tex: &str, display: bool) -> String {
    let parsed = parse_tex(tex, display);
    let export = to_tex_document(&parsed.document, &TextExportOptions { display });
    assert_eq!(export.format, TextExportFormat::Tex);
    assert!(
        export.losses.is_empty(),
        "unexpected TeX export losses for {tex:?}: {:?}",
        export.losses
    );
    assert!(
        !export.text.contains('\n'),
        "exported TeX is not single-line for {tex:?}: {:?}",
        export.text
    );
    let reparsed = parse_tex(&export.text, display);
    assert_eq!(
        normalized_expression(&parsed.document),
        normalized_expression(&reparsed.document),
        "normalized IR differs for {tex:?} -> {:?}",
        export.text
    );
    assert_eq!(
        scene_bytes(engine, &parsed.document, display),
        scene_bytes(engine, &reparsed.document, display),
        "Scene differs for {tex:?} -> {:?}",
        export.text
    );
    export.text
}

fn assert_unicode_round_trip(engine: &Engine, tex: &str, display: bool) -> String {
    let parsed = parse_tex(tex, display);
    let export = to_unicode_math_document(&parsed.document, &TextExportOptions { display });
    assert_eq!(export.format, TextExportFormat::UnicodeMath);
    assert!(
        export.losses.is_empty(),
        "unexpected UnicodeMath export losses for {tex:?}: {:?}",
        export.losses
    );
    let reparsed = parse_format(&export.text, InputFormat::UnicodeMath, display);
    assert_eq!(
        normalized_expression(&parsed.document),
        normalized_expression(&reparsed.document),
        "normalized IR differs for UnicodeMath {tex:?} -> {:?}",
        export.text
    );
    assert_eq!(
        scene_bytes(engine, &parsed.document, display),
        scene_bytes(engine, &reparsed.document, display),
        "Scene differs for UnicodeMath {tex:?} -> {:?}",
        export.text
    );
    export.text
}

fn node(id: u32, kind: NodeKind) -> IrNode {
    IrNode::new(id, kind)
}

fn identifier(id: u32, text: &str) -> IrNode {
    node(
        id,
        NodeKind::Identifier {
            text: text.to_string(),
            variant: MathVariant::Italic,
            role: MathRole::Ordinary,
        },
    )
}

fn row(id: u32, children: Vec<IrNode>) -> IrNode {
    node(id, NodeKind::Row { children })
}

fn assert_manual_exports_parse(document: &MathIrDocument, tex_codes: &[&str], us_codes: &[&str]) {
    let tex = to_tex_document(document, &TextExportOptions::default());
    assert!(!tex.text.is_empty());
    for code in tex_codes {
        assert!(
            tex.losses.iter().any(|loss| loss.code == *code),
            "missing TeX loss {code} in {:?}",
            tex.losses
        );
    }
    let reparsed_tex = parse_tex(&tex.text, false);
    reparsed_tex.document.validate().unwrap();
    let tex_again = to_tex_document(document, &TextExportOptions::default());
    assert_eq!(tex, tex_again);

    let us = to_unicode_math_document(document, &TextExportOptions::default());
    assert!(!us.text.is_empty());
    for code in us_codes {
        assert!(
            us.losses.iter().any(|loss| loss.code == *code),
            "missing UnicodeMath loss {code} in {:?}",
            us.losses
        );
    }
    let reparsed_us = parse_format(&us.text, InputFormat::UnicodeMath, false);
    reparsed_us.document.validate().unwrap();
    let us_again = to_unicode_math_document(document, &TextExportOptions::default());
    assert_eq!(us, us_again);
}

#[test]
fn tex_export_round_trips_every_corpus_formula() {
    let engine = engine_with_lm();
    let directory = corpus_dir();
    let mut files: Vec<PathBuf> = std::fs::read_dir(&directory)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.unwrap().path();
            (path.extension().and_then(|ext| ext.to_str()) == Some("tex")).then_some(path)
        })
        .collect();
    files.sort();
    assert!(
        files.len() >= 200,
        "expected the full corpus, found {}",
        files.len()
    );
    for path in &files {
        let (tex, display) = load_corpus_formula(path);
        let parsed = parse_tex(&tex, display);
        let export = to_tex_document(&parsed.document, &TextExportOptions { display });
        assert!(
            export.losses.is_empty(),
            "{}: unexpected losses {:?}",
            path.display(),
            export.losses
        );
        assert!(
            !export.text.contains('\n'),
            "{}: exported TeX must stay on one line",
            path.display()
        );
        let reparsed = parse_tex(&export.text, display);
        assert_eq!(
            normalized_expression(&parsed.document),
            normalized_expression(&reparsed.document),
            "{}: normalized IR differs for {:?}",
            path.display(),
            export.text
        );
        assert_eq!(
            scene_bytes(&engine, &parsed.document, display),
            scene_bytes(&engine, &reparsed.document, display),
            "{}: Scene differs for {:?}",
            path.display(),
            export.text
        );
    }
}

#[test]
fn tex_export_elides_redundant_mathord_for_unary_binary_operators() {
    let engine = engine_with_lm();
    let exponent = assert_tex_round_trip(&engine, "e^{-x^2}", false);
    assert_eq!(exponent, "e^{-x^2}");
    assert!(!exponent.contains("\\mathord"));
    let integral = assert_tex_round_trip(&engine, "\\int_{-\\infty}^{\\infty} e^{-x^2}\\,dx", true);
    assert!(!integral.contains("\\mathord"));
    assert!(integral.contains("e^{-x^2}"));
    let binary = assert_tex_round_trip(&engine, "a \\mathord{-} b", false);
    assert!(binary.contains("\\mathord"));
}

#[test]
fn tex_export_preserves_explicit_break_controls() {
    let parsed = parse_tex(r"a+\nobreak b\allowbreak=c", false);
    let export = to_tex_document(&parsed.document, &TextExportOptions::default());
    assert!(export.text.contains("\\nobreak"));
    assert!(export.text.contains("\\allowbreak"));
    let reparsed = parse_tex(&export.text, false);
    assert_eq!(
        strip_node_metadata(&serde_json::to_value(&parsed.document).unwrap()),
        strip_node_metadata(&serde_json::to_value(&reparsed.document).unwrap())
    );
}

#[test]
fn tex_export_keeps_break_hints_on_row_fast_paths() {
    fn with_hint(mut node: IrNode, hint: BreakHint) -> IrNode {
        node.presentation.break_before = Some(hint);
        node
    }

    let root = with_hint(row(0, vec![identifier(1, "a")]), BreakHint::Forbidden);
    let root_export = to_tex_document(&MathIrDocument::new(root), &TextExportOptions::default());
    assert!(root_export.text.starts_with("\\nobreak"));
    assert!(
        parse_tex(&root_export.text, false)
            .document
            .validate()
            .is_ok()
    );

    let numerator = with_hint(row(2, vec![identifier(3, "x")]), BreakHint::Allowed);
    let fraction = node(
        4,
        NodeKind::Fraction {
            numerator: Box::new(numerator),
            denominator: Box::new(identifier(5, "y")),
        },
    );
    let fraction_export = to_tex_document(
        &MathIrDocument::new(row(0, vec![fraction])),
        &TextExportOptions::default(),
    );
    assert!(fraction_export.text.contains("\\allowbreak"));
    assert!(
        parse_tex(&fraction_export.text, false)
            .document
            .validate()
            .is_ok()
    );

    let degree = with_hint(row(2, vec![identifier(3, "3")]), BreakHint::Forbidden);
    let radical = node(
        4,
        NodeKind::Radical {
            radicand: Box::new(row(5, vec![identifier(6, "x")])),
            degree: Some(Box::new(degree)),
        },
    );
    let radical_export = to_tex_document(
        &MathIrDocument::new(row(0, vec![radical])),
        &TextExportOptions::default(),
    );
    assert!(radical_export.text.contains("\\nobreak"));
    assert!(
        parse_tex(&radical_export.text, false)
            .document
            .validate()
            .is_ok()
    );

    let empty = with_hint(row(0, Vec::new()), BreakHint::Forbidden);
    let empty_export = to_tex_document(&MathIrDocument::new(empty), &TextExportOptions::default());
    assert!(!empty_export.text.contains("\\nobreak"));
    assert_eq!(empty_export.losses.len(), 1);
    assert_eq!(empty_export.losses[0].code, "break_hint_ignored");
    assert!(
        parse_tex(&empty_export.text, false)
            .document
            .validate()
            .is_ok()
    );

    let empty_numerator = with_hint(row(2, Vec::new()), BreakHint::Allowed);
    let fraction = node(
        4,
        NodeKind::Fraction {
            numerator: Box::new(empty_numerator),
            denominator: Box::new(identifier(5, "y")),
        },
    );
    let empty_argument_export = to_tex_document(
        &MathIrDocument::new(row(0, vec![fraction])),
        &TextExportOptions::default(),
    );
    assert!(!empty_argument_export.text.contains("\\allowbreak"));
    assert!(
        empty_argument_export
            .losses
            .iter()
            .any(|loss| loss.code == "break_hint_ignored")
    );
    assert!(
        parse_tex(&empty_argument_export.text, false)
            .document
            .validate()
            .is_ok()
    );
}

#[test]
fn tex_export_covers_tex_subset_constructs_without_losses() {
    let engine = engine_with_lm();
    let formulas = [
        "a + b",
        "x 1 + \\alpha \\langle \\dots",
        "\\frac{a}{b}",
        "\\dfrac{a}{b}",
        "\\tfrac{a}{b}",
        "\\cfrac[l]{a}{b}",
        "\\cfrac[r]{a}{b}",
        "\\genfrac{(}{)}{0pt}{}{n}{k}",
        "\\genfrac{}{}{0.1em}{0}{a}{b}",
        "{a \\atop b}",
        "\\binom{n}{k}",
        "\\dbinom{n}{k}",
        "\\tbinom{n}{k}",
        "{n \\choose k}",
        "\\sqrt{x}",
        "\\sqrt[3]{x}",
        "x_i^2",
        "x^{n+1}_i",
        "\\sum\\limits_{i=1}^{n} x",
        "\\sum\\nolimits_{i=1}^{n} x",
        "\\sum + \\prod + \\coprod + \\int + \\iint + \\iiint + \\oint",
        "\\lim + \\limsup + \\liminf + \\sin + \\operatorname{rank} + \\operatorname*{arg}",
        "a \\equiv b \\pmod{n} \\quad c \\bmod d",
        "\\left( \\frac{a}{b} \\middle| c \\right)",
        "\\left. x \\right|",
        "\\left\\lang x \\right\\rang",
        "\\Bigl( x \\Bigr)",
        "\\bigg\\{ x \\bigg\\}",
        "\\Bigg| x \\Bigg|",
        "\\big| x \\big|",
        "\\hat{x} + \\widehat{abc} + \\tilde{y} + \\widetilde{xyz} + \\vec{v}",
        "\\dot{x} + \\ddot{x} + \\dddot{x} + \\bar{z} + \\overline{AB} + \\underline{CD}",
        "\\acute{a} + \\grave{a} + \\breve{a} + \\check{a} + \\mathring{a}",
        "\\overrightarrow{AB} + \\overleftarrow{CD} + \\overleftrightarrow{EF}",
        "\\overbrace{a+b}^{n} + \\underbrace{c}_{m} + \\overbrace{x} + \\underbrace{y}",
        "\\text{hi} + \\textbf{b} + \\textit{i} + \\texttt{code}",
        "\\text{\\{x\\} 100\\% \\& \\_ \\# \\$ \\\\}",
        "\\mathrm{d} + \\mathbf{x} + \\mathit{f} + \\mathsf{A} + \\mathtt{B}",
        "\\mathbb{R} + \\mathcal{F} + \\mathscr{L} + \\mathfrak{g} + \\boldsymbol{x+y}",
        "\\displaystyle \\frac{a}{b}",
        "\\textstyle x",
        "{\\scriptstyle y}",
        "{\\scriptscriptstyle z}",
        "a\\,b\\:c\\;d\\!e\\quad f\\qquad g\\ h~i",
        "\\begin{matrix} a & b \\\\ c & d \\end{matrix}",
        "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}",
        "\\begin{bmatrix} a & b \\\\ c & d \\end{bmatrix}",
        "\\begin{Bmatrix} a & b \\\\ c & d \\end{Bmatrix}",
        "\\begin{vmatrix} a & b \\\\ c & d \\end{vmatrix}",
        "\\begin{Vmatrix} a & b \\\\ c & d \\end{Vmatrix}",
        "\\begin{array}{lcr} a & b & c \\\\ d & e & f \\end{array}",
        "\\begin{cases} x & x \\ge 0 \\\\ -x & x < 0 \\end{cases}",
        "\\begin{dcases} 1 & x = 0 \\\\ 0 & x \\ne 0 \\end{dcases}",
        "\\begin{aligned} a &= b + c \\\\ d &= e \\end{aligned}",
        "\\begin{alignedat}{2} a &= b & c &= d \\end{alignedat}",
        "\\begin{gathered} a+b \\\\ c+d \\end{gathered}",
        "\\substack{a \\\\ b \\\\ c}",
        "\\overset{a}{=} + \\underset{b}{\\max} + \\stackrel{d}{=}",
        "\\boxed{x+1} + \\fbox{x} + \\colorbox{#fff3bf}{x}",
        "\\cancel{x} + \\bcancel{y} + \\xcancel{z}",
        "\\phantom{x} + \\hphantom{x} + \\vphantom{x}",
        "\\smash{x} + \\smash[t]{x} + \\smash[b]{x}",
        "\\mathclap{x} + \\mathllap{y} + \\mathrlap{z}",
        "\\xrightarrow[a]{b} + \\xleftarrow[b]{a} + \\xleftrightarrow{c}",
        "\\textcolor{red}{x} + \\textcolor{blue}{\\beta}",
        "\\color{teal} x + y = z",
        "\\mathord{a} + \\mathbin{x} + \\mathrel{\\sim} + \\mathopen{(} + \\mathclose{)}",
        "\\mathpunct{,} + \\mathinner{\\frac{a}{b}}",
        "{}x{}",
    ];
    for formula in formulas {
        assert_tex_round_trip(&engine, formula, false);
        assert_tex_round_trip(&engine, formula, true);
    }
}

#[test]
fn unicode_math_export_round_trips_supported_constructs() {
    let engine = engine_with_lm();
    let formulas = [
        "x + 1",
        "x^2",
        "\\frac{a}{b}",
        "x_i^2",
        "\\sqrt{x}",
        "\\sqrt[3]{x}",
        "\\sum_{i=1}^{n} i",
        "\\sin x",
        "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}",
        "\\left( x + y \\right)",
        "\\left[ x + y \\right]",
        "\\alpha + \\beta",
    ];
    for formula in formulas {
        assert_unicode_round_trip(&engine, formula, false);
    }
}

#[test]
fn unicode_math_export_reports_losses_and_stays_parseable() {
    let engine = engine_with_lm();
    let cases: &[(&str, &[&str])] = &[
        ("\\text{distance} = v", &["text_flattened"]),
        ("\\hat{x}", &["accent_as_notation"]),
        (
            "\\left\\langle x \\right\\rangle",
            &["fenced_delimiter_approx"],
        ),
        ("\\boxed{x}", &["frame_ignored"]),
        ("\\cancel{x}", &["strike_as_notation"]),
        ("\\phantom{x}", &["phantom_as_notation"]),
        ("\\smash{x}", &["smash_as_notation"]),
        ("\\overbrace{a+b}^{n}", &["brace_as_notation"]),
        ("\\operatorname{rank}(A)", &["operator_name_as_identifiers"]),
        ("a \\, b", &["space_ignored"]),
        ("(x+y)", &["operator_parens_fenced"]),
        ("\\begin{cases} x & y \\end{cases}", &["grid_kind_approx"]),
        (
            "\\begin{bmatrix} a \\\\ b \\end{bmatrix}",
            &["grid_kind_approx"],
        ),
    ];
    for (formula, expected) in cases {
        let parsed = parse_tex(formula, false);
        let export = to_unicode_math_document(&parsed.document, &TextExportOptions::default());
        for code in *expected {
            assert!(
                export.losses.iter().any(|loss| loss.code == *code),
                "missing loss {code} for {formula:?}: {:?} (text={:?})",
                export.losses,
                export.text
            );
        }
        let reparsed = parse_format(&export.text, InputFormat::UnicodeMath, false);
        reparsed.document.validate().unwrap();
        let again = to_unicode_math_document(&parsed.document, &TextExportOptions::default());
        assert_eq!(export, again);
        let _ = engine;
    }
}

#[test]
fn all_frontends_export_to_tex_and_unicode_math() {
    let engine = engine_with_lm();
    let tex_document = parse_tex("\\frac{a+b}{c}", false);
    let ast_json = serde_json::json!({
        "input_schema": mathwright_core::AST_JSON_SCHEMA_VERSION,
        "expression": tex_document.document.expression,
        "source_map": [],
        "diagnostics": [],
        "extensions": {},
    })
    .to_string();
    let inputs: Vec<(InputFormat, String)> = vec![
        (InputFormat::Tex, "\\frac{a+b}{c}".to_string()),
        (InputFormat::AstJson, ast_json),
        (
            InputFormat::MathMl,
            "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>"
                .to_string(),
        ),
        (InputFormat::UnicodeMath, "{a+b}/c".to_string()),
        (InputFormat::TypstMath, "(a+b)/c".to_string()),
        (InputFormat::AsciiMath, "(a+b)/c".to_string()),
        (
            InputFormat::Omml,
            "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:f><m:num><m:r><m:t>a+b</m:t></m:r></m:num><m:den><m:r><m:t>c</m:t></m:r></m:den></m:f></m:oMath>".to_string(),
        ),
    ];
    let reference = parse_tex("\\frac{a+b}{c}", false);
    let reference_scene = scene_bytes(&engine, &reference.document, false);
    for (format, input) in inputs {
        let parsed = parse_format(&input, format, false);
        let tex = to_tex_document(&parsed.document, &TextExportOptions::default());
        assert!(
            tex.losses.is_empty(),
            "{format}: unexpected TeX losses {:?}",
            tex.losses
        );
        let reparsed_tex = parse_tex(&tex.text, false);
        assert_eq!(
            normalized_expression(&parsed.document),
            normalized_expression(&reparsed_tex.document),
            "{format}: TeX export changed IR"
        );
        assert_eq!(
            scene_bytes(&engine, &reparsed_tex.document, false),
            reference_scene,
            "{format}: TeX export changed Scene"
        );
        let us = to_unicode_math_document(&parsed.document, &TextExportOptions::default());
        let reparsed_us = parse_format(&us.text, InputFormat::UnicodeMath, false);
        reparsed_us.document.validate().unwrap();
        assert_eq!(
            scene_bytes(&engine, &reparsed_us.document, false),
            reference_scene,
            "{format}: UnicodeMath export changed Scene"
        );
        assert!(
            us.losses.is_empty(),
            "{format}: unexpected UnicodeMath losses {:?}",
            us.losses
        );
    }
}

#[test]
fn tex_and_unicode_math_export_lossy_presentation_and_nodes() {
    // Presentation wrappers and combined text style.
    let mut styled = identifier(1, "x");
    styled.presentation = Presentation {
        color: Some(IrColor::rgb(255, 0, 0)),
        variant: Some(MathVariant::Bold),
        size: Some(1.5),
        cramped: Some(true),
        ..Presentation::default()
    };
    styled
        .extensions
        .insert("note".to_string(), serde_json::json!(true));
    let plus = node(
        2,
        NodeKind::Operator {
            symbol: "+".to_string(),
            variant: MathVariant::Normal,
            role: MathRole::Binary,
        },
    );
    let mut text = node(
        3,
        NodeKind::Text {
            text: "hi".to_string(),
        },
    );
    text.presentation.text_style = Some(IrTextStyle {
        bold: true,
        italic: true,
        mono: false,
    });
    let document = MathIrDocument::new(row(0, vec![styled, plus, text]));
    assert_manual_exports_parse(
        &document,
        &[
            "extensions_ignored",
            "cramped_ignored",
            "scale_ignored",
            "text_style_partial",
        ],
        &[
            "extensions_ignored",
            "color_ignored",
            "presentation_variant_ignored",
            "presentation_size_ignored",
            "cramped_ignored",
            "text_style_ignored",
            "text_flattened",
        ],
    );

    // Group and empty attach.
    let group = node(
        1,
        NodeKind::Group {
            body: Box::new(identifier(2, "a")),
        },
    );
    let empty_attach = node(
        3,
        NodeKind::Attach {
            base: Box::new(identifier(4, "b")),
            top: None,
            bottom: None,
            top_left: None,
            bottom_left: None,
            top_right: None,
            bottom_right: None,
        },
    );
    let with_top = node(
        5,
        NodeKind::Attach {
            base: Box::new(identifier(6, "x")),
            top: Some(Box::new(identifier(7, "t"))),
            bottom: None,
            top_left: Some(Box::new(identifier(8, "l"))),
            bottom_left: None,
            top_right: None,
            bottom_right: None,
        },
    );
    let document = MathIrDocument::new(row(0, vec![group, empty_attach, with_top]));
    assert_manual_exports_parse(
        &document,
        &[
            "group_flattened",
            "attach_as_over_under",
            "attach_corners_approximated",
        ],
        &["group_ignored", "attach_as_notation"],
    );

    // Geometry, fences, grids, delimiters, accents and fallbacks.
    let mut fenced = node(
        1,
        NodeKind::Fenced {
            left: IrDelimiterSpec::new(Some('(')),
            body: Box::new(row(2, vec![identifier(3, "x")])),
            right: IrDelimiterSpec::new(Some(')')),
            middle: vec![IrFencedMiddle {
                delimiter: IrDelimiterSpec::new(None),
                body: Box::new(row(4, vec![identifier(5, "y")])),
            }],
        },
    );
    fenced.presentation.delimiter_size = Some(IrDelimiterSize::Fixed(2.0));

    let mut fraction = node(
        6,
        NodeKind::Fraction {
            numerator: Box::new(row(7, vec![identifier(8, "a")])),
            denominator: Box::new(row(9, vec![identifier(10, "b")])),
        },
    );
    fraction.presentation.bar = Some(false);
    fraction.presentation.thickness = Some(0.2);
    fraction.presentation.align = Some(Alignment::Left);

    let mut grid = node(
        11,
        NodeKind::Grid {
            kind: IrGridKind::Cases { display: false },
            columns: vec![Alignment::Left],
            rows: vec![vec![row(12, vec![identifier(13, "x")])]],
            augment: Some(1),
        },
    );
    grid.presentation.reverse = Some(true);
    grid.presentation.row_gap = Some(0.5);
    grid.presentation.column_gap = Some(0.5);

    let mut delimiter = node(
        14,
        NodeKind::Delimiter {
            glyph: '(',
            role: MathRole::Opening,
        },
    );
    delimiter.presentation.size = Some(2.5);
    delimiter.presentation.horizontal = Some(true);

    let space = node(15, NodeKind::Space { em: 0.123 });

    let accent = node(
        16,
        NodeKind::Accent {
            base: Box::new(identifier(17, "v")),
            accent: AccentSpec::Below('x'),
        },
    );

    let brace = node(
        18,
        NodeKind::Brace {
            body: Box::new(identifier(19, "z")),
            annotation: Some(Box::new(row(20, vec![identifier(21, "n")]))),
            over: true,
        },
    );

    let mut strike = node(
        22,
        NodeKind::Strike {
            body: Box::new(identifier(23, "s")),
            kind: mathwright_ir::StrikeKind::Single,
        },
    );
    strike.presentation.length_percent = Some(10.0);
    strike.presentation.angle = Some(45.0);

    let mut frame = node(
        24,
        NodeKind::Frame {
            body: Box::new(identifier(25, "f")),
            background: Some(IrColor::rgb(255, 255, 0)),
            padding: Some(0.5),
            border: true,
        },
    );
    frame.presentation.color = None;

    let arrow = node(
        26,
        NodeKind::StretchyArrow {
            symbol: '⇝',
            above: Box::new(row(27, vec![identifier(28, "a")])),
            below: None,
        },
    );
    let role = node(
        29,
        NodeKind::RoleOverride {
            role: MathRole::Fence,
            body: Box::new(row(30, vec![identifier(31, "r")])),
        },
    );
    let middle = node(32, NodeKind::Middle { glyph: '|' });
    let odd_identifier = node(
        33,
        NodeKind::Identifier {
            text: "ab".to_string(),
            variant: MathVariant::Script,
            role: MathRole::Binary,
        },
    );
    let odd_number = node(
        34,
        NodeKind::Number {
            text: "1.5".to_string(),
            variant: MathVariant::Bold,
            role: MathRole::Binary,
        },
    );
    let odd_operator = node(
        35,
        NodeKind::Operator {
            symbol: "==".to_string(),
            variant: MathVariant::Normal,
            role: MathRole::Relation,
        },
    );
    let document = MathIrDocument::new(row(
        0,
        vec![
            fenced,
            fraction,
            grid,
            delimiter,
            space,
            accent,
            brace,
            strike,
            frame,
            arrow,
            role,
            middle,
            odd_identifier,
            odd_number,
            odd_operator,
        ],
    ));
    assert_manual_exports_parse(
        &document,
        &[
            "fenced_delimiter_size_ignored",
            "middle_delimiter_dropped",
            "fraction_align_dropped",
            "fraction_bar_approx",
            "grid_augment_ignored",
            "grid_gap_ignored",
            "cases_reverse_ignored",
            "grid_columns_ignored",
            "delimiter_horizontal_ignored",
            "delimiter_size_approx",
            "space_approx",
            "accent_below_approx",
            "brace_annotation_as_script",
            "strike_geometry_ignored",
            "frame_split",
            "stretchy_arrow_approx",
            "role_fence_approx",
            "variant_approx",
            "identifier_split",
            "role_wrapped",
            "number_split",
            "operator_split",
        ],
        &[
            "fenced_delimiter_size_ignored",
            "fenced_middle_as_operator",
            "middle_delimiter_dropped",
            "fraction_bar_ignored",
            "fraction_layout_ignored",
            "grid_columns_ignored",
            "grid_augment_ignored",
            "grid_gap_ignored",
            "grid_reverse_ignored",
            "grid_kind_approx",
            "delimiter_as_operator",
            "delimiter_size_ignored",
            "space_ignored",
            "accent_as_notation",
            "brace_as_notation",
            "strike_as_notation",
            "frame_ignored",
            "stretchy_arrow_as_script",
            "role_override_ignored",
            "identifier_split",
            "identifier_variant_ignored",
            "number_split",
            "operator_split",
        ],
    );
}

#[test]
fn tex_and_unicode_math_export_handle_literal_text_escapes() {
    let parsed = parse_tex(r"\text{100\% \{a\} \& \_ \# \$ \\}", false);
    let tex = to_tex_document(&parsed.document, &TextExportOptions::default());
    assert!(tex.losses.is_empty());
    let reparsed = parse_tex(&tex.text, false);
    assert_eq!(
        normalized_expression(&parsed.document),
        normalized_expression(&reparsed.document)
    );
    let us = to_unicode_math_document(&parsed.document, &TextExportOptions::default());
    assert!(us.losses.iter().any(|loss| loss.code == "text_flattened"));
    let reparsed_us = parse_format(&us.text, InputFormat::UnicodeMath, false);
    reparsed_us.document.validate().unwrap();
}

#[test]
fn text_export_is_deterministic_and_reparseable_on_stepwise_property_inputs() {
    use proptest::prelude::*;
    const TOKENS: &[&str] = &[
        "a",
        "x_1",
        "2",
        "+",
        "-",
        "=",
        r"\frac{1}{2}",
        r"\sqrt{x}",
        r"\sum_{i=1}^{n}",
        r"\left(",
        r"\right)",
        r"\middle|",
        r"\alpha",
        r"\hat{x}",
        r"\text{hi}",
        r"\begin{pmatrix}",
        r"\end{pmatrix}",
        "&",
        r"\\",
        r"\color{red}",
        r"\mathbb{R}",
        r"\pmod{n}",
        "{}",
        "^",
        "_",
    ];
    let config = ProptestConfig {
        cases: 128,
        ..ProptestConfig::default()
    };
    proptest!(config, |(tokens in prop::collection::vec(prop::sample::select(TOKENS), 1..12))| {
        let tex = tokens.join(" ");
        let Ok(parsed) = mathwright_core::parse_input_text(
            &tex,
            InputFormat::Tex,
            ParseOptions::default(),
            &Limits::default(),
        ) else {
            return Ok(());
        };
        let first = to_tex_document(&parsed.document, &TextExportOptions::default());
        let second = to_tex_document(&parsed.document, &TextExportOptions::default());
        prop_assert_eq!(&first, &second);
        let reparsed = mathwright_core::parse_input_text(
            &first.text,
            InputFormat::Tex,
            ParseOptions::default(),
            &Limits::default(),
        )
        .expect("TeX text export must parse with the TeX frontend");
        reparsed.document.validate().unwrap();
        let us = to_unicode_math_document(&parsed.document, &TextExportOptions::default());
        let us_again = to_unicode_math_document(&parsed.document, &TextExportOptions::default());
        prop_assert_eq!(&us, &us_again);
        let us_reparsed = mathwright_core::parse_input_text(
            &us.text,
            InputFormat::UnicodeMath,
            ParseOptions::default(),
            &Limits::default(),
        )
        .expect("UnicodeMath text export must parse with the UnicodeMath frontend");
        us_reparsed.document.validate().unwrap();
    });
}

#[test]
fn text_export_never_panics_on_arbitrary_unicode_ir_text() {
    use proptest::prelude::*;
    let config = ProptestConfig {
        cases: 256,
        ..ProptestConfig::default()
    };
    proptest!(config, |(text in ".{0,24}")| {
        let Ok(parsed) = mathwright_core::parse_input_text(
            &text,
            InputFormat::Tex,
            ParseOptions::default(),
            &Limits::default(),
        ) else {
            return Ok(());
        };
        let tex = to_tex_document(&parsed.document, &TextExportOptions::default());
        assert!(mathwright_core::parse_input_text(
            &tex.text,
            InputFormat::Tex,
            ParseOptions::default(),
            &Limits::default(),
        )
        .is_ok());
        let us = to_unicode_math_document(&parsed.document, &TextExportOptions::default());
        assert!(mathwright_core::parse_input_text(
            &us.text,
            InputFormat::UnicodeMath,
            ParseOptions::default(),
            &Limits::default(),
        )
        .is_ok());
    });
}

#[test]
fn non_tex_exports_report_losses_whenever_reparse_changes_ir() {
    let cases: &[(InputFormat, &str)] = &[
        (
            InputFormat::TypstMath,
            "attach(x, t: a, b: c, tl: 1, tr: 2) + cancel(x, cross: #true) + a mid(|) b + overbracket(a + b) + mat(augment: #1, gap: #0.5em, 1, 2) + #text(fill: #2563eb, x^2)",
        ),
        (InputFormat::TypstMath, "a mid(|) b"),
        (InputFormat::TypstMath, "cases(reverse: #true, a, b)"),
        (
            InputFormat::MathMl,
            "<math><mi mathvariant=\"script\">A</mi><mo>+</mo><mspace width=\"0.25em\"/></math>",
        ),
        (InputFormat::UnicodeMath, "x <= 1"),
        (InputFormat::UnicodeMath, "{a+b}/c"),
        (InputFormat::UnicodeMath, "■(a&b@c&d)"),
        (
            InputFormat::Omml,
            "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:bar><m:barPr><m:pos m:val=\"bot\"/></m:barPr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:bar></m:oMath>",
        ),
    ];
    for (format, input) in cases {
        let parsed = parse_format(input, *format, false);
        let tex = to_tex_document(&parsed.document, &TextExportOptions::default());
        let reparsed_tex = parse_tex(&tex.text, false);
        reparsed_tex.document.validate().unwrap();
        if normalized_expression(&parsed.document) != normalized_expression(&reparsed_tex.document)
        {
            assert!(
                !tex.losses.is_empty(),
                "{format} TeX export changed IR without loss for {input:?}: text={:?}",
                tex.text
            );
        }
        let us = to_unicode_math_document(&parsed.document, &TextExportOptions::default());
        let reparsed_us = parse_format(&us.text, InputFormat::UnicodeMath, false);
        reparsed_us.document.validate().unwrap();
        if normalized_expression(&parsed.document) != normalized_expression(&reparsed_us.document) {
            assert!(
                !us.losses.is_empty(),
                "{format} UnicodeMath export changed IR without loss for {input:?}: text={:?}",
                us.text
            );
        }
    }
}

#[test]
fn added_tex_symbols_round_trip_to_expected_commands() {
    let engine = engine_with_lm();
    for (input, expected) in [
        (r"\models", r"\models"),
        (r"\vdash", r"\vdash"),
        (r"\aleph", r"\aleph"),
        (r"\top", r"\top"),
        (r"\bot", r"\bot"),
        (r"\triangle", r"\triangle"),
    ] {
        let exported = assert_tex_round_trip(&engine, input, false);
        assert_eq!(exported, expected, "{input}");
    }
}

#[test]
fn additional_tex_symbols_round_trip_through_ir_and_scene() {
    let engine = engine_with_lm();
    for tex in [
        r"\prec",
        r"\lhd",
        r"\trianglelefteq",
        r"\bigodot",
        r"\oiint",
        r"\preccurlyeq",
        r"\nparallel",
        r"\longmapsto",
    ] {
        let exported = assert_tex_round_trip(&engine, tex, false);
        assert!(!exported.is_empty(), "{tex}");
    }
    for tex in [r"A \unlhd B", r"A \cdotp B", r"A \ldotp B", r"A \And B"] {
        let exported = assert_tex_round_trip(&engine, tex, false);
        assert!(!exported.is_empty(), "{tex}");
    }
}

#[test]
fn tex_export_uses_side_aware_bars_and_ascii_relations() {
    let engine = engine_with_lm();
    for (input, expected) in [
        (r"|f^{-1}(y)| > 1", r"\lvert f^{-1} ( y ) \rvert > 1"),
        (r"|x|", r"\lvert x \rvert"),
        (r"|A \cup B|", r"\lvert A \cup B \rvert"),
        (r"\lvert x \rvert", r"\lvert x \rvert"),
        (r"a < b", r"a < b"),
        (r"|a|+|b|", r"\lvert a \rvert + \lvert b \rvert"),
        (r"|x^{|y|}|", r"\lvert x^{\lvert y \rvert} \rvert"),
        (r"(a | b)^*", r"( a | b )^*"),
        (r"a | b", r"a | b"),
        (r"a | b | c", r"a | b | c"),
        (r"a \mid b", r"a \mid b"),
        (r"a + |x|", r"a + \lvert x \rvert"),
    ] {
        let exported = assert_tex_round_trip(&engine, input, false);
        assert_eq!(exported, expected, "{input}");
    }
}

#[test]
fn text_commands_export_with_canonical_command_names() {
    let engine = engine_with_lm();
    for (tex, expected) in [
        (r"\dag", r"\dag"),
        (r"\S", r"\S"),
        (r"\ae", r"\ae"),
        (r"\copyright", r"\copyright"),
        (r"\text{†}", r"\dag"),
    ] {
        let exported = assert_tex_round_trip(&engine, tex, false);
        assert_eq!(exported, expected, "{tex}");
    }
}

#[test]
fn operator_large_glyphs_and_standalone_middle_report_losses() {
    let integral = node(
        1,
        NodeKind::Operator {
            symbol: "∫".to_string(),
            variant: MathVariant::Normal,
            role: MathRole::Operator,
        },
    );
    let middle = node(2, NodeKind::Middle { glyph: '|' });
    let identifier = identifier(3, "x");
    let document = MathIrDocument::new(row(0, vec![identifier, middle, integral]));

    let tex = to_tex_document(&document, &TextExportOptions::default());
    assert!(
        tex.losses
            .iter()
            .any(|loss| loss.code == "delimiter_as_operator")
    );
    assert!(
        tex.losses
            .iter()
            .any(|loss| loss.code == "large_operator_as_operator")
    );
    let reparsed_tex = parse_tex(&tex.text, false);
    reparsed_tex.document.validate().unwrap();

    let us = to_unicode_math_document(&document, &TextExportOptions::default());
    assert!(
        us.losses
            .iter()
            .any(|loss| loss.code == "large_operator_as_operator")
    );
    let reparsed_us = parse_format(&us.text, InputFormat::UnicodeMath, false);
    reparsed_us.document.validate().unwrap();
}
