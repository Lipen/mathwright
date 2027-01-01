//! OMML export tests for canonical Math IR.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use mathwright_core::{
    Engine, InputFormat, Limits, MathIrDocument, NodeKind, ParseOptions, TextExportFormat,
    TextExportOptions, parse_input_text, to_omml_document,
};
use mathwright_font::FontData;
use mathwright_scene::{SceneFormat, serialize};

fn parse_tex(tex: &str, display: bool) -> mathwright_core::ParsedInput {
    parse_input_text(
        tex,
        InputFormat::Tex,
        ParseOptions { display },
        &Limits::default(),
    )
    .unwrap_or_else(|error| panic!("TeX parse failed for {tex:?}: {error}"))
}

fn parse_omml(text: &str) -> mathwright_core::ParsedInput {
    parse_input_text(
        text,
        InputFormat::Omml,
        ParseOptions { display: false },
        &Limits::default(),
    )
    .unwrap_or_else(|error| panic!("OMML parse failed for {text:?}: {error}"))
}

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

fn scene_bytes(engine: &Engine, document: &MathIrDocument, display: bool) -> Vec<u8> {
    let output = engine
        .layout_ir(document, mathwright_core::LayoutOptions { display })
        .unwrap_or_else(|error| panic!("layout failed: {error}"));
    serialize(&output.scene, SceneFormat::Postcard).unwrap()
}

fn loss_codes(export: &mathwright_core::TextExport) -> Vec<&str> {
    export
        .losses
        .iter()
        .map(|loss| loss.code.as_str())
        .collect()
}

#[test]
fn omml_export_emits_single_line_fragment_and_wrappers() {
    let parsed = parse_tex(r"\frac{a+b}{c}", false);
    let export = to_omml_document(&parsed.document, &TextExportOptions::default());
    assert_eq!(export.format, TextExportFormat::Omml);
    assert_eq!(
        TextExportFormat::parse("omml"),
        Some(TextExportFormat::Omml)
    );
    assert!(export.losses.is_empty(), "{:?}", export.losses);
    assert!(!export.text.contains('\n'), "{}", export.text);
    assert!(export.text.starts_with(
        "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\""
    ));
    assert!(export.text.ends_with("</m:oMath>"));
    assert!(export.text.contains("<m:f>"));
    assert!(export.text.contains("<m:num>"));
    assert!(export.text.contains("<m:den>"));
    assert!(export.text.contains("<m:t>a</m:t>"));
    assert!(export.text.contains("<m:t>+</m:t>"));
    assert!(export.text.contains("<m:t>b</m:t>"));
    assert!(export.text.contains("<m:t>c</m:t>"));
    let reparsed = parse_omml(&export.text);
    assert!(
        reparsed.diagnostics.is_empty(),
        "{:?}",
        reparsed.diagnostics
    );

    let display_from_options =
        to_omml_document(&parsed.document, &TextExportOptions { display: true });
    assert!(display_from_options.text.starts_with("<m:oMathPara "));
    assert!(display_from_options.text.contains("><m:oMath>"));
    assert!(
        display_from_options
            .text
            .ends_with("</m:oMath></m:oMathPara>")
    );
    let reparsed_display = parse_omml(&display_from_options.text);
    assert!(reparsed_display.document.metadata.display);

    let display_parsed = parse_tex("x", true);
    let export_from_metadata =
        to_omml_document(&display_parsed.document, &TextExportOptions::default());
    assert!(export_from_metadata.text.starts_with("<m:oMathPara "));
}

#[test]
fn omml_export_is_deterministic_and_preserves_supported_scenes() {
    let engine = engine_with_lm();
    let formulas = [
        r"\frac{a+b}{c} + \sqrt[3]{x} + x_i^2 + \operatorname{foo}(x)",
        r"\sum_{i=1}^{n} i^2 + \lim_{x \to 0} \frac{1}{x}",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\overbrace{a+b} + \underbrace{c+d}",
        r"\hat{x} + \vec{v} + \overline{y}",
        r"\sqrt{x^2 + 1}",
        r"\phantom{x} + \hphantom{y} + \vphantom{z}",
        r"\boxed{x} + \fbox{y}",
    ];
    for tex in formulas {
        let parsed = parse_tex(tex, false);
        let first = to_omml_document(&parsed.document, &TextExportOptions::default());
        let second = to_omml_document(&parsed.document, &TextExportOptions::default());
        assert_eq!(
            first, second,
            "OMML export must be deterministic for {tex:?}"
        );
        assert!(!first.text.contains('\n'), "{tex:?} -> {}", first.text);
        let reparsed = parse_omml(&first.text);
        assert_eq!(
            scene_bytes(&engine, &parsed.document, false),
            scene_bytes(&engine, &reparsed.document, false),
            "scene changed for {tex:?}: losses={:?}, omml={}",
            first.losses,
            first.text
        );
    }

    let styled = parse_tex(r"\mathbf{Ab} + \mathrm{abc} + \mathbb{R}", false);
    let export = to_omml_document(&styled.document, &TextExportOptions::default());
    assert!(export.losses.is_empty(), "{:?}", export.losses);
    let reparsed = parse_omml(&export.text);
    let original_scene = engine
        .layout_ir(&styled.document, mathwright_core::LayoutOptions::default())
        .unwrap()
        .scene;
    let reimported_scene = engine
        .layout_ir(
            &reparsed.document,
            mathwright_core::LayoutOptions::default(),
        )
        .unwrap()
        .scene;
    assert!((original_scene.width - reimported_scene.width).abs() < 1e-12);
    assert!((original_scene.ascent - reimported_scene.ascent).abs() < 1e-12);
    assert!((original_scene.descent - reimported_scene.descent).abs() < 1e-12);
}

#[test]
fn omml_export_reports_explicit_losses_for_approximations() {
    let cases = [
        (r"\overline{x}", false),
        (r"\bar{x}", true),
        (r"\underbrace{a+b}", false),
        (r"\overrightarrow{AB}", true),
        (r"\cancel{x}", true),
        (r"\smash{x}", true),
        (r"\mathrlap{x}", true),
        (r"\quad", true),
        (r"\left( a \middle| b \right)", true),
        (r"\displaystyle \frac{a}{b}", true),
        (r"\genfrac{[}{]}{0pt}{}{a}{b}", true),
        (r"\textcolor{red}{x}", false),
        (r"\colorbox{blue}{x}", true),
    ];
    for (tex, expected_loss) in cases {
        let parsed = parse_tex(tex, false);
        let export = to_omml_document(&parsed.document, &TextExportOptions::default());
        assert_eq!(
            export.losses.is_empty(),
            !expected_loss,
            "{tex:?} losses={:?} omml={}",
            export.losses,
            export.text
        );
        assert!(parse_omml(&export.text).document.validate().is_ok());
    }
    let with_codes = [
        (r"\bar{x}", "accent_approx"),
        (r"\cancel{x}", "strike_ignored"),
        (r"\smash{x}", "smash_ignored"),
        (r"\mathrlap{x}", "lap_ignored"),
        (r"\quad", "space_approx"),
        (r"\left( a \middle| b \right)", "middle_delimiter_approx"),
        (r"\displaystyle \frac{a}{b}", "size_mode_ignored"),
        (r"\genfrac{[}{]}{0pt}{}{a}{b}", "thickness_hint_ignored"),
        (r"\colorbox{blue}{x}", "frame_style_ignored"),
    ];
    for (tex, expected_code) in with_codes {
        let parsed = parse_tex(tex, false);
        let export = to_omml_document(&parsed.document, &TextExportOptions::default());
        assert!(
            export.losses.iter().any(|loss| loss.code == expected_code),
            "{tex:?} missing {expected_code}: {:?}",
            export.losses
        );
    }
}

#[test]
fn omml_export_covers_grids_scripts_accents_and_text() {
    let matrix = parse_tex(r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}", false);
    let export = to_omml_document(&matrix.document, &TextExportOptions::default());
    assert!(export.text.contains("<m:m>"));
    assert!(export.text.contains("<m:mr>"));
    assert!(export.text.contains("<m:begChr m:val=\"(\"/>"));
    assert!(export.text.contains("<m:endChr m:val=\")\"/>"));

    let cases = parse_tex(
        r"\begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases}",
        false,
    );
    let export = to_omml_document(&cases.document, &TextExportOptions::default());
    assert!(export.text.contains("<m:begChr m:val=\"{\"/>"));
    assert!(loss_codes(&export).contains(&"grid_kind_approx"));

    let sum = parse_tex(r"\sum_{i=1}^{n} i", false);
    let export = to_omml_document(&sum.document, &TextExportOptions::default());
    assert!(export.text.contains("<m:nary>"));
    assert!(export.text.contains("<m:chr m:val=\"∑\"/>"));
    assert!(!export.text.contains("<m:limLoc"), "{}", export.text);

    let integral = parse_tex(r"\int_0^1 x", false);
    let export = to_omml_document(&integral.document, &TextExportOptions::default());
    assert!(export.text.contains("<m:nary>"));
    assert!(export.text.contains("<m:limLoc m:val=\"subSup\"/>"));
    assert!(loss_codes(&export).contains(&"limits_mode_approx"));

    let forced = parse_tex(r"\int\limits_0^1 x", false);
    let export = to_omml_document(&forced.document, &TextExportOptions::default());
    assert!(export.text.contains("<m:limLoc m:val=\"undOvr\"/>"));
    assert!(export.text.contains("<m:limUpp") || export.text.contains("<m:nary"));

    let text = parse_tex(r"\text{a < b & c}", false);
    let export = to_omml_document(&text.document, &TextExportOptions::default());
    assert!(export.text.contains("xml:space=\"preserve\""));
    assert!(export.text.contains("a &lt; b &amp; c"));
    assert!(parse_omml(&export.text).document.validate().is_ok());

    let colored = parse_tex(r"\textcolor{red}{x}", false);
    let export = to_omml_document(&colored.document, &TextExportOptions::default());
    assert!(export.text.contains("<w:rPr>"));
    assert!(export.text.contains("<w:color w:val=\"FF0000\"/>"));
    let reparsed = parse_omml(&export.text);
    assert!(
        reparsed
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "dropped_document_hint")
    );

    let hat = parse_tex(r"\hat{x} + \vec{v} + \overline{x}", false);
    let export = to_omml_document(&hat.document, &TextExportOptions::default());
    assert!(export.losses.is_empty(), "{:?}", export.losses);
    assert!(export.text.contains("<m:acc>"));
    assert!(export.text.contains("<m:bar>"));
}

#[test]
fn omml_export_reimports_the_whole_tex_corpus_under_default_limits() {
    let directory: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "tests", "corpus"]
        .iter()
        .collect();
    let mut count = 0usize;
    for entry in std::fs::read_dir(&directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("tex") {
            continue;
        }
        let (tex, display) = load_corpus_formula(&path);
        let parsed = parse_tex(&tex, display);
        let export = to_omml_document(&parsed.document, &TextExportOptions { display });
        assert_eq!(export.format, TextExportFormat::Omml);
        assert!(!export.text.contains('\n'), "{}", path.display());
        let reparsed = parse_input_text(
            &export.text,
            InputFormat::Omml,
            ParseOptions { display: false },
            &Limits::default(),
        )
        .unwrap_or_else(|error| {
            panic!(
                "OMML reimport failed for {} ({} bytes, losses={:?}): {error}\n{}",
                path.display(),
                export.text.len(),
                export.losses,
                export.text
            )
        });
        assert!(
            reparsed.document.validate().is_ok(),
            "invalid IR for {}: {:?}",
            path.display(),
            reparsed.diagnostics
        );
        count += 1;
    }
    assert!(count >= 200, "expected the full corpus, got {count}");
}

#[test]
fn omml_export_handles_manual_ir_nodes_and_approximations() {
    let mut document = parse_tex(r"\frac{a}{b}", false).document;
    let expression = &mut document.expression;
    let NodeKind::Row { children } = &mut expression.kind else {
        panic!("expected row root");
    };
    let fraction = children.first_mut().unwrap();
    if let NodeKind::Fraction { denominator, .. } = &mut fraction.kind {
        denominator.presentation.color = Some(mathwright_core::IrColor::rgba(1, 2, 3, 128));
    } else {
        panic!("expected fraction");
    }
    let export = to_omml_document(&document, &TextExportOptions::default());
    assert!(loss_codes(&export).contains(&"color_alpha_ignored"));
    assert!(export.text.contains("<w:color w:val=\"010203\"/>"));
    assert!(parse_omml(&export.text).document.validate().is_ok());

    let mut document = parse_tex("x", false).document;
    document.expression.presentation.size = Some(1.5);
    let export = to_omml_document(&document, &TextExportOptions::default());
    assert!(loss_codes(&export).contains(&"size_hint_ignored"));

    let mut document = parse_tex("x", false).document;
    document.expression.presentation.break_before = Some(mathwright_ir::BreakHint::Forbidden);
    let export = to_omml_document(&document, &TextExportOptions::default());
    assert!(loss_codes(&export).contains(&"break_hint_ignored"));

    let mut document = parse_tex("x", false).document;
    document
        .expression
        .extensions
        .insert("custom".to_string(), serde_json::Value::Bool(true));
    let export = to_omml_document(&document, &TextExportOptions::default());
    assert!(loss_codes(&export).contains(&"extensions_ignored"));
}

#[test]
fn omml_export_handles_typst_extended_nodes_and_sanitizes_text() {
    let formula = r#"attach(x, t: a, b: c, tl: 1, tr: 2) + cancel(y, cross: #true) + accent(z, hat, size: #200%) + stretch("(", size: #200%) + a mid(|) b + overbracket(a + b) + mat(augment: #1, gap: #0.5em, 1, 2; 3, 4) + #text(fill: #2563eb, x^2)"#;
    let parsed = parse_input_text(
        formula,
        InputFormat::TypstMath,
        ParseOptions::default(),
        &Limits::default(),
    )
    .unwrap_or_else(|error| panic!("Typst math parse failed: {error}"));
    let export = to_omml_document(&parsed.document, &TextExportOptions::default());
    let codes = loss_codes(&export);
    assert!(codes.contains(&"attach_approx"), "{codes:?}");
    assert!(codes.contains(&"strike_ignored"), "{codes:?}");
    assert!(codes.contains(&"accent_scale_ignored"), "{codes:?}");
    assert!(codes.contains(&"grid_augment_ignored"), "{codes:?}");
    assert!(codes.contains(&"grid_gap_ignored"), "{codes:?}");
    assert!(export.text.contains("<m:sPre>"), "{}", export.text);
    assert!(
        export.text.contains("<w:color w:val=\"2563EB\"/>"),
        "{}",
        export.text
    );
    let reparsed = parse_omml(&export.text);
    assert!(reparsed.document.validate().is_ok());

    let text_document = MathIrDocument::new(mathwright_core::IrNode::new(
        0,
        NodeKind::Text {
            text: "a\u{1}b".to_string(),
        },
    ));
    let export = to_omml_document(&text_document, &TextExportOptions::default());
    assert!(loss_codes(&export).contains(&"invalid_char_replaced"));
    assert!(!export.text.contains('\u{1}'));
    assert!(export.text.contains('\u{FFFD}'));
    assert!(parse_omml(&export.text).document.validate().is_ok());

    let empty_text = MathIrDocument::new(mathwright_core::IrNode::new(
        0,
        NodeKind::Text {
            text: String::new(),
        },
    ));
    let export = to_omml_document(&empty_text, &TextExportOptions::default());
    assert!(loss_codes(&export).contains(&"empty_text_ignored"));
    assert!(parse_omml(&export.text).document.validate().is_ok());

    let weird_identifier = MathIrDocument::new(mathwright_core::IrNode::new(
        0,
        NodeKind::Identifier {
            text: "a b".to_string(),
            variant: mathwright_core::MathVariant::Italic,
            role: mathwright_core::MathRole::Ordinary,
        },
    ));
    let export = to_omml_document(&weird_identifier, &TextExportOptions::default());
    assert!(loss_codes(&export).contains(&"literal_as_text"));
    assert!(export.text.contains("a b"));
    assert!(parse_omml(&export.text).document.validate().is_ok());
}

fn load_corpus_formula(path: &Path) -> (String, bool) {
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
