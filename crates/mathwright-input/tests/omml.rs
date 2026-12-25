//! OMML frontend contract, semantics, losses, limits and auto-detection tests.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::result_large_err)]

use mathwright_input::{
    Frontend, InputFormat, InputLimits, OMML_INPUT_VERSION, OMML_NAMESPACE, OmmlFrontend,
    ParseOptions, ParsedInput, parse_auto, parse_with_format,
};
use mathwright_ir::{
    AccentSpec, Alignment, GridKind, LimitsPlacement, MathIrDocument, MathRole, MathVariant,
    NodeKind, PhantomMode,
};

const NS: &str = OMML_NAMESPACE;

fn doc(body: &str) -> String {
    format!("<m:oMath xmlns:m=\"{NS}\">{body}</m:oMath>")
}

fn run(text: &str) -> String {
    format!("<m:r><m:t>{text}</m:t></m:r>")
}

fn parse(input: &str) -> ParsedInput {
    parse_with_format(
        input.as_bytes(),
        InputFormat::Omml,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_or_else(|error| panic!("OMML parse failed for {input}: {error}"))
}

fn parse_error(input: &str) -> mathwright_input::InputError {
    parse_with_format(
        input.as_bytes(),
        InputFormat::Omml,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_err()
}

fn root_node(parsed: &ParsedInput) -> &mathwright_ir::IrNode {
    match &parsed.document.expression.kind {
        NodeKind::Row { children } if children.len() == 1 => &children[0],
        _ => &parsed.document.expression,
    }
}

fn assert_all_spans(input: &str, document: &MathIrDocument) {
    let mut count = 0usize;
    document.expression.visit(&mut |node| {
        let span = node
            .span
            .unwrap_or_else(|| panic!("node {} has no span", node.id));
        assert!(span.start <= span.end, "reversed span on node {}", node.id);
        assert!(
            span.end <= input.len(),
            "span out of bounds on node {}",
            node.id
        );
        count += 1;
    });
    assert!(count > 0);
    assert!(!document.source_map.is_empty());
    document.expression.visit(&mut |node| {
        let span = node.span.unwrap();
        assert!(
            document
                .source_map
                .iter()
                .any(|entry| entry.node_id == node.id && entry.span == span)
        );
    });
}

#[test]
fn omml_capabilities_and_format_aliases() {
    let caps = OmmlFrontend.capabilities();
    assert_eq!(caps.format, InputFormat::Omml);
    assert_eq!(caps.versions, [OMML_INPUT_VERSION]);
    assert_eq!(OMML_INPUT_VERSION, "omml/1");
    assert!(caps.supported.iter().any(|item| item.contains("m:oMath")));
    assert!(caps.supported.iter().any(|item| item.contains("m:nary")));
    assert!(
        caps.supported
            .iter()
            .any(|item| item.contains("no code execution"))
    );
    assert!(!caps.unsupported.is_empty());
    assert!(caps.unknown_attribute_policy.contains("omml_unsupported"));
    assert!(
        caps.unknown_attribute_policy
            .contains("dropped_visual_property")
    );
    assert_eq!(
        caps.loss_codes,
        [
            "dropped_visual_property",
            "approximated_style",
            "dropped_document_hint"
        ]
    );
    assert_eq!(caps.max_input_bytes, InputLimits::default().max_input_bytes);
    assert_eq!(caps.max_depth, InputLimits::default().max_depth);

    for alias in ["omml", "omml-xml", "ooxml-math", "OMML"] {
        assert_eq!(
            InputFormat::parse(alias),
            Some(InputFormat::Omml),
            "{alias}"
        );
    }
    assert_eq!(InputFormat::Omml.as_str(), "omml");
    assert_eq!(InputFormat::Omml.to_string(), "omml");
    assert!(InputFormat::all().contains(&InputFormat::Omml));
}

#[test]
fn omml_lowers_runs_and_text_styles() {
    let input = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- leading comment -->\n<m:oMath xmlns:m=\"{NS}\">\
         <m:r><m:t>x</m:t></m:r>\
         <m:r><m:rPr><m:sty m:val=\"p\"/></m:rPr><m:t>sin</m:t></m:r>\
         <m:r><m:rPr><m:nor/></m:rPr><m:t>if x &lt; 0</m:t></m:r>\
         <m:r><m:rPr><m:lit m:val=\"on\"/></m:rPr><m:t>literal</m:t></m:r>\
         <m:r><m:rPr><m:scr m:val=\"double-struck\"/><m:sty m:val=\"b\"/></m:rPr><m:t>R</m:t></m:r>\
         </m:oMath>"
    );
    let parsed = parse(&input);
    assert_eq!(parsed.format, InputFormat::Omml);
    assert_eq!(
        parsed.document.metadata.input_format.as_deref(),
        Some("omml")
    );
    assert!(!parsed.document.metadata.display);
    assert_all_spans(&input, &parsed.document);
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected root row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Identifier { text, variant: MathVariant::Italic, .. } if text == "x"
    ));
    assert!(matches!(
        &children[1].kind,
        NodeKind::OperatorName { name, .. } if name == "sin"
    ));
    assert!(matches!(
        &children[2].kind,
        NodeKind::Text { text, .. } if text == "if x < 0"
    ));
    assert!(matches!(
        &children[3].kind,
        NodeKind::Text { text, .. } if text == "literal"
    ));
    assert!(matches!(
        &children[4].kind,
        NodeKind::Identifier { text, variant: MathVariant::DoubleStruck, .. } if text == "R"
    ));
    assert!(
        parsed
            .losses
            .iter()
            .any(|loss| loss.code == "approximated_style")
    );
    assert!(parsed.losses.iter().all(|loss| loss.span.is_some()));
}

#[test]
fn omml_fraction_radical_scripts_and_nary_constructs() {
    let fraction = format!(
        "<m:oMath xmlns:m=\"{NS}\">\
         <m:f><m:fPr><m:type m:val=\"noBar\"/></m:fPr><m:num>{}</m:num><m:den>{}</m:den></m:f>\
         </m:oMath>",
        run("a+b"),
        run("c")
    );
    let parsed = parse(&fraction);
    let NodeKind::Fraction {
        numerator,
        denominator,
    } = &root_node(&parsed).kind
    else {
        panic!("expected fraction");
    };
    assert_eq!(root_node(&parsed).presentation.bar, Some(false));
    assert!(matches!(numerator.kind, NodeKind::Row { .. }));
    assert!(matches!(denominator.kind, NodeKind::Row { .. }));

    for (kind, loss) in [("lin", true), ("skw", true), ("bar", false)] {
        let input = format!(
            "<m:oMath xmlns:m=\"{NS}\"><m:f><m:fPr><m:type m:val=\"{kind}\"/></m:fPr>\
             <m:num>{}</m:num><m:den>{}</m:den></m:f></m:oMath>",
            run("a"),
            run("b")
        );
        let parsed = parse(&input);
        assert_eq!(
            parsed
                .losses
                .iter()
                .any(|item| item.code == "dropped_visual_property"),
            loss
        );
    }

    let scripts = format!(
        "<m:oMath xmlns:m=\"{NS}\">\
         <m:sSup><m:e>{}</m:e><m:sup>{}</m:sup></m:sSup>\
         <m:sSub><m:e>{}</m:e><m:sub>{}</m:sub></m:sSub>\
         <m:sSubSup><m:e>{}</m:e><m:sub>{}</m:sub><m:sup>{}</m:sup></m:sSubSup>\
         <m:sPre><m:sPrePr><m:alnScr m:val=\"1\"/></m:sPrePr><m:sub>{}</m:sub><m:sup>{}</m:sup><m:e>{}</m:e></m:sPre>\
         </m:oMath>",
        run("x"),
        run("2"),
        run("y"),
        run("i"),
        run("z"),
        run("k"),
        run("1"),
        run("a"),
        run("b"),
        run("c")
    );
    let parsed = parse(&scripts);
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert_eq!(children.len(), 4);
    for child in children {
        assert!(matches!(
            child.kind,
            NodeKind::Scripts {
                limits: LimitsPlacement::Auto,
                ..
            }
        ));
    }
    let losses: Vec<&str> = parsed
        .losses
        .iter()
        .map(|loss| loss.code.as_str())
        .collect();
    assert!(losses.contains(&"dropped_visual_property"));

    let radical = format!(
        "<m:oMath xmlns:m=\"{NS}\">\
         <m:rad><m:radPr><m:degHide m:val=\"1\"/></m:radPr><m:deg/><m:e>{}</m:e></m:rad>\
         <m:rad><m:deg><m:r><m:t>3</m:t></m:r></m:deg><m:e>{}</m:e></m:rad>\
         </m:oMath>",
        run("x"),
        run("y")
    );
    let parsed = parse(&radical);
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(
        &children[0].kind,
        NodeKind::Radical { degree: None, .. }
    ));
    assert!(matches!(
        &children[1].kind,
        NodeKind::Radical {
            degree: Some(_),
            ..
        }
    ));

    let nary = format!(
        "<m:oMath xmlns:m=\"{NS}\">\
         <m:nary><m:naryPr><m:chr m:val=\"∑\"/><m:limLoc m:val=\"undOvr\"/></m:naryPr>\
         <m:sub>{}</m:sub><m:sup>{}</m:sup><m:e>{}</m:e></m:nary>\
         <m:nary><m:naryPr><m:chr m:val=\"∫\"/><m:limLoc m:val=\"subSup\"/><m:subHide m:val=\"1\"/><m:supHide m:val=\"1\"/></m:naryPr>\
         <m:sub/><m:sup/><m:e/></m:nary>\
         </m:oMath>",
        run("i=1"),
        run("n"),
        run("i")
    );
    let parsed = parse(&nary);
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert_eq!(children.len(), 2);
    let NodeKind::Row { children: first } = &children[0].kind else {
        panic!("expected n-ary row");
    };
    let NodeKind::Scripts {
        base,
        limits,
        subscript,
        superscript,
    } = &first[0].kind
    else {
        panic!("expected n-ary scripts");
    };
    assert_eq!(*limits, LimitsPlacement::Forced);
    assert!(matches!(
        &base.kind,
        NodeKind::LargeOperator {
            symbol: '∑',
            limits_default: true
        }
    ));
    assert!(subscript.is_some() && superscript.is_some());
    let NodeKind::Scripts {
        base,
        subscript,
        superscript,
        limits,
    } = &children[1].kind
    else {
        panic!("expected hidden n-ary scripts");
    };
    assert_eq!(*limits, LimitsPlacement::Suppressed);
    assert!(matches!(
        &base.kind,
        NodeKind::LargeOperator {
            symbol: '∫',
            limits_default: false
        }
    ));
    assert!(subscript.is_none() && superscript.is_none());
}

#[test]
fn omml_delimiters_matrices_and_equation_arrays() {
    let matrix = format!(
        "<m:d><m:dPr><m:begChr m:val=\"[\"/><m:endChr m:val=\"]\"/><m:shp m:val=\"center\"/></m:dPr>\
         <m:e><m:m><m:mPr><m:mcs><m:mc><m:mcPr><m:count m:val=\"2\"/><m:mcJc m:val=\"left\"/></m:mcPr></m:mc></m:mcs></m:mPr>\
         <m:mr><m:e>{}</m:e><m:e>{}</m:e></m:mr><m:mr><m:e>{}</m:e><m:e>{}</m:e></m:mr></m:m></m:e></m:d>",
        run("a"),
        run("b"),
        run("c"),
        run("d")
    );
    let input = format!("<m:oMath xmlns:m=\"{NS}\">{matrix}</m:oMath>");
    let parsed = parse(&input);
    let NodeKind::Grid {
        kind,
        columns,
        rows,
        ..
    } = &root_node(&parsed).kind
    else {
        panic!("expected matrix grid");
    };
    assert_eq!(
        *kind,
        GridKind::Matrix {
            left: Some('['),
            right: Some(']')
        }
    );
    assert_eq!(*columns, vec![Alignment::Left, Alignment::Left]);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.len() == 2));
    assert!(
        parsed
            .losses
            .iter()
            .any(|loss| loss.code == "dropped_visual_property")
    );

    let delimiters = format!(
        "<m:oMath xmlns:m=\"{NS}\">\
         <m:d><m:dPr><m:begChr m:val=\"{{\"/><m:endChr m:val=\"\"/><m:sepChr m:val=\",\"/><m:grow m:val=\"0\"/></m:dPr>\
         <m:e>{}</m:e><m:e>{}</m:e></m:d>\
         </m:oMath>",
        run("a"),
        run("b")
    );
    let parsed = parse(&delimiters);
    let NodeKind::Fenced {
        left, body, right, ..
    } = &root_node(&parsed).kind
    else {
        panic!("expected fenced delimiter");
    };
    assert_eq!(left.glyph, Some('{'));
    assert_eq!(right.glyph, None);
    assert_eq!(
        root_node(&parsed).presentation.delimiter_size,
        Some(mathwright_ir::DelimiterSize::Fixed(1.0))
    );
    assert!(matches!(body.kind, NodeKind::Row { .. }));

    let eq_array = format!(
        "<m:oMath xmlns:m=\"{NS}\"><m:eqArr><m:eqArrPr><m:baseJc m:val=\"center\"/></m:eqArrPr>\
         <m:e>{}</m:e><m:e>{}</m:e></m:eqArr></m:oMath>",
        run("a=b"),
        run("c=d")
    );
    let parsed = parse(&eq_array);
    let NodeKind::Grid { kind, rows, .. } = &root_node(&parsed).kind else {
        panic!("expected eqArr grid");
    };
    assert_eq!(*kind, GridKind::Aligned);
    assert_eq!(rows.len(), 2);
    assert!(
        parsed
            .losses
            .iter()
            .any(|loss| loss.code == "dropped_visual_property")
    );
}

#[test]
fn omml_functions_limits_accents_boxes_and_phantoms() {
    let input = format!(
        "<m:oMath xmlns:m=\"{NS}\">\
         <m:func><m:fName><m:r><m:rPr><m:sty m:val=\"p\"/></m:rPr><m:t>sin</m:t></m:r></m:fName>\
         <m:e>{}</m:e></m:func>\
         <m:limLow><m:e><m:r><m:rPr><m:sty m:val=\"p\"/></m:rPr><m:t>lim</m:t></m:r></m:e><m:lim><m:r><m:t>x→0</m:t></m:r></m:lim></m:limLow>\
         <m:limUpp><m:e><m:r><m:rPr><m:sty m:val=\"p\"/></m:rPr><m:t>max</m:t></m:r></m:e><m:lim>{}</m:lim></m:limUpp>\
         <m:limLow><m:e>{}</m:e><m:lim>{}</m:lim></m:limLow>\
         <m:acc><m:accPr><m:chr m:val=\"→\"/></m:accPr><m:e>{}</m:e></m:acc>\
         <m:bar><m:barPr><m:pos m:val=\"bot\"/></m:barPr><m:e>{}</m:e></m:bar>\
         <m:groupChr><m:groupChrPr><m:chr m:val=\"⏞\"/><m:pos m:val=\"top\"/></m:groupChrPr><m:e>{}</m:e></m:groupChr>\
         <m:groupChr><m:e>{}</m:e></m:groupChr>\
         <m:box><m:boxPr><m:opEmu m:val=\"1\"/></m:boxPr><m:e>{}</m:e></m:box>\
         <m:borderBox><m:borderBoxPr><m:hideTop m:val=\"1\"/></m:borderBoxPr><m:e>{}</m:e></m:borderBox>\
         <m:phant><m:phantPr><m:show m:val=\"0\"/><m:zeroWid m:val=\"1\"/></m:phantPr><m:e>{}</m:e></m:phant>\
         </m:oMath>",
        run("x"),
        run("y"),
        run("x"),
        run("0"),
        run("v"),
        run("z"),
        run("a"),
        run("b"),
        run("c"),
        run("d"),
        run("e")
    );
    let parsed = parse(&input);
    assert_all_spans(&input, &parsed.document);
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(&children[0].kind, NodeKind::Row { .. }));
    let NodeKind::Row {
        children: func_children,
    } = &children[0].kind
    else {
        panic!("expected func row");
    };
    assert!(matches!(&func_children[0].kind, NodeKind::OperatorName { name, .. } if name == "sin"));
    assert!(matches!(
        &children[1].kind,
        NodeKind::Scripts {
            limits: LimitsPlacement::Forced,
            subscript: Some(_),
            superscript: None,
            ..
        }
    ));
    assert!(matches!(
        &children[2].kind,
        NodeKind::Scripts {
            limits: LimitsPlacement::Forced,
            superscript: Some(_),
            subscript: None,
            ..
        }
    ));
    assert!(matches!(&children[3].kind, NodeKind::Under { .. }));
    assert!(matches!(
        &children[4].kind,
        NodeKind::Accent {
            accent: AccentSpec::ArrowAbove,
            ..
        }
    ));
    assert!(matches!(
        &children[5].kind,
        NodeKind::Accent {
            accent: AccentSpec::Underline,
            ..
        }
    ));
    assert!(matches!(
        &children[6].kind,
        NodeKind::Brace { over: true, .. }
    ));
    assert!(matches!(
        &children[7].kind,
        NodeKind::Brace { over: false, .. }
    ));
    assert!(matches!(&children[8].kind, NodeKind::Row { .. }));
    assert!(matches!(&children[9].kind, NodeKind::Frame { .. }));
    assert!(matches!(
        &children[10].kind,
        NodeKind::Phantom {
            mode: mathwright_ir::PhantomMode::Vertical,
            ..
        }
    ));
    let codes: Vec<&str> = parsed
        .losses
        .iter()
        .map(|loss| loss.code.as_str())
        .collect();
    assert!(codes.contains(&"dropped_visual_property"));
    assert!(parsed.losses.iter().all(|loss| loss.span.is_some()));
}

#[test]
fn omml_namespaces_default_prefix_comments_and_spaces() {
    let inputs = [
        format!("<oMath xmlns=\"{NS}\"><r><t>x</t></r></oMath>"),
        format!("<mml:oMath xmlns:mml=\"{NS}\"><mml:r><mml:t>x</mml:t></mml:r></mml:oMath>"),
        format!(
            "<m:oMath xmlns:m=\"{NS}\" xmlns:other=\"urn:other\"><m:r><m:t xml:space=\"preserve\">a b</m:t></m:r></m:oMath>"
        ),
        format!(
            "<?xml version=\"1.0\"?><!-- c --><?pi x?><m:oMath xmlns:m=\"{NS}\"><!-- c -->{}</m:oMath><?pi y?>",
            run("x")
        ),
    ];
    for input in inputs {
        let parsed = parse(&input);
        assert_eq!(parsed.format, InputFormat::Omml);
        assert_all_spans(&input, &parsed.document);
        parsed.document.validate().unwrap();
    }
    let preserved = parse(&format!(
        "<m:oMath xmlns:m=\"{NS}\"><m:r><m:rPr><m:nor/></m:rPr><m:t xml:space=\"preserve\">a  b </m:t></m:r></m:oMath>"
    ));
    let NodeKind::Row { children } = &preserved.document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(&children[0].kind, NodeKind::Text { text, .. } if text == "a  b "));

    let para = format!(
        "<m:oMathPara xmlns:m=\"{NS}\"><m:oMathParaPr><m:jc m:val=\"center\"/></m:oMathParaPr>\
         <m:oMath>{}</m:oMath><m:oMath>{}</m:oMath></m:oMathPara>",
        run("x"),
        run("y")
    );
    let parsed = parse_with_format(
        para.as_bytes(),
        InputFormat::Omml,
        &ParseOptions { display: false },
        &InputLimits::default(),
    )
    .unwrap();
    assert!(parsed.document.metadata.display);
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("expected root row");
    };
    assert_eq!(children.len(), 2);
    let codes: Vec<&str> = parsed
        .losses
        .iter()
        .map(|loss| loss.code.as_str())
        .collect();
    assert!(codes.contains(&"dropped_document_hint"));

    let nested_default = format!(
        "<m:oMath xmlns:m=\"{NS}\"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>"
    );
    let parsed = parse(&nested_default);
    assert!(matches!(
        &root_node(&parsed).kind,
        NodeKind::Fraction { .. }
    ));
}

#[test]
fn omml_reports_loss_codes_paths_and_spans() {
    let input = format!(
        "<m:oMath xmlns:m=\"{NS}\" xmlns:w=\"urn:word\" w:rsidR=\"1\">\
         <m:r w:rsidR=\"2\"><m:rPr><m:scr m:val=\"script\"/><m:sty m:val=\"i\"/><m:ctrlPr/></m:rPr><m:t>x</m:t></m:r>\
         <m:r><m:rPr><m:sty m:val=\"p\"/><m:brk/></m:rPr><m:t>y</m:t></m:r>\
         </m:oMath>"
    );
    let parsed = parse(&input);
    let codes: Vec<&str> = parsed
        .losses
        .iter()
        .map(|loss| loss.code.as_str())
        .collect();
    assert!(codes.contains(&"approximated_style"), "{codes:?}");
    assert!(codes.contains(&"dropped_document_hint"), "{codes:?}");
    assert!(codes.contains(&"dropped_visual_property"), "{codes:?}");
    assert_eq!(
        parsed
            .losses
            .iter()
            .filter(|loss| loss.code == "approximated_style")
            .count(),
        1
    );
    for loss in &parsed.losses {
        let span = loss
            .span
            .unwrap_or_else(|| panic!("loss without span: {loss:?}"));
        assert!(span.start <= span.end && span.end <= input.len());
        assert!(loss.path.is_some());
        let diagnostic = loss.to_diagnostic(InputFormat::Omml);
        assert_eq!(diagnostic.stage.as_str(), "input");
        assert_eq!(diagnostic.input_format.as_deref(), Some("omml"));
        assert_eq!(diagnostic.code, loss.code);
        assert_eq!(diagnostic.span, loss.span);
    }
    assert!(!parsed.diagnostics.is_empty());
    assert!(parsed.diagnostics.iter().all(|diagnostic| {
        diagnostic.stage.as_str() == "input"
            && diagnostic.input_format.as_deref() == Some("omml")
            && diagnostic.span.is_some()
    }));

    let clean = parse(&doc(&run("x")));
    assert!(clean.losses.is_empty());
    assert!(clean.diagnostics.is_empty());
}

#[test]
fn omml_rejects_invalid_xml_namespaces_and_unsupported_constructs() {
    let cases: [(&str, &str); 13] = [
        (
            r#"<m:oMath xmlns:m="urn:wrong"><m:r><m:t>x</m:t></m:r></m:oMath>"#,
            "omml_unsupported",
        ),
        (
            r#"<m:r xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:t>x</m:t></m:r>"#,
            "omml_invalid_structure",
        ),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:foo/></m:oMath>"#,
            "omml_unsupported",
        ),
        (
            r#"<!DOCTYPE m:oMath><m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"/>"#,
            "omml_unsupported",
        ),
        (
            r#"<!ENTITY x "y"><m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"/>"#,
            "omml_unsupported",
        ),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r></m:oMath>"#,
            "omml_syntax",
        ),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></oMath>"#,
            "omml_syntax",
        ),
        (
            r#"<m:oMath><m:r><m:t>x</m:t></m:r></m:oMath>"#,
            "omml_syntax",
        ),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" a="1" a="2"/>"#,
            "omml_syntax",
        ),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:den><m:r><m:t>b</m:t></m:r></m:den><m:num><m:r><m:t>a</m:t></m:r></m:num></m:f></m:oMath>"#,
            "omml_invalid_structure",
        ),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:bar><m:barPr><m:pos m:val="left"/></m:barPr><m:e/></m:bar></m:oMath>"#,
            "omml_invalid_property",
        ),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x☃</m:t></m:r></m:oMath>"#,
            "omml_unsupported",
        ),
        (
            r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>&bogus;</m:t></m:r></m:oMath>"#,
            "omml_syntax",
        ),
    ];
    for (input, code) in cases {
        let error = parse_error(input);
        assert_eq!(error.code, code, "input: {input}");
        assert_eq!(error.format, Some(InputFormat::Omml));
        assert!(error.span.is_some(), "missing span for {input}");
        let diagnostic = error.to_diagnostic();
        assert_eq!(diagnostic.stage.as_str(), "input");
    }

    for input in [
        format!(
            "<m:oMath xmlns:m=\"{NS}\"><m:groupChr><m:groupChrPr><m:chr m:val=\"?\"/></m:groupChrPr><m:e/></m:groupChr></m:oMath>"
        ),
        format!(
            "<m:oMath xmlns:m=\"{NS}\"><m:groupChr><m:groupChrPr><m:pos m:val=\"left\"/></m:groupChrPr><m:e/></m:groupChr></m:oMath>"
        ),
        format!(
            "<m:oMath xmlns:m=\"{NS}\"><m:groupChr><m:groupChrPr><m:chr m:val=\"[\"/><m:pos m:val=\"top\"/><m:vertJc m:val=\"center\"/></m:groupChrPr><m:e/></m:groupChr></m:oMath>"
        ),
        format!(
            "<m:oMath xmlns:m=\"{NS}\"><m:borderBox><m:borderBoxPr><m:strikeH m:val=\"1\"/></m:borderBoxPr><m:e/></m:borderBox></m:oMath>"
        ),
        format!(
            "<m:oMath xmlns:m=\"{NS}\"><m:f><m:fPr><m:unknown/></m:fPr><m:num/><m:den/></m:f></m:oMath>"
        ),
        format!(
            "<m:oMath xmlns:m=\"{NS}\"><m:nary><m:naryPr><m:limLoc m:val=\"left\"/></m:naryPr><m:sub/><m:sup/><m:e/></m:nary></m:oMath>"
        ),
        format!(
            "<m:oMath xmlns:m=\"{NS}\"><m:r><m:rPr><m:scr m:val=\"bogus\"/></m:rPr><m:t>x</m:t></m:r></m:oMath>"
        ),
        format!("<m:oMath xmlns:m=\"{NS}\"><m:r><m:t xml:space=\"bogus\">x</m:t></m:r></m:oMath>"),
    ] {
        let error = parse_error(&input);
        assert!(
            matches!(
                error.code.as_str(),
                "omml_unsupported" | "omml_invalid_property" | "omml_syntax"
            ),
            "unexpected code {} for {input}",
            error.code
        );
        assert!(error.span.is_some());
    }
}

#[test]
fn omml_limits_include_format_stage_and_span() {
    let input = doc(&run("x+y"));
    let tiny = InputLimits {
        max_input_bytes: 4,
        ..InputLimits::default()
    };
    let error = parse_with_format(
        input.as_bytes(),
        InputFormat::Omml,
        &ParseOptions::default(),
        &tiny,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
    assert_eq!(error.format, Some(InputFormat::Omml));
    assert!(error.span.is_some());
    let diagnostic = error.to_diagnostic();
    assert_eq!(diagnostic.stage.as_str(), "input");
    let details = diagnostic.details.unwrap_or_default();
    assert_eq!(details["context"], "omml");

    let deep = format!(
        "<m:oMath xmlns:m=\"{NS}\">{}{}</m:oMath>",
        "<m:e>".repeat(6),
        "</m:e>".repeat(6)
    );
    let limits = InputLimits {
        max_depth: 3,
        ..InputLimits::default()
    };
    let error = parse_with_format(
        deep.as_bytes(),
        InputFormat::Omml,
        &ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
    assert!(error.span.is_some());

    let matrix = format!(
        "<m:oMath xmlns:m=\"{NS}\"><m:m><m:mr><m:e>{}</m:e></m:mr><m:mr><m:e>{}</m:e></m:mr></m:m></m:oMath>",
        run("a"),
        run("b")
    );
    let limits = InputLimits {
        max_grid_rows: 1,
        ..InputLimits::default()
    };
    let error = parse_with_format(
        matrix.as_bytes(),
        InputFormat::Omml,
        &ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
    assert!(error.span.is_some());

    let limits = InputLimits {
        max_nodes: 2,
        ..InputLimits::default()
    };
    let error = parse_with_format(
        input.as_bytes(),
        InputFormat::Omml,
        &ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
}

#[test]
fn omml_phantom_defaults_nary_limits_ctrl_pr_and_hardening() {
    for (body, expected) in [
        (
            r#"<m:phant><m:phantPr><m:show m:val="0"/></m:phantPr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:phant>"#,
            PhantomMode::Full,
        ),
        (
            r#"<m:phant><m:phantPr><m:show m:val="0"/><m:zeroWid m:val="1"/></m:phantPr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:phant>"#,
            PhantomMode::Vertical,
        ),
        (
            r#"<m:phant><m:phantPr><m:show m:val="0"/><m:zeroAsc m:val="1"/><m:zeroDesc m:val="1"/></m:phantPr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:phant>"#,
            PhantomMode::Horizontal,
        ),
    ] {
        let parsed = parse(&doc(body));
        let node = root_node(&parsed);
        assert!(
            matches!(&node.kind, NodeKind::Phantom { mode, .. } if *mode == expected),
            "{body}: {:?}",
            node.kind
        );
    }

    let visible = parse(&doc(
        r#"<m:phant><m:e><m:r><m:t>x</m:t></m:r></m:e></m:phant>"#,
    ));
    assert!(matches!(&root_node(&visible).kind, NodeKind::Group { .. }));

    let hidden = parse(&doc(
        r#"<m:phant><m:phantPr><m:show m:val="0"/></m:phantPr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:phant>"#,
    ));
    assert!(matches!(
        &root_node(&hidden).kind,
        NodeKind::Phantom {
            mode: PhantomMode::Full,
            ..
        }
    ));

    let zero_all = parse(&doc(
        r#"<m:phant><m:phantPr><m:show m:val="0"/><m:zeroWid m:val="1"/><m:zeroAsc m:val="1"/><m:zeroDesc m:val="1"/></m:phantPr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:phant>"#,
    ));
    assert!(
        zero_all
            .losses
            .iter()
            .any(|loss| loss.code == "dropped_visual_property")
    );

    let default_nary = parse(&doc(r#"<m:nary><m:sub/><m:sup/><m:e/></m:nary>"#));
    let NodeKind::Row { children } = &default_nary.document.expression.kind else {
        panic!("expected row");
    };
    let NodeKind::Scripts { limits, base, .. } = &children[0].kind else {
        panic!("expected scripts");
    };
    assert_eq!(*limits, LimitsPlacement::Auto);
    assert!(matches!(
        &base.kind,
        NodeKind::LargeOperator {
            limits_default: true,
            ..
        }
    ));

    let sub_nary = parse(&doc(
        r#"<m:nary><m:naryPr><m:chr m:val="∑"/><m:limLoc m:val="subSup"/></m:naryPr><m:sub/><m:sup/><m:e/></m:nary>"#,
    ));
    let NodeKind::Row { children } = &sub_nary.document.expression.kind else {
        panic!("expected row");
    };
    let NodeKind::Scripts { limits, base, .. } = &children[0].kind else {
        panic!("expected scripts");
    };
    assert_eq!(*limits, LimitsPlacement::Suppressed);
    assert!(matches!(
        &base.kind,
        NodeKind::LargeOperator {
            limits_default: false,
            ..
        }
    ));

    let ctrl = parse(&doc(
        r#"<m:f><m:num><m:r><m:t>a</m:t></m:r><m:ctrlPr/></m:num><m:den><m:r><m:t>b</m:t></m:r><m:ctrlPr/></m:den></m:f>"#,
    ));
    assert!(matches!(&root_node(&ctrl).kind, NodeKind::Fraction { .. }));
    let bad_ctrl = parse_error(&doc(
        r#"<m:f><m:num><m:ctrlPr/><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f>"#,
    ));
    assert_eq!(bad_ctrl.code, "omml_invalid_structure");

    let misplaced = parse_error(&doc(
        r#"<m:r><m:t>a</m:t></m:r><m:e><m:r><m:t>b</m:t></m:r></m:e>"#,
    ));
    assert_eq!(misplaced.code, "omml_invalid_structure");
    let misplaced_num = parse_error(&doc(
        r#"<m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f><m:den/>"#,
    ));
    assert_eq!(misplaced_num.code, "omml_invalid_structure");

    let invalid_char = parse_error(&doc(r#"<m:r><m:t>a&#x0;b</m:t></m:r>"#));
    assert_eq!(invalid_char.code, "omml_syntax");
    let raw_invalid = parse_error(&doc("<m:r><m:t>\u{0}</m:t></m:r>"));
    assert_eq!(raw_invalid.code, "omml_syntax");
    let raw_lt = parse_error(&format!(
        "<m:oMath xmlns:m=\"{NS}\"><m:r><m:t x=\"a<b\"/></m:r></m:oMath>"
    ));
    assert_eq!(raw_lt.code, "omml_syntax");

    let box_hint = parse(&doc(
        r#"<m:box><m:boxPr><m:brk m:val="1"/><m:aln m:val="1"/></m:boxPr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:box>"#,
    ));
    assert!(
        box_hint
            .losses
            .iter()
            .filter(|loss| loss.code == "dropped_document_hint")
            .count()
            >= 2
    );

    let overflowing = format!(
        "<m:oMath xmlns:m=\"{NS}\"><m:m><m:mPr><m:mcs>\
         <m:mc><m:mcPr><m:count m:val=\"1\"/><m:mcJc m:val=\"left\"/></m:mcPr></m:mc>\
         <m:mc><m:mcPr><m:count m:val=\"18446744073709551615\"/><m:mcJc m:val=\"left\"/></m:mcPr></m:mc>\
         </m:mcs></m:mPr><m:mr><m:e><m:r><m:t>x</m:t></m:r></m:e></m:mr></m:m></m:oMath>"
    );
    let error = parse_error(&overflowing);
    assert_eq!(error.code, "resource_limit");
}

#[test]
fn omml_auto_detection_requires_unambiguous_omml_root() {
    let omml = doc(&run("x"));
    let parsed = parse_auto(
        omml.as_bytes(),
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(parsed.format, InputFormat::Omml);

    let default_ns = format!("<oMath xmlns=\"{NS}\"><r><t>x</t></r></oMath>");
    assert_eq!(
        parse_auto(
            default_ns.as_bytes(),
            &ParseOptions::default(),
            &InputLimits::default()
        )
        .unwrap()
        .format,
        InputFormat::Omml
    );

    let with_decl = format!("<?xml version=\"1.0\"?><!-- c -->{omml}");
    assert_eq!(
        parse_auto(
            with_decl.as_bytes(),
            &ParseOptions::default(),
            &InputLimits::default()
        )
        .unwrap()
        .format,
        InputFormat::Omml
    );

    let mathml = parse_auto(
        br#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi></math>"#,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap();
    assert_eq!(mathml.format, InputFormat::MathMl);

    for input in [
        r#"<m:oMath xmlns:m="urn:wrong"><m:r><m:t>x</m:t></m:r></m:oMath>"#,
        r#"<root><oMath/></root>"#,
    ] {
        let error = parse_auto(
            input.as_bytes(),
            &ParseOptions::default(),
            &InputLimits::default(),
        )
        .unwrap_err();
        assert_eq!(error.code, "auto_format_ambiguous", "input: {input}");
        assert_ne!(error.format, Some(InputFormat::Omml));
    }
}

#[test]
fn omml_parse_is_deterministic_and_roundtrips_json() {
    let input = format!(
        "<m:oMath xmlns:m=\"{NS}\"><m:f><m:num>{}</m:num><m:den>{}</m:den></m:f></m:oMath>",
        run("a+b"),
        run("c")
    );
    let first = parse(&input);
    let second = parse(&input);
    assert_eq!(first, second);
    let json = first.document.to_json().unwrap();
    let decoded = MathIrDocument::from_json(&json).unwrap();
    assert_eq!(decoded, first.document);
    assert_eq!(first.format, InputFormat::Omml);
    assert_all_spans(&input, &first.document);
    let role = first.document.expression.role();
    assert_eq!(role, MathRole::Ordinary);
}
