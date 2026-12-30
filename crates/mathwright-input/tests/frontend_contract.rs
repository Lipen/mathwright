//! Frontend contract, diagnostics, losses and limit tests.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::result_large_err)]

use mathwright_input::{
    AST_JSON_SCHEMA_VERSION, Frontend, InputFormat, InputLimits, LossKind, ParseOptions, frontends,
    parse_auto, parse_with_format,
};
use mathwright_ir::{MathIrDocument, MathVariant, NodeKind};
use proptest::prelude::*;

fn parse(
    format: InputFormat,
    input: &str,
) -> Result<mathwright_input::ParsedInput, mathwright_input::InputError> {
    parse_with_format(
        input.as_bytes(),
        format,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
}

#[test]
fn registry_exposes_seven_explicit_frontends_and_capabilities() {
    let entries = frontends();
    let formats: Vec<InputFormat> = entries.iter().map(|frontend| frontend.format()).collect();
    assert_eq!(
        formats,
        vec![
            InputFormat::Tex,
            InputFormat::AstJson,
            InputFormat::MathMl,
            InputFormat::UnicodeMath,
            InputFormat::TypstMath,
            InputFormat::Omml,
            InputFormat::AsciiMath,
        ]
    );
    for frontend in entries {
        let caps = frontend.capabilities();
        assert_eq!(caps.format, frontend.format());
        assert!(!caps.versions.is_empty());
        assert!(!caps.supported.is_empty());
        assert!(caps.max_input_bytes > 0);
        assert!(caps.max_depth > 0);
    }
    assert_eq!(InputFormat::parse("TeX"), Some(InputFormat::Tex));
    assert_eq!(InputFormat::parse("json"), Some(InputFormat::AstJson));
    assert_eq!(
        InputFormat::parse("typst-math"),
        Some(InputFormat::TypstMath)
    );
    assert_eq!(InputFormat::parse("typst"), Some(InputFormat::TypstMath));
    assert_eq!(InputFormat::parse("omml"), Some(InputFormat::Omml));
    assert_eq!(InputFormat::parse("omml-xml"), Some(InputFormat::Omml));
    assert_eq!(InputFormat::parse("ooxml-math"), Some(InputFormat::Omml));
    assert_eq!(
        InputFormat::parse("asciimath"),
        Some(InputFormat::AsciiMath)
    );
    assert_eq!(
        InputFormat::parse("ascii-math"),
        Some(InputFormat::AsciiMath)
    );
    assert_eq!(
        InputFormat::parse("ascii_math"),
        Some(InputFormat::AsciiMath)
    );
    assert_eq!(InputFormat::parse("MRC"), None);
}

#[test]
fn auto_detection_reports_selected_format_and_rejects_ambiguity() {
    let mathml = parse_auto(
        b"<math><mi>x</mi></math>",
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(mathml.format, InputFormat::MathMl);
    assert_eq!(
        mathml.document.metadata.input_format.as_deref(),
        Some("mathml")
    );

    let tex = parse_auto(
        br"\frac{a}{b}",
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(tex.format, InputFormat::Tex);

    let unicode = parse_auto(
        "√x".as_bytes(),
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(unicode.format, InputFormat::UnicodeMath);

    let ast = parse_auto(
        format!("{{\"input_schema\":\"{AST_JSON_SCHEMA_VERSION}\",\"expression\":{{\"id\":0,\"kind\":{{\"type\":\"row\",\"children\":[]}}}}}}").as_bytes(),
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(ast.format, InputFormat::AstJson);

    let typst_wrapped = parse_auto(
        b"$ x^2 $",
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(typst_wrapped.format, InputFormat::TypstMath);

    let typst_call = parse_auto(
        b"root(3, x)",
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(typst_call.format, InputFormat::TypstMath);

    let omml = parse_auto(
        br#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>"#,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(omml.format, InputFormat::Omml);

    let error = parse_auto(b"x+1", &ParseOptions::default(), &InputLimits::default()).unwrap_err();
    assert_eq!(error.code, "auto_format_ambiguous");
    assert_eq!(error.format, Some(InputFormat::Auto));
    let ascii_error = parse_auto(
        b"(a+b)/c",
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_err();
    assert_eq!(ascii_error.code, "auto_format_ambiguous");
    let attempts = error.details.as_ref().unwrap()["attempts"]
        .as_array()
        .unwrap();
    let formats: Vec<&str> = attempts
        .iter()
        .map(|attempt| attempt["format"].as_str().unwrap())
        .collect();
    assert_eq!(
        formats,
        [
            "ast-json",
            "mathml",
            "omml",
            "tex",
            "typst-math",
            "unicodemath"
        ]
    );

    let precedence = parse_auto(
        b"$ \\frac{a}{b} $",
        &ParseOptions::default(),
        &InputLimits::default(),
    );
    match precedence {
        Ok(parsed) => assert_eq!(parsed.format, InputFormat::Tex),
        Err(error) => assert_eq!(error.format, Some(InputFormat::Tex)),
    }
}

#[test]
fn tex_binomials_are_composed_as_fenced_barless_fractions() {
    let parsed = parse(InputFormat::Tex, r"\binom{n}{k}").unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    let NodeKind::Fenced {
        left, right, body, ..
    } = &children[0].kind
    else {
        panic!("expected fenced binom");
    };
    assert_eq!(left.glyph, Some('('));
    assert_eq!(right.glyph, Some(')'));
    assert!(matches!(&body.kind, NodeKind::Fraction { .. }));
    assert_eq!(body.presentation.bar, Some(false));
    assert_eq!(body.presentation.display, None);

    let parsed = parse(InputFormat::Tex, r"\dbinom{n}{k}").unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    let NodeKind::Fenced { body, .. } = &children[0].kind else {
        panic!("expected fenced display binom");
    };
    assert_eq!(body.presentation.bar, Some(false));
    assert_eq!(body.presentation.display, Some(true));
}

#[test]
fn ast_json_presentation_hints_roundtrip_and_reject_moved_node_fields() {
    use mathwright_ir::{
        Alignment, DelimiterSize, DelimiterSpec, GridKind, IrColor, IrNode, MathRole, MathVariant,
        NodeKind, Presentation, TextStyle,
    };

    let mut next_leaf_id = 100u32;
    let mut leaf = || {
        let id = next_leaf_id;
        next_leaf_id += 1;
        IrNode::new(
            id,
            NodeKind::Row {
                children: Vec::new(),
            },
        )
    };
    let mut fraction = IrNode::new(
        2,
        NodeKind::Fraction {
            numerator: Box::new(IrNode::new(
                3,
                NodeKind::Identifier {
                    text: "n".to_string(),
                    variant: MathVariant::Italic,
                    role: MathRole::Ordinary,
                },
            )),
            denominator: Box::new(IrNode::new(
                4,
                NodeKind::Number {
                    text: "2".to_string(),
                    variant: MathVariant::Normal,
                    role: MathRole::Ordinary,
                },
            )),
        },
    );
    fraction.presentation = Presentation {
        bar: Some(false),
        thickness: Some(0.08),
        display: Some(true),
        align: Some(Alignment::Right),
        ..Presentation::default()
    };
    let mut fenced = IrNode::new(
        5,
        NodeKind::Fenced {
            left: DelimiterSpec::new(Some('(')),
            body: Box::new(fraction),
            right: DelimiterSpec::new(Some(')')),
            middle: Vec::new(),
        },
    );
    fenced.presentation.delimiter_size = Some(DelimiterSize::Relative(1.5));
    let mut grid = IrNode::new(
        6,
        NodeKind::Grid {
            kind: GridKind::Cases { display: false },
            columns: Vec::new(),
            rows: vec![vec![leaf()]],
            augment: None,
        },
    );
    grid.presentation.row_gap = Some(0.5);
    grid.presentation.column_gap = Some(0.75);
    grid.presentation.reverse = Some(true);
    let mut strike = IrNode::new(
        7,
        NodeKind::Strike {
            body: Box::new(leaf()),
            kind: mathwright_ir::StrikeKind::Single,
        },
    );
    strike.presentation.length_percent = Some(120.0);
    strike.presentation.length_em = Some(0.1);
    strike.presentation.inverted = Some(true);
    strike.presentation.cross = Some(true);
    strike.presentation.angle = Some(30.0);
    strike.presentation.stroke_width = Some(0.05);
    strike.presentation.stroke_color = Some(IrColor::rgb(1, 2, 3));
    let mut text = IrNode::new(
        8,
        NodeKind::Text {
            text: "hi".to_string(),
        },
    );
    text.presentation.text_style = Some(TextStyle {
        bold: true,
        italic: true,
        mono: false,
    });
    let mut accent = IrNode::new(
        9,
        NodeKind::Accent {
            base: Box::new(leaf()),
            accent: mathwright_ir::AccentSpec::Overline,
        },
    );
    accent.presentation.accent_scale = Some(1.25);
    let mut delimiter = IrNode::new(
        10,
        NodeKind::Delimiter {
            glyph: '(',
            role: MathRole::Fence,
        },
    );
    delimiter.presentation.size = Some(1.5);
    delimiter.presentation.horizontal = Some(true);

    let expression = IrNode::new(
        0,
        NodeKind::Row {
            children: vec![fenced, grid, strike, text, accent, delimiter],
        },
    );
    let envelope = serde_json::json!({
        "input_schema": AST_JSON_SCHEMA_VERSION,
        "expression": expression,
    });
    let parsed = parse(InputFormat::AstJson, &envelope.to_string()).unwrap();
    assert_eq!(parsed.document.expression, expression);

    for (kind, field, payload) in [
        (
            "fraction",
            "bar",
            r#""numerator":{"id":1,"kind":{"type":"row","children":[]}},"denominator":{"id":2,"kind":{"type":"row","children":[]}},"bar":true"#,
        ),
        (
            "fraction",
            "forced_display",
            r#""numerator":{"id":1,"kind":{"type":"row","children":[]}},"denominator":{"id":2,"kind":{"type":"row","children":[]}},"forced_display":true"#,
        ),
        (
            "grid",
            "reverse",
            r#""kind":{"matrix":{"left":null,"right":null}},"columns":[],"rows":[],"reverse":true"#,
        ),
        (
            "strike",
            "stroke_color",
            r#""body":{"id":1,"kind":{"type":"row","children":[]}},"stroke_color":{"r":1,"g":2,"b":3,"a":255}"#,
        ),
        (
            "delimiter",
            "scale",
            r#""glyph":"(","scale":1.0,"role":"fence""#,
        ),
        (
            "text",
            "style",
            r#""text":"x","style":{"bold":false,"italic":false,"mono":false}"#,
        ),
        (
            "accent",
            "scale",
            r#""base":{"id":1,"kind":{"type":"row","children":[]}},"accent":"overline","scale":1.5"#,
        ),
    ] {
        let input = format!(
            r#"{{"input_schema":"{AST_JSON_SCHEMA_VERSION}","expression":{{"id":0,"kind":{{"type":"{kind}",{payload}}}}}}}"#
        );
        let error = parse(InputFormat::AstJson, &input).unwrap_err();
        assert_eq!(error.code, "ast_json_unknown_field", "{kind}.{field}");
        let expected_path = format!("/expression/kind/{field}");
        assert_eq!(
            error.path.as_deref(),
            Some(expected_path.as_str()),
            "{kind}.{field}"
        );
    }
}

#[test]
fn ast_json_rejects_unknown_fields_and_versions_with_paths() {
    let valid = format!(
        "{{\"input_schema\":\"{AST_JSON_SCHEMA_VERSION}\",\"expression\":{{\"id\":0,\"kind\":{{\"type\":\"row\",\"children\":[]}}}}}}"
    );
    parse(InputFormat::AstJson, &valid).unwrap();

    let error = parse(
        InputFormat::AstJson,
        &format!("{{\"input_schema\":\"{AST_JSON_SCHEMA_VERSION}\",\"extra\":1,\"expression\":{{\"id\":0,\"kind\":{{\"type\":\"row\",\"children\":[]}}}}}}"),
    )
    .unwrap_err();
    assert_eq!(error.code, "ast_json_unknown_field");
    assert_eq!(error.path.as_deref(), Some("/extra"));

    let error = parse(
        InputFormat::AstJson,
        &format!("{{\"input_schema\":\"{AST_JSON_SCHEMA_VERSION}\",\"expression\":{{\"id\":0,\"kind\":{{\"type\":\"row\",\"children\":[],\"bad\":1}}}}}}"),
    )
    .unwrap_err();
    assert_eq!(error.code, "ast_json_unknown_field");
    assert_eq!(error.path.as_deref(), Some("/expression/kind/bad"));

    let error = parse(
        InputFormat::AstJson,
        "{\"input_schema\":\"ast-json/99\",\"expression\":{\"id\":0,\"kind\":{\"type\":\"row\",\"children\":[]}}}",
    )
    .unwrap_err();
    assert_eq!(error.code, "ast_json_unsupported_version");
    assert_eq!(error.path.as_deref(), Some("/input_schema"));

    let error = parse(InputFormat::AstJson, "{not json").unwrap_err();
    assert_eq!(error.code, "ast_json_syntax");
    assert!(error.span.is_some());
}

#[test]
fn mathml_reports_unknown_elements_attributes_and_malformed_xml() {
    let error = parse(InputFormat::MathMl, "<math><foo/></math>").unwrap_err();
    assert_eq!(error.code, "mathml_unknown_element");
    assert_eq!(error.path.as_deref(), Some("/math/foo(0)"));
    assert!(error.span.is_some());

    let error = parse(InputFormat::MathMl, "<math bad=\"1\"><mi>x</mi></math>").unwrap_err();
    assert_eq!(error.code, "mathml_unknown_attribute");
    assert_eq!(error.path.as_deref(), Some("/math/@bad"));

    let error = parse(InputFormat::MathMl, "<math><mrow></math>").unwrap_err();
    assert_eq!(error.code, "mathml_xml");
    assert!(error.span.is_some());

    let error = parse(InputFormat::MathMl, "<math><mo>&bogus;</mo></math>").unwrap_err();
    assert_eq!(error.code, "mathml_unknown_entity");

    let error = parse(InputFormat::MathMl, "<!DOCTYPE math><math/>").unwrap_err();
    assert_eq!(error.code, "mathml_doctype_unsupported");
}

#[test]
fn mathml_preserves_semantics_annotations_and_reports_losses() {
    let parsed = parse(
        InputFormat::MathMl,
        "<math><semantics><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><annotation encoding=\"application/x-tex\">x+1</annotation></semantics></math>",
    )
    .unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected root row");
    };
    let NodeKind::Group { body } = &children[0].kind else {
        panic!("expected semantics group");
    };
    assert!(matches!(body.kind, NodeKind::Row { .. }));
    let annotation = children[0]
        .extensions
        .get("mathml.annotation")
        .and_then(serde_json::Value::as_array)
        .unwrap();
    assert_eq!(annotation[0]["encoding"], "application/x-tex");
    assert_eq!(annotation[0]["text"], "x+1");

    let parsed = parse(
        InputFormat::MathMl,
        "<math><mtable rowalign=\"top\" columnalign=\"left right\"><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr></mtable></math>",
    )
    .unwrap();
    assert!(
        parsed
            .losses
            .iter()
            .any(|loss| loss.kind == LossKind::DroppedAttribute)
    );
    assert!(!parsed.diagnostics.is_empty());

    let parsed = parse(
        InputFormat::MathMl,
        "<math><mfrac linethickness=\"thick\"><mi>a</mi><mi>b</mi></mfrac></math>",
    )
    .unwrap();
    assert!(
        parsed
            .losses
            .iter()
            .any(|loss| loss.kind == LossKind::ApproximatedHint)
    );
}

#[test]
fn unicodemath_reports_ambiguous_and_invalid_inputs() {
    for (input, code) in [
        ("a/b/c", "unicodemath_ambiguous"),
        ("(a+b", "unicodemath_unclosed"),
        ("{a+b", "unicodemath_unclosed"),
        ("\\frac{a}{b}", "unicodemath_unsupported"),
        ("x^", "unicodemath_missing_operand"),
        ("^2", "unicodemath_missing_operand"),
        ("a/", "unicodemath_missing_operand"),
        ("x☃", "unicodemath_unknown_character"),
    ] {
        let error = parse(InputFormat::UnicodeMath, input).unwrap_err();
        assert_eq!(error.code, code, "input {input:?}");
        assert!(error.span.is_some(), "input {input:?}");
        assert_eq!(error.format, Some(InputFormat::UnicodeMath));
    }
}

#[test]
fn unicodemath_normalizes_unicode_scripts_and_ascii_aliases() {
    let parsed = parse(InputFormat::UnicodeMath, "x₁²").unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(children[0].kind, NodeKind::Scripts { .. }));

    let parsed = parse(InputFormat::UnicodeMath, "π Π").unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Identifier { text, variant: MathVariant::Italic, .. } if text == "π"
    ));
    assert!(matches!(
        &children[1].kind,
        NodeKind::Identifier { text, variant: MathVariant::Normal, .. } if text == "Π"
    ));

    let parsed = parse(InputFormat::UnicodeMath, "x <= 1 != 2").unwrap();
    assert_eq!(parsed.losses.len(), 2);
    assert!(
        parsed
            .losses
            .iter()
            .all(|loss| loss.kind == LossKind::ApproximatedHint)
    );
    assert!(
        parsed
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.stage == mathwright_ir::DiagnosticStage::Input)
    );
}

#[test]
fn unicodemath_strips_grouping_fences_around_fraction_operands() {
    let parsed = parse(InputFormat::UnicodeMath, "(a+b)/(c+d)").unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!(
            "expected root row, got {:?}",
            parsed.document.expression.kind
        );
    };
    let Some(fraction) = children
        .iter()
        .find(|child| matches!(child.kind, NodeKind::Fraction { .. }))
    else {
        panic!(
            "expected fraction, got {:?}",
            parsed.document.expression.kind
        );
    };
    let NodeKind::Fraction {
        numerator,
        denominator,
    } = &fraction.kind
    else {
        unreachable!();
    };
    assert!(matches!(numerator.kind, NodeKind::Row { .. }));
    assert!(matches!(denominator.kind, NodeKind::Row { .. }));

    let fenced = parse(InputFormat::UnicodeMath, "(a+b)").unwrap();
    let NodeKind::Row { children } = &fenced.document.expression.kind else {
        panic!(
            "expected root row, got {:?}",
            fenced.document.expression.kind
        );
    };
    assert!(
        children
            .iter()
            .any(|child| matches!(child.kind, NodeKind::Fenced { .. }))
    );
}

#[test]
fn limits_apply_to_all_frontends() {
    let limits = InputLimits {
        max_input_bytes: 4,
        ..InputLimits::default()
    };
    for (format, input) in [
        (InputFormat::Tex, "x+y+z"),
        (InputFormat::AstJson, "{\"input_schema\":\"ast-json/1\"}"),
        (InputFormat::MathMl, "<math><mi>x</mi></math>"),
        (InputFormat::UnicodeMath, "x+y+z"),
        (InputFormat::TypstMath, "x+y+z"),
        (InputFormat::AsciiMath, "(x+y)/z"),
        (
            InputFormat::Omml,
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>"#,
        ),
    ] {
        let error = parse_with_format(input.as_bytes(), format, &ParseOptions::default(), &limits)
            .unwrap_err();
        assert_eq!(error.code, "resource_limit", "{format}");
    }

    let limits = InputLimits {
        max_depth: 3,
        ..InputLimits::default()
    };
    let mathml = format!(
        "<math>{}<mi>x</mi>{}</math>",
        "<mrow>".repeat(8),
        "</mrow>".repeat(8)
    );
    let error = parse_with_format(
        mathml.as_bytes(),
        InputFormat::MathMl,
        &ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");

    let error = parse_with_format(
        "aaaaaaaa".as_bytes(),
        InputFormat::UnicodeMath,
        &ParseOptions::default(),
        &InputLimits {
            max_nodes: 3,
            ..InputLimits::default()
        },
    );
    assert_eq!(error.unwrap_err().code, "resource_limit");
}

proptest! {
    #[test]
    fn arbitrary_bytes_never_panic(data in prop::collection::vec(any::<u8>(), 0..256)) {
        let limits = InputLimits {
            max_input_bytes: 1024,
            max_depth: 16,
            max_recursion_depth: 16,
            max_nodes: 512,
            max_grid_rows: 16,
            max_grid_columns: 16,
            max_source_map_entries: 512,
        };
        for format in InputFormat::all() {
            if let Ok(parsed) = parse_with_format(&data, *format, &ParseOptions::default(), &limits) {
                parsed.document.validate().unwrap();
                for loss in &parsed.losses {
                    if let Some(span) = loss.span {
                        prop_assert!(span.start <= span.end);
                        prop_assert!(span.end <= data.len());
                    }
                }
            }
        }
    }
}

#[test]
fn parsed_documents_roundtrip_json() {
    for (format, input) in [
        (InputFormat::Tex, r"\frac{a}{b}"),
        (
            InputFormat::MathMl,
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
        ),
        (InputFormat::UnicodeMath, "a/b"),
        (InputFormat::TypstMath, "(a+b)/c"),
        (InputFormat::AsciiMath, "(a+b)/c"),
        (
            InputFormat::Omml,
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>"#,
        ),
    ] {
        let parsed = parse(format, input).unwrap();
        let json = parsed.document.to_json().unwrap();
        let decoded = MathIrDocument::from_json(&json).unwrap();
        assert_eq!(decoded, parsed.document, "{format}");
    }
}

#[test]
fn tex_frontend_reports_new_command_errors_with_ranges() {
    let error = parse(InputFormat::Tex, r"\middle|").unwrap_err();
    assert_eq!(error.code, "parse");
    let span = error.span.unwrap();
    assert_eq!(span.start, 0);
    assert_eq!(span.end, 7);

    let error = parse(InputFormat::Tex, r"\left( a \middle| b").unwrap_err();
    assert_eq!(error.code, "parse");
    let span = error.span.unwrap();
    assert!(span.start < span.end);
    assert!(error.message.contains("\\right"), "{}", error.message);

    let error = parse(InputFormat::Tex, r"\genfrac{}{}{abc}{}{a}{b}").unwrap_err();
    assert_eq!(error.code, "invalid_argument");
    let span = error.span.unwrap();
    assert_eq!(span.start, 12);
    assert_eq!(span.end, 17);
    assert_eq!(error.details.unwrap()["argument"], "thickness");

    let error = parse(InputFormat::Tex, r"\genfrac{}{}{1pt}{4}{a}{b}").unwrap_err();
    assert_eq!(error.code, "unsupported");
    let span = error.span.unwrap();
    assert_eq!(span.start, 17);
    assert_eq!(span.end, 20);
    assert_eq!(error.details.unwrap()["argument"], "style");

    let error = parse(InputFormat::Tex, r"\cfrac[x]{a}{b}").unwrap_err();
    assert_eq!(error.code, "parse");
    assert!(error.span.unwrap().start < error.span.unwrap().end);

    let capabilities = mathwright_input::TexFrontend.capabilities();
    for needle in [
        "\\fbox",
        "\\colorbox",
        "\\bcancel",
        "\\xcancel",
        "\\middle",
        "\\boldsymbol",
        "\\cfrac",
        "\\genfrac",
        "\\lang",
        "\\rang",
    ] {
        assert!(
            capabilities
                .supported
                .iter()
                .any(|item| item.contains(needle)),
            "capabilities must mention {needle}: {:?}",
            capabilities.supported
        );
    }
}

#[test]
fn tex_named_delimiters_parse_and_unknown_moustache_stays_unsupported() {
    use mathwright_input::tex::{delimiter_glyph, delimiter_source};

    for (name, glyph, source) in [
        ("lbrack", '[', "["),
        ("rbrack", ']', "]"),
        ("lgroup", '⟮', "\\lgroup"),
        ("rgroup", '⟯', "\\rgroup"),
        ("llbracket", '⟦', "\\llbracket"),
        ("rrbracket", '⟧', "\\rrbracket"),
    ] {
        assert_eq!(delimiter_glyph(name), Some(glyph), "{name}");
        assert_eq!(delimiter_source(glyph), Some(source), "{name}");
    }

    for input in [
        r"\left\lgroup x \right\rgroup",
        r"\left\llbracket x \right\rrbracket",
        r"\bigl\lbrack x \bigr\rbrack",
    ] {
        parse(InputFormat::Tex, input).unwrap();
    }

    let input = r"\left\lmoustache x \right\rmoustache";
    let error = parse(InputFormat::Tex, input).unwrap_err();
    assert_eq!(error.code, "parse", "{input}");
    assert!(
        error.message.contains("unknown delimiter"),
        "{}",
        error.message
    );
}

#[test]
fn tex_delimiters_and_unicode_follow_strict_subset() {
    parse(InputFormat::Tex, r"\left\lang x \middle| y \right\rang").unwrap();
    parse(InputFormat::Tex, r"\neg x").unwrap();
    parse(
        InputFormat::MathMl,
        "<math><mo>⟦</mo><mi>x</mi><mo>⟧</mo></math>",
    )
    .unwrap();

    for input in [r"\left\neg x \right\neg", r"\left⟦ x \right⟧"] {
        let error = parse(InputFormat::Tex, input).unwrap_err();
        assert_eq!(error.code, "parse", "{input}");
        assert!(
            error.message.contains("unknown delimiter"),
            "{input}: {}",
            error.message
        );
        assert!(error.span.is_some(), "{input}");
    }

    let error = parse(InputFormat::Tex, r"\genfrac{\neg}{}{}{}{a}{b}").unwrap_err();
    assert_eq!(error.code, "invalid_argument");
    assert!(
        error
            .message
            .contains("unknown delimiter \\neg in \\genfrac"),
        "{}",
        error.message
    );

    let error = parse(InputFormat::Tex, "y₂ = d²y/dx²").unwrap_err();
    assert_eq!(error.code, "parse");
    assert!(
        error
            .message
            .contains("Unicode input is only supported inside \\text{}"),
        "{}",
        error.message
    );

    parse(InputFormat::Tex, r"\text{y₂ = d²y/dx²}").unwrap();
}

#[test]
fn tex_default_extensions_enable_amsmath_and_mathtools_commands() {
    use mathwright_input::{TEX_INPUT_VERSION, TexExtensions, TexFrontend};
    use mathwright_ir::NodeKind;

    assert_eq!(TEX_INPUT_VERSION, "tex/1");
    let capabilities = TexFrontend.capabilities();
    assert_eq!(capabilities.versions, &["tex/1"]);
    assert!(
        capabilities
            .supported
            .iter()
            .any(|item| item.contains("amsmath")),
        "{:?}",
        capabilities.supported
    );
    assert!(
        capabilities
            .supported
            .iter()
            .any(|item| item.contains("mathtools")),
        "{:?}",
        capabilities.supported
    );

    let parsed = parse(
        InputFormat::Tex,
        r"a \coloneqq b \quad \mathclap{x} \quad \xrightarrow[n\to\infty]{f}",
    )
    .unwrap();
    let mut lap = false;
    let mut arrow = false;
    let mut relation = false;
    parsed
        .document
        .expression
        .visit(&mut |node| match &node.kind {
            NodeKind::Lap { .. } => lap = true,
            NodeKind::StretchyArrow { below: Some(_), .. } => arrow = true,
            NodeKind::Operator { symbol, role, .. }
                if symbol == "≔" && *role == mathwright_ir::MathRole::Relation =>
            {
                relation = true;
            }
            _ => {}
        });
    assert!(lap, "default profile must parse \\mathclap");
    assert!(arrow, "default profile must parse \\xrightarrow");
    assert!(relation, "default profile must parse \\coloneqq");
    let json = parsed.document.to_json().unwrap();
    assert_eq!(
        MathIrDocument::from_json(&json).unwrap(),
        parsed.document,
        "extension nodes must roundtrip AST JSON"
    );

    for input in [
        r"\coloneqq",
        r"\mathclap{x}",
        r"\xrightarrow{x}",
        r"\xleftarrow[a]{b}",
        r"\xleftrightarrow{c}",
    ] {
        let error = TexFrontend::parse_text_with_extensions(
            input,
            &ParseOptions::default(),
            &InputLimits::default(),
            TexExtensions::STRICT,
        )
        .unwrap_err();
        assert_eq!(error.code, "unsupported", "{input}");
    }
    TexFrontend::parse_text_with_extensions(
        r"\mathclap{x}",
        &ParseOptions::default(),
        &InputLimits::default(),
        TexExtensions::DEFAULT,
    )
    .unwrap();
    TexFrontend::parse_text_with_extensions(
        r"\mathclap{x}",
        &ParseOptions::default(),
        &InputLimits::default(),
        TexExtensions::STRICT.union(TexExtensions::MATHTOOLS),
    )
    .unwrap();
    TexFrontend::parse_text_with_extensions(
        r"\xrightarrow{x}",
        &ParseOptions::default(),
        &InputLimits::default(),
        TexExtensions::STRICT.union(TexExtensions::MATHTOOLS),
    )
    .unwrap_err();
}

#[test]
fn mathml_accepts_new_frame_strike_fraction_and_background_forms() {
    let parsed = parse(
        InputFormat::MathMl,
        "<math><menclose notation=\"updiagonalstrike downdiagonalstrike\"><mi>x</mi></menclose></math>",
    )
    .unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Strike {
            kind: mathwright_ir::StrikeKind::Cross,
            ..
        }
    ));
    let legacy = parse(
        InputFormat::MathMl,
        "<math><menclose notation=\"updowndiagonalstrike\"><mi>x</mi></menclose></math>",
    )
    .unwrap();
    let NodeKind::Row { children } = &legacy.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Strike {
            kind: mathwright_ir::StrikeKind::Cross,
            ..
        }
    ));
    for (notation, expected) in [
        ("updiagonalstrike", mathwright_ir::StrikeKind::Reverse),
        ("downdiagonalstrike", mathwright_ir::StrikeKind::Single),
    ] {
        let parsed = parse(
            InputFormat::MathMl,
            &format!("<math><menclose notation=\"{notation}\"><mi>x</mi></menclose></math>"),
        )
        .unwrap();
        let NodeKind::Row { children } = &parsed.document.expression.kind else {
            panic!("expected row");
        };
        assert!(matches!(
            &children[0].kind,
            NodeKind::Strike { kind, .. } if *kind == expected
        ));
    }

    let display = parse(
        InputFormat::MathMl,
        "<math><mfrac displaystyle=\"true\"><mi>a</mi><mi>b</mi></mfrac></math>",
    )
    .unwrap();
    let NodeKind::Row { children } = &display.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(&children[0].kind, NodeKind::Fraction { .. }));
    assert_eq!(children[0].presentation.display, Some(true));

    let scripts = parse(
        InputFormat::MathMl,
        "<math><mmultiscripts><mi>x</mi><mi>br</mi><mi>tr</mi><mprescripts/><mi>bl</mi><mi>tl</mi></mmultiscripts></math>",
    )
    .unwrap();
    let NodeKind::Row { children } = &scripts.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Attach {
            top_left: Some(_),
            bottom_left: Some(_),
            top_right: Some(_),
            bottom_right: Some(_),
            ..
        }
    ));

    let arrow = parse(
        InputFormat::MathMl,
        "<math><mrow><mo fence=\"true\" stretchy=\"true\">(</mo><mi>a</mi><mo stretchy=\"true\">→</mo><mi>b</mi><mo fence=\"true\" stretchy=\"true\">)</mo></mrow></math>",
    )
    .unwrap();
    let NodeKind::Row { children } = &arrow.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Fenced {
            middle,
            ..
        } if middle.is_empty()
    ));

    let parsed = parse(
        InputFormat::MathMl,
        "<math><mstyle mathbackground=\"#ff0000\"><mi>x</mi></mstyle></math>",
    )
    .unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Frame {
            background: Some(color),
            border: false,
            ..
        } if *color == mathwright_ir::IrColor::rgb(0xFF, 0x00, 0x00)
    ));

    let parsed = parse(
        InputFormat::MathMl,
        "<math><mfrac numalign=\"right\" denalign=\"right\"><mi>a</mi><mi>b</mi></mfrac></math>",
    )
    .unwrap();
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert_eq!(
        children[0].presentation.align,
        Some(mathwright_ir::Alignment::Right)
    );
}
