//! Table-driven semantic oracle tests derived from ECMA-376, MathML Core and Typst.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_input::{
    InputFormat, InputLimits, OMML_NAMESPACE, ParseOptions, ParsedInput, parse_with_format,
};
use mathwright_ir::{
    AccentSpec, Alignment, GridKind, IrColor, IrNode, LimitsPlacement, NodeKind, PhantomMode,
    StrikeKind,
};

fn parse(format: InputFormat, input: &str) -> ParsedInput {
    parse_with_format(
        input.as_bytes(),
        format,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_or_else(|error| panic!("{format} parse failed for {input:?}: {error}"))
}

fn parse_err(format: InputFormat, input: &str) -> String {
    parse_with_format(
        input.as_bytes(),
        format,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_err()
    .code
}

fn root_node(parsed: &ParsedInput) -> &IrNode {
    match &parsed.document.expression.kind {
        NodeKind::Row { children } if children.len() == 1 => &children[0],
        other => panic!("expected single child row, got {other:?}"),
    }
}

fn omml_doc(body: &str) -> String {
    format!("<m:oMath xmlns:m=\"{OMML_NAMESPACE}\">{body}</m:oMath>")
}

fn omml_run(text: &str) -> String {
    format!("<m:r><m:t>{text}</m:t></m:r>")
}

fn collect_texts(node: &IrNode, out: &mut Vec<String>) {
    match &node.kind {
        NodeKind::Identifier { text, .. } | NodeKind::Number { text, .. } => out.push(text.clone()),
        NodeKind::Operator { symbol, .. } => out.push(symbol.to_string()),
        NodeKind::Row { children } => {
            for child in children {
                collect_texts(child, out);
            }
        }
        NodeKind::Grid { rows, .. } => {
            for row in rows {
                for cell in row {
                    collect_texts(cell, out);
                }
            }
        }
        _ => {}
    }
}

#[test]
fn omml_phantom_show_and_zero_oracle_matrix() {
    let cases = [
        (
            "omitted show keeps base visible",
            format!("<m:phant><m:e>{}</m:e></m:phant>", omml_run("x")),
            "group",
            None,
        ),
        (
            "hidden phantom preserves all dimensions",
            format!(
                "<m:phant><m:phantPr><m:show m:val=\"0\"/></m:phantPr><m:e>{}</m:e></m:phant>",
                omml_run("x")
            ),
            "phantom",
            Some(PhantomMode::Full),
        ),
        (
            "zeroWid alone hides width and preserves height",
            format!(
                "<m:phant><m:phantPr><m:show m:val=\"0\"/><m:zeroWid m:val=\"1\"/></m:phantPr><m:e>{}</m:e></m:phant>",
                omml_run("x")
            ),
            "phantom",
            Some(PhantomMode::Vertical),
        ),
        (
            "zeroAsc plus zeroDesc hides vertical dimensions",
            format!(
                "<m:phant><m:phantPr><m:show m:val=\"0\"/><m:zeroAsc m:val=\"1\"/><m:zeroDesc m:val=\"1\"/></m:phantPr><m:e>{}</m:e></m:phant>",
                omml_run("x")
            ),
            "phantom",
            Some(PhantomMode::Horizontal),
        ),
        (
            "all zero flags approximate with explicit loss",
            format!(
                "<m:phant><m:phantPr><m:show m:val=\"0\"/><m:zeroWid m:val=\"1\"/><m:zeroAsc m:val=\"1\"/><m:zeroDesc m:val=\"1\"/></m:phantPr><m:e>{}</m:e></m:phant>",
                omml_run("x")
            ),
            "phantom",
            Some(PhantomMode::Full),
        ),
        (
            "partial vertical hiding approximates with explicit loss",
            format!(
                "<m:phant><m:phantPr><m:show m:val=\"0\"/><m:zeroDesc m:val=\"1\"/></m:phantPr><m:e>{}</m:e></m:phant>",
                omml_run("x")
            ),
            "phantom",
            Some(PhantomMode::Horizontal),
        ),
        (
            "visible phantom dimensions are approximate",
            format!(
                "<m:phant><m:phantPr><m:show m:val=\"1\"/><m:zeroWid m:val=\"1\"/></m:phantPr><m:e>{}</m:e></m:phant>",
                omml_run("x")
            ),
            "group",
            None,
        ),
    ];
    for (name, body, kind, expected_mode) in cases {
        let parsed = parse(InputFormat::Omml, &omml_doc(&body));
        let node = root_node(&parsed);
        let actual_mode = match (&node.kind, kind) {
            (NodeKind::Group { .. }, "group") => None,
            (NodeKind::Phantom { mode, .. }, "phantom") => Some(*mode),
            (other, _) => panic!("{name}: unexpected node {other:?}"),
        };
        assert_eq!(actual_mode, expected_mode, "{name}");
        let needs_loss = matches!(
            (expected_mode, kind),
            (None, "phantom")
                | (Some(PhantomMode::Full), "phantom")
                | (Some(PhantomMode::Horizontal), "phantom")
        ) && (name.contains("all zero")
            || name.contains("partial")
            || name.contains("approximate"));
        if needs_loss {
            assert!(
                parsed
                    .losses
                    .iter()
                    .any(|loss| loss.code == "dropped_visual_property"),
                "{name}: expected dropped_visual_property"
            );
        }
    }
}

#[test]
fn omml_nary_limit_location_oracle_matrix() {
    let cases = [
        ("omitted limLoc", "", LimitsPlacement::Auto, true),
        (
            "explicit undOvr",
            "<m:limLoc m:val=\"undOvr\"/>",
            LimitsPlacement::Forced,
            true,
        ),
        (
            "explicit subSup",
            "<m:limLoc m:val=\"subSup\"/>",
            LimitsPlacement::Suppressed,
            false,
        ),
    ];
    for (name, lim_loc, expected_limits, expected_default) in cases {
        let body = format!(
            "<m:nary><m:naryPr><m:chr m:val=\"∑\"/>{lim_loc}</m:naryPr><m:sub/><m:sup/><m:e/></m:nary>"
        );
        let parsed = parse(InputFormat::Omml, &omml_doc(&body));
        let NodeKind::Scripts { base, limits, .. } = &root_node(&parsed).kind else {
            panic!("{name}: expected scripts");
        };
        assert_eq!(*limits, expected_limits, "{name}");
        assert!(
            matches!(
                &base.kind,
                NodeKind::LargeOperator {
                    limits_default,
                    ..
                } if *limits_default == expected_default
            ),
            "{name}: wrong limits_default"
        );
    }
}

#[test]
fn mathml_menclose_and_fraction_oracle_matrix() {
    for (notation, expected) in [
        ("downdiagonalstrike", StrikeKind::Single),
        ("updiagonalstrike", StrikeKind::Reverse),
        ("updiagonalstrike downdiagonalstrike", StrikeKind::Cross),
        ("updowndiagonalstrike", StrikeKind::Cross),
    ] {
        let input = format!("<math><menclose notation=\"{notation}\"><mi>x</mi></menclose></math>");
        let parsed = parse(InputFormat::MathMl, &input);
        assert!(
            matches!(
                &root_node(&parsed).kind,
                NodeKind::Strike { kind, .. } if *kind == expected
            ),
            "notation {notation} mapped incorrectly"
        );
    }

    let frac = parse(
        InputFormat::MathMl,
        "<math><mfrac displaystyle=\"true\"><mi>a</mi><mi>b</mi></mfrac></math>",
    );
    assert!(matches!(
        &root_node(&frac).kind,
        NodeKind::Fraction {
            forced_display: Some(true),
            ..
        }
    ));
    let scripted = parse(
        InputFormat::MathMl,
        "<math><mfrac displaystyle=\"true\" scriptlevel=\"1\"><mi>a</mi><mi>b</mi></mfrac></math>",
    );
    let NodeKind::SizeMode {
        body,
        display,
        script_level,
        ..
    } = &root_node(&scripted).kind
    else {
        panic!("expected SizeMode wrapper");
    };
    assert!(*display);
    assert_eq!(*script_level, 1);
    assert!(matches!(
        &body.kind,
        NodeKind::Fraction {
            forced_display: Some(true),
            ..
        }
    ));

    let pair = parse(
        InputFormat::MathMl,
        "<math><mfrac numalign=\"right\" denalign=\"right\"><mi>a</mi><mi>b</mi></mfrac></math>",
    );
    assert_eq!(root_node(&pair).presentation.align, Some(Alignment::Right));
    let single = parse(
        InputFormat::MathMl,
        "<math><mfrac numalign=\"right\"><mi>a</mi><mi>b</mi></mfrac></math>",
    );
    assert_eq!(root_node(&single).presentation.align, None);
}

#[test]
fn mathml_mmultiscripts_and_interior_fence_oracle_matrix() {
    let input = "<math><mmultiscripts><mi>x</mi><mi>b</mi><mi>t</mi><mprescripts/><mi>bl</mi><mi>tl</mi></mmultiscripts></math>";
    let parsed = parse(InputFormat::MathMl, input);
    let NodeKind::Attach {
        top,
        bottom,
        top_left,
        bottom_left,
        top_right,
        bottom_right,
        ..
    } = &root_node(&parsed).kind
    else {
        panic!("expected Attach");
    };
    assert!(top.is_none() && bottom.is_none());
    for (slot, expected) in [
        (top_left, "tl"),
        (bottom_left, "bl"),
        (top_right, "t"),
        (bottom_right, "b"),
    ] {
        let node = slot.as_deref().unwrap();
        let text = match &node.kind {
            NodeKind::Identifier { text, .. } => text.as_str(),
            NodeKind::OperatorName { name, .. } => name.as_str(),
            other => panic!("unexpected script node {other:?}"),
        };
        assert_eq!(text, expected, "wrong script slot");
    }

    let none_scripts = parse(
        InputFormat::MathMl,
        "<math><mmultiscripts><mi>x</mi><none/><mi>t</mi><mprescripts/><mi>bl</mi><none/></mmultiscripts></math>",
    );
    assert!(matches!(
        &root_node(&none_scripts).kind,
        NodeKind::Attach {
            bottom_right: None,
            top_right: Some(_),
            bottom_left: Some(_),
            top_left: None,
            ..
        }
    ));

    let fenced = parse(
        InputFormat::MathMl,
        "<math><mrow><mo fence=\"true\" stretchy=\"true\">(</mo><mi>a</mi><mo stretchy=\"true\">-&gt;</mo><mi>b</mi><mo fence=\"true\" stretchy=\"true\">)</mo></mrow></math>",
    );
    assert!(matches!(
        &root_node(&fenced).kind,
        NodeKind::Fenced { middle, .. } if middle.is_empty()
    ));
}

#[test]
fn typst_cases_and_grid_oracle_matrix() {
    let cases = parse(InputFormat::TypstMath, "cases(reverse: #true, a, b)");
    let NodeKind::Grid {
        kind,
        reverse,
        rows,
        ..
    } = &root_node(&cases).kind
    else {
        panic!("expected cases grid");
    };
    assert!(matches!(kind, GridKind::Cases { display: false }));
    assert!(*reverse);
    let mut texts = Vec::new();
    collect_texts(root_node(&cases), &mut texts);
    assert_eq!(
        texts,
        ["a", "b"],
        "reverse must not reorder branches or cells"
    );
    assert_eq!(rows.len(), 2);

    let custom = parse(InputFormat::TypstMath, "cases(delim: \"[\", a, b)");
    assert!(matches!(
        &root_node(&custom).kind,
        NodeKind::Grid {
            kind: GridKind::Matrix {
                left: Some('['),
                right: None,
            },
            columns,
            reverse: false,
            ..
        } if *columns == [Alignment::Left]
    ));
    for bad in [
        "mat(reverse: #true, 1, 2)",
        "vec(reverse: #true, 1, 2)",
        "cases(row-gap: #1em, a, b)",
    ] {
        assert_eq!(
            parse_err(InputFormat::TypstMath, bad),
            "typst_invalid_option"
        );
    }

    let aligned = parse(InputFormat::TypstMath, "mat(align: #right, 1, 2; 3, 4)");
    let NodeKind::Grid { columns, .. } = &root_node(&aligned).kind else {
        panic!("expected matrix");
    };
    assert_eq!(*columns, [Alignment::Right, Alignment::Right]);
    let texts_before: Vec<String> = {
        let mut out = Vec::new();
        collect_texts(root_node(&aligned), &mut out);
        out
    };
    assert_eq!(texts_before, ["1", "2", "3", "4"]);

    let accents = parse(
        InputFormat::TypstMath,
        "macron(x) + diaer(y) + dot.double(z) + overline(w)",
    );
    let children = match &accents.document.expression.kind {
        NodeKind::Row { children } => children,
        other => panic!("expected row, got {other:?}"),
    };
    for (index, expected) in [
        (0, AccentSpec::Above('\u{0304}')),
        (2, AccentSpec::Above('\u{0308}')),
        (4, AccentSpec::Dots { count: 2 }),
        (6, AccentSpec::Overline),
    ] {
        assert!(
            matches!(&children[index].kind, NodeKind::Accent { accent, .. } if *accent == expected),
            "accent {index} mismatch"
        );
    }

    let colored = parse(
        InputFormat::TypstMath,
        "cancel(a, stroke: #123456) + #text(fill: #654321, b)",
    );
    assert!(matches!(
        &children_from(&colored)[0].kind,
        NodeKind::Strike {
            stroke_color: Some(color),
            ..
        } if *color == IrColor::rgb(0x12, 0x34, 0x56)
    ));
    assert!(matches!(
        &children_from(&colored)[2].kind,
        NodeKind::Color { color, .. } if *color == IrColor::rgb(0x65, 0x43, 0x21)
    ));
}

fn children_from(parsed: &ParsedInput) -> &[IrNode] {
    match &parsed.document.expression.kind {
        NodeKind::Row { children } => children,
        other => panic!("expected row, got {other:?}"),
    }
}
