//! Typst math frontend behavior, errors and limits.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_input::{
    Frontend, InputFormat, InputLimits, LossKind, ParseOptions, TypstMathFrontend,
    parse_with_format,
};
use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSize, GridKind, IrNode, LimitsPlacement, MathRole, NodeKind,
};

fn parse(input: &str) -> mathwright_input::ParsedInput {
    parse_with_format(
        input.as_bytes(),
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_or_else(|error| panic!("Typst parse failed for {input:?}: {error}"))
}

fn parse_err(input: &str) -> mathwright_input::InputError {
    parse_with_format(
        input.as_bytes(),
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_err()
}

fn root_children(node: &IrNode) -> &[IrNode] {
    match &node.kind {
        NodeKind::Row { children } => children,
        other => panic!("expected row, got {other:?}"),
    }
}

fn single_row_child(node: &IrNode) -> &IrNode {
    match &node.kind {
        NodeKind::Row { children } if children.len() == 1 => &children[0],
        _ => node,
    }
}

#[test]
fn typst_registry_and_capabilities_are_exposed() {
    assert_eq!(InputFormat::TypstMath.as_str(), "typst-math");
    assert_eq!(
        InputFormat::parse("typst-math"),
        Some(InputFormat::TypstMath)
    );
    assert_eq!(
        InputFormat::parse("typst_math"),
        Some(InputFormat::TypstMath)
    );
    assert_eq!(InputFormat::parse("typst"), Some(InputFormat::TypstMath));
    assert!(InputFormat::all().contains(&InputFormat::TypstMath));
    let caps = TypstMathFrontend.capabilities();
    assert_eq!(caps.format, InputFormat::TypstMath);
    assert_eq!(caps.versions, &["typst-math/1"]);
    assert!(!caps.supported.is_empty());
    assert!(!caps.unsupported.is_empty());
    assert!(caps.loss_codes.is_empty());
}

#[test]
fn typst_parses_fractions_groups_attachments_and_primes() {
    let parsed = parse("(a+b)/c");
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 1);
    let NodeKind::Fraction {
        numerator,
        denominator,
    } = &children[0].kind
    else {
        panic!("expected fraction");
    };
    assert_eq!(children[0].presentation.bar, Some(true));
    assert!(matches!(&numerator.kind, NodeKind::Row { children } if children.len() == 3));
    assert!(matches!(
        &single_row_child(denominator).kind,
        NodeKind::Identifier { text, .. } if text == "c"
    ));

    let parsed = parse("((a+b))/c");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Fraction { numerator, .. } = &children[0].kind else {
        panic!("expected fraction");
    };
    assert!(matches!(
        &single_row_child(numerator).kind,
        NodeKind::Fenced { .. }
    ));

    let parsed = parse("a/b/c");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Fraction { numerator, .. } = &children[0].kind else {
        panic!("expected fraction");
    };
    assert!(matches!(
        &single_row_child(numerator).kind,
        NodeKind::Fraction { .. }
    ));

    let parsed = parse("x_i^2");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Scripts {
        superscript,
        subscript,
        ..
    } = &children[0].kind
    else {
        panic!("expected scripts");
    };
    assert!(superscript.is_some());
    assert!(subscript.is_some());

    let parsed = parse("x^(n+1)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Scripts { superscript, .. } = &children[0].kind else {
        panic!("expected scripts");
    };
    assert!(matches!(
        superscript.as_deref().map(|node| &node.kind),
        Some(NodeKind::Row { .. })
    ));

    let parsed = parse("f'''_b");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Scripts {
        superscript,
        subscript,
        ..
    } = &children[0].kind
    else {
        panic!("expected scripts");
    };
    assert!(subscript.is_some());
    let Some(superscript) = superscript.as_deref() else {
        panic!("expected prime superscript");
    };
    assert!(matches!(
        &superscript.kind,
        NodeKind::Row { children } if children.len() == 3
    ));

    let total = parse_err("a'^2");
    assert_eq!(total.code, "typst_duplicate_attachment");
}

#[test]
fn typst_parses_functions_and_options() {
    let parsed = parse("root(3, x^3 + y^3)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Radical {
        radicand,
        degree: Some(degree),
    } = &children[0].kind
    else {
        panic!("expected root with degree");
    };
    assert!(matches!(&degree.kind, NodeKind::Number { text, .. } if text == "3"));
    assert!(matches!(&radicand.kind, NodeKind::Row { .. }));

    let parsed = parse("binom(n, k)");
    let children = root_children(&parsed.document.expression);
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

    let parsed = parse("mat(1, 2; 3, 4)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        kind: GridKind::Matrix { left, right },
        columns,
        rows,
        ..
    } = &children[0].kind
    else {
        panic!("expected matrix");
    };
    assert_eq!(*left, Some('('));
    assert_eq!(*right, Some(')'));
    assert!(columns.is_empty());
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].len(), 2);

    let parsed = parse("mat(delim: \"[\", align: #left, 1, 2; 3, 4)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        kind: GridKind::Matrix { left, right },
        columns,
        ..
    } = &children[0].kind
    else {
        panic!("expected matrix");
    };
    assert_eq!(*left, Some('['));
    assert_eq!(*right, Some(']'));
    assert_eq!(*columns, vec![Alignment::Left, Alignment::Left]);

    let parsed = parse("mat(delim: #(\"[\", \"]\"), 1, 2; 3, 4)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        kind: GridKind::Matrix { left, right },
        ..
    } = &children[0].kind
    else {
        panic!("expected matrix");
    };
    assert_eq!(*left, Some('['));
    assert_eq!(*right, Some(']'));

    let parsed = parse("mat(delim: #none, 1, 2)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        kind: GridKind::Matrix { left, right },
        ..
    } = &children[0].kind
    else {
        panic!("expected matrix");
    };
    assert_eq!(*left, None);
    assert_eq!(*right, None);

    let parsed = parse("vec(a, b, c)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        kind: GridKind::Matrix { left, right },
        rows,
        ..
    } = &children[0].kind
    else {
        panic!("expected vector matrix");
    };
    assert_eq!(*left, Some('('));
    assert_eq!(*right, Some(')'));
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].len(), 1);

    let parsed = parse("cases(x \"if\" x > 0, -x \"otherwise\")");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        kind: GridKind::Cases { display },
        rows,
        ..
    } = &children[0].kind
    else {
        panic!("expected cases");
    };
    assert!(!*display);
    assert_eq!(rows.len(), 2);

    let parsed = parse("lr((a+b))");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Fenced { left, right, .. } = &children[0].kind else {
        panic!("expected fenced");
    };
    assert_eq!(left.glyph, Some('('));
    assert_eq!(right.glyph, Some(')'));
    assert_eq!(
        children[0]
            .presentation
            .delimiter_size
            .unwrap_or(DelimiterSize::Auto),
        DelimiterSize::Auto
    );

    let parsed = parse("lr(|a+b|)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Fenced { left, right, .. } = &children[0].kind else {
        panic!("expected fenced");
    };
    assert_eq!(left.glyph, Some('|'));
    assert_eq!(right.glyph, Some('|'));

    for (input, left, right) in [
        ("abs(x)", '|', '|'),
        ("norm(x)", '‖', '‖'),
        ("floor(x)", '⌊', '⌋'),
        ("ceil(x)", '⌈', '⌉'),
    ] {
        let parsed = parse(input);
        let children = root_children(&parsed.document.expression);
        let NodeKind::Fenced {
            left: found_left,
            right: found_right,
            ..
        } = &children[0].kind
        else {
            panic!("expected fenced for {input}");
        };
        assert_eq!(found_left.glyph, Some(left), "{input}");
        assert_eq!(found_right.glyph, Some(right), "{input}");
    }

    let parsed = parse("hat(x) + overline(y) + underbrace(a+b, n) + cancel(z)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Accent {
            accent: AccentSpec::Above('\u{0302}'),
            ..
        }
    ));
    assert!(matches!(
        &children[2].kind,
        NodeKind::Accent {
            accent: AccentSpec::Overline,
            ..
        }
    ));
    assert!(matches!(
        &children[4].kind,
        NodeKind::Brace {
            over: false,
            annotation: Some(_),
            ..
        }
    ));
    assert!(matches!(&children[6].kind, NodeKind::Strike { .. }));

    let parsed = parse("underbrace(a, #none)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Brace {
            over: false,
            annotation: None,
            ..
        }
    ));

    let parsed = parse("class(\"relation\", hat(x))");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::RoleOverride {
            role: MathRole::Relation,
            ..
        }
    ));

    let parsed = parse("op(\"lim\", limits: #true)_(x -> 0)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Scripts { base, limits, .. } = &children[0].kind else {
        panic!("expected scripts around op");
    };
    assert!(matches!(
        &base.kind,
        NodeKind::OperatorName {
            name,
            limits_default: true,
            ..
        } if name == "lim"
    ));
    assert_eq!(*limits, LimitsPlacement::Auto);

    let parsed = parse("limits(sum)_1^2");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Scripts {
            limits: LimitsPlacement::Forced,
            ..
        }
    ));

    let parsed = parse("scripts(sum)_1^2");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Scripts {
            limits: LimitsPlacement::Suppressed,
            ..
        }
    ));

    let parsed = parse("display(x) + script(y) + sscript(z)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::SizeMode {
            display: true,
            script_level: 0,
            ..
        }
    ));
    assert!(matches!(
        &children[2].kind,
        NodeKind::SizeMode {
            display: false,
            script_level: 1,
            ..
        }
    ));
    assert!(matches!(
        &children[4].kind,
        NodeKind::SizeMode {
            display: false,
            script_level: 2,
            ..
        }
    ));

    let parsed = parse("bold(A) + bb(RR) + cal(L)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(&children[0].kind, NodeKind::Style { .. }));
    assert!(matches!(&children[2].kind, NodeKind::Style { .. }));
    assert!(matches!(&children[4].kind, NodeKind::Style { .. }));
}

#[test]
fn typst_parses_alignment_symbols_text_and_display() {
    let parsed = parse("x &= 1 \\ &= 2");
    let NodeKind::Grid {
        kind: GridKind::Aligned,
        columns,
        rows,
        ..
    } = &parsed.document.expression.kind
    else {
        panic!("expected aligned grid");
    };
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].len(), 2);
    assert_eq!(rows[1].len(), 2);
    assert_eq!(columns.len(), 2);
    assert_eq!(columns[0], Alignment::Right);
    assert_eq!(columns[1], Alignment::Left);

    let wrapped = parse("$ x^2 $");
    assert!(wrapped.document.metadata.display);
    assert_eq!(wrapped.document.source_map[0].span.start, 0);
    assert_eq!(wrapped.document.source_map[0].span.end, 7);

    let inline = parse("$x^2$");
    assert!(!inline.document.metadata.display);

    let explicit = parse_with_format(
        b"$x^2$",
        InputFormat::TypstMath,
        &ParseOptions { display: true },
        &InputLimits::default(),
    )
    .unwrap();
    assert!(explicit.document.metadata.display);

    let parsed = parse("\"if\" alpha + beta <= pi -> RR");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(&children[0].kind, NodeKind::Text { text, .. } if text == "if"));
    assert!(matches!(
        &children[1].kind,
        NodeKind::Identifier { text, variant, .. } if text == "α" && *variant == mathwright_ir::MathVariant::Italic
    ));
    assert!(matches!(
        &children[3].kind,
        NodeKind::Identifier { text, .. } if text == "β"
    ));
    assert!(matches!(
        &children[4].kind,
        NodeKind::Operator { symbol, role, .. } if symbol == "≤" && *role == MathRole::Relation
    ));

    let parsed = parse("sum_(i=1)^n i^2");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Scripts { base, .. } if matches!(&base.kind, NodeKind::LargeOperator { symbol: '∑', limits_default: true })
    ));

    let parsed = parse("a thin b quad c");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(&children[1].kind, NodeKind::Space { em } if (*em - 1.0 / 6.0).abs() < 1e-12));
    assert!(matches!(&children[3].kind, NodeKind::Space { em } if (*em - 1.0).abs() < 1e-12));

    let parsed = parse("/* comment */ a // comment\n + b");
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 3);

    let parsed = parse("\"line\\n\\u{03B1}\"");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Text { text, .. } if text == "line\nα"
    ));

    let parsed = parse("((x))");
    assert_eq!(parsed.format, InputFormat::TypstMath);
    assert!(parsed.losses.is_empty());
    let kinds: Vec<LossKind> = parsed.losses.iter().map(|loss| loss.kind).collect();
    assert!(kinds.is_empty());
}

#[test]
fn typst_reports_stable_errors() {
    let cases = [
        ("sqrt", "typst_missing_operand"),
        ("sqrt(", "typst_unclosed"),
        ("sqrt(1", "typst_unclosed"),
        ("foo", "typst_unknown_name"),
        ("#let x = 1", "typst_unsupported"),
        ("frac(1, 2, style: \"skewed\")", "typst_invalid_option"),
        ("mat(1, 2, augment: #0)", "typst_invalid_option"),
        ("cases(align: #left, a, b)", "typst_invalid_option"),
        ("x^", "typst_missing_operand"),
        ("x^2^3", "typst_duplicate_attachment"),
        ("$x", "typst_unexpected_dollar"),
        ("x$", "typst_unexpected_dollar"),
        ("/* unclosed", "typst_unclosed"),
        ("x ©", "typst_unknown_symbol"),
        ("overbracket", "typst_missing_operand"),
        ("accent(x, hat, dotless: #true)", "typst_unsupported"),
        ("cancel(x, length: #-5%)", "typst_invalid_option"),
        ("attach(x)", "typst_missing_operand"),
        ("stretch(a + b)", "typst_unsupported"),
        ("mid(a + b)", "typst_unsupported"),
        ("round(x)", "typst_unsupported"),
        ("box(x)", "typst_unsupported"),
        ("#text(x)", "typst_unsupported"),
    ];
    for (input, expected) in cases {
        let error = parse_err(input);
        assert_eq!(error.code, expected, "input {input:?}");
        assert_eq!(
            error.format,
            Some(InputFormat::TypstMath),
            "input {input:?}"
        );
        assert!(error.span.is_some(), "input {input:?}");
        let diagnostic = error.to_diagnostic();
        assert_eq!(diagnostic.stage.as_str(), "input", "input {input:?}");
    }
}

#[test]
fn typst_enforces_limits() {
    let limits = InputLimits {
        max_input_bytes: 4,
        ..InputLimits::default()
    };
    let error = parse_with_format(
        b"x+y+z",
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");

    let error = parse_with_format(
        b"mat(1, 2, 3; 4, 5, 6)",
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &InputLimits {
            max_grid_rows: 1,
            ..InputLimits::default()
        },
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");

    let error = parse_with_format(
        b"mat(1, 2)",
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &InputLimits {
            max_grid_columns: 1,
            ..InputLimits::default()
        },
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");

    let error = parse_with_format(
        b"((((x))))",
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &InputLimits {
            max_recursion_depth: 2,
            ..InputLimits::default()
        },
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");

    let error = parse_with_format(
        b"x+y+z",
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &InputLimits {
            max_nodes: 2,
            ..InputLimits::default()
        },
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
}

#[test]
fn typst_parses_extended_accents_shells_and_attach() {
    for (input, expected) in [
        ("overbracket(x)", AccentSpec::StretchAbove('\u{23B4}')),
        ("underbracket(x)", AccentSpec::StretchBelow('\u{23B5}')),
        ("overparen(x)", AccentSpec::StretchAbove('\u{23DC}')),
        ("underparen(x)", AccentSpec::StretchBelow('\u{23DD}')),
        ("overshell(x)", AccentSpec::StretchAbove('\u{23E0}')),
        ("undershell(x)", AccentSpec::StretchBelow('\u{23E1}')),
    ] {
        let parsed = parse(input);
        let children = root_children(&parsed.document.expression);
        assert!(
            matches!(
                &children[0].kind,
                NodeKind::Accent { accent, .. } if *accent == expected
            ) && children[0].presentation.accent_scale.is_none(),
            "input {input}"
        );
    }

    let parsed = parse("accent(x, hat)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Accent {
            accent: AccentSpec::Above('\u{0302}'),
            ..
        }
    ));
    assert!(children[0].presentation.accent_scale.is_none());

    let parsed = parse("accent(x, arrow)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Accent {
            accent: AccentSpec::ArrowAbove,
            ..
        }
    ));

    let parsed = parse("accent(x, \"\\u{0303}\", size: #150%)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Accent {
            accent: AccentSpec::Above('\u{0303}'),
            ..
        }
    ));
    assert!(
        children[0]
            .presentation
            .accent_scale
            .is_some_and(|scale| (scale - 1.5).abs() < 1e-12)
    );

    assert_eq!(
        parse_err("accent(x, hat, dotless: #true)").code,
        "typst_unsupported"
    );
    assert_eq!(parse_err("accent(x)").code, "typst_missing_operand");
    assert_eq!(
        parse_err("accent(x, unknown.accent)").code,
        "typst_invalid_option"
    );

    let parsed = parse("attach(Pi, t: alpha, b: beta, tl: 1, tr: 2+3, bl: 4+5, br: 6)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Attach {
        base,
        top,
        bottom,
        top_left,
        bottom_left,
        top_right,
        bottom_right,
    } = &children[0].kind
    else {
        panic!("expected attach");
    };
    assert!(matches!(&base.kind, NodeKind::Identifier { text, .. } if text == "Π"));
    assert!(top.is_some());
    assert!(bottom.is_some());
    assert!(top_left.is_some());
    assert!(bottom_left.is_some());
    assert!(top_right.is_some());
    assert!(bottom_right.is_some());

    assert_eq!(parse_err("attach(x)").code, "typst_missing_operand");
    assert_eq!(
        parse_err("attach(x, t: #none, b: #none)").code,
        "typst_missing_operand"
    );
    assert_eq!(
        parse_err("attach(x, t: 1, t: 2)").code,
        "typst_invalid_option"
    );
}

#[test]
fn typst_parses_cancel_stretch_mid_and_helpers() {
    let parsed = parse("cancel(x, length: #200%, inverted: #true, cross: #true, angle: #45deg)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Strike {
            kind: mathwright_ir::StrikeKind::Single,
            ..
        }
    ));
    let hints = &children[0].presentation;
    assert_eq!(hints.length_percent, Some(200.0));
    assert_eq!(hints.length_em, Some(0.0));
    assert_eq!(hints.inverted, Some(true));
    assert_eq!(hints.cross, Some(true));
    assert_eq!(hints.angle, Some(45.0));
    assert!(hints.stroke_width.is_none());
    assert!(hints.stroke_color.is_none());

    let parsed = parse("cancel(x, stroke: #0.1em)");
    let children = root_children(&parsed.document.expression);
    assert!(
        children[0]
            .presentation
            .stroke_width
            .is_some_and(|width| (width - 0.1).abs() < 1e-12)
    );
    assert!(children[0].presentation.stroke_color.is_none());

    let parsed = parse("cancel(x, stroke: #red)");
    let children = root_children(&parsed.document.expression);
    assert_eq!(
        children[0].presentation.stroke_color,
        Some(mathwright_ir::IrColor::rgb(255, 0, 0))
    );

    assert_eq!(
        parse_err("cancel(x, length: #-10%)").code,
        "typst_invalid_option"
    );
    assert_eq!(
        parse_err("cancel(x, angle: #400deg)").code,
        "typst_invalid_option"
    );
    assert_eq!(
        parse_err("cancel(x, stroke: \"not-a-color\")").code,
        "typst_invalid_option"
    );

    let parsed = parse("stretch(arrow.r, size: #150%)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Delimiter { glyph, .. } = &children[0].kind else {
        panic!("expected stretch delimiter");
    };
    assert_eq!(*glyph, '→');
    assert!(
        children[0]
            .presentation
            .size
            .is_some_and(|scale| (scale - 1.5).abs() < 1e-12)
    );
    assert_eq!(children[0].presentation.horizontal, Some(true));

    let parsed = parse("stretch(\"(\", size: #200%)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Delimiter { glyph: '(', .. }
    ));
    assert_eq!(children[0].presentation.horizontal, Some(false));

    assert_eq!(parse_err("stretch(a+b)").code, "typst_unsupported");

    let parsed = parse("a mid(|) b");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(&children[1].kind, NodeKind::Middle { glyph: '|' }));
    assert_eq!(parse_err("mid(a+b)").code, "typst_unsupported");
}

#[test]
fn typst_parses_styles_colors_sizes_frac_and_grid_options() {
    assert_eq!(parse_err("round(x)").code, "typst_unsupported");

    let parsed = parse("scr(L)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Style {
            variant: mathwright_ir::MathVariant::Script,
            ..
        }
    ));

    let parsed = parse("cal(P)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Style {
            variant: mathwright_ir::MathVariant::Calligraphic,
            ..
        }
    ));

    let parsed = parse("#text(fill: #red, x + 1)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Color {
            color,
            ..
        } if *color == mathwright_ir::IrColor::rgb(255, 0, 0)
    ));

    let parsed = parse("#text(fill: \"#2563eb\")[a + b]");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Color {
            color,
            ..
        } if *color == mathwright_ir::IrColor::rgb(0x25, 0x63, 0xeb)
    ));
    assert_eq!(parse_err("#text(x)").code, "typst_unsupported");
    assert_eq!(
        parse_err("#text(fill: \"nope\", x)").code,
        "typst_invalid_option"
    );
    assert_eq!(parse_err("fill(x)").code, "typst_unsupported");

    let parsed = parse("display(x, cramped: #true)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::SizeMode {
            display: true,
            cramped: true,
            ..
        }
    ));
    assert_eq!(
        parse_err("display(x, cramped: \"yes\")").code,
        "typst_invalid_option"
    );

    let parsed = parse("lr((a + b), size: #150%)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Fenced { left, right, .. } = &children[0].kind else {
        panic!("expected fenced");
    };
    assert_eq!(left.glyph, Some('('));
    assert_eq!(right.glyph, Some(')'));
    assert_eq!(
        children[0].presentation.delimiter_size,
        Some(DelimiterSize::Relative(1.5))
    );

    let parsed = parse(
        "mat(align: #right, augment: #1, gap: #1em, row-gap: #0.5em, column-gap: #0.75em, 1, 2; 3, 4)",
    );
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        augment,
        rows,
        columns,
        ..
    } = &children[0].kind
    else {
        panic!("expected grid");
    };
    assert_eq!(*augment, Some(1));
    assert_eq!(children[0].presentation.row_gap, Some(0.5));
    assert_eq!(children[0].presentation.column_gap, Some(0.75));
    assert_eq!(children[0].presentation.reverse, None);
    assert_eq!(*columns, vec![Alignment::Right; 2]);
    assert_eq!(rows.len(), 2);

    let parsed = parse("cases(reverse: #true, gap: #0.5em, a, b)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Grid {
            kind: GridKind::Cases { .. },
            ..
        }
    ));
    assert!(
        children[0]
            .presentation
            .row_gap
            .is_some_and(|gap| (gap - 0.5).abs() < 1e-12)
    );
    assert!(
        children[0]
            .presentation
            .column_gap
            .is_some_and(|gap| (gap - 0.5).abs() < 1e-12)
    );
    assert_eq!(children[0].presentation.reverse, Some(true));

    let parsed = parse("cases(delim: \"[\", a, b)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Grid {
            kind: GridKind::Matrix {
                left: Some('['),
                right: None,
            },
            columns,
            ..
        } if *columns == vec![Alignment::Left]
    ));
    assert_eq!(children[0].presentation.reverse, None);

    assert_eq!(
        parse_err("mat(reverse: #true, 1, 2)").code,
        "typst_invalid_option"
    );
    assert_eq!(
        parse_err("vec(reverse: #true, 1, 2)").code,
        "typst_invalid_option"
    );
    assert_eq!(
        parse_err("cases(row-gap: #1em, a, b)").code,
        "typst_invalid_option"
    );

    assert_eq!(
        parse_err("mat(augment: #0, 1, 2)").code,
        "typst_invalid_option"
    );
    assert_eq!(
        parse_err("mat(augment: #5, 1, 2)").code,
        "typst_invalid_option"
    );
    assert_eq!(
        parse_err("mat(gap: #-1em, 1, 2)").code,
        "typst_invalid_option"
    );
    assert_eq!(
        parse_err("mat(gap: #1em, gap: #2em, 1, 2)").code,
        "typst_invalid_option"
    );
    assert_eq!(
        parse_err("frac(1, 2, style: \"skewed\")").code,
        "typst_invalid_option"
    );
    assert_eq!(parse_err("box(x)").code, "typst_unsupported");
}

#[test]
fn typst_extended_source_spans_limits_and_ast_json_roundtrip() {
    let input = "accent(x, hat, size: #150%) + attach(y, t: 1, b: 2) + cancel(z, stroke: #ff0000)";
    let parsed = parse(input);
    assert!(!parsed.document.source_map.is_empty());
    assert!(parsed.document.source_map.iter().any(|entry| {
        entry.node_id == parsed.document.expression.id
            && entry.span.start == 0
            && entry.span.end == input.len()
    }));
    assert!(parsed.document.source_map.len() > 1);
    let children = root_children(&parsed.document.expression);
    for child in children {
        let span = child.span.expect("new node span");
        assert!(span.start <= span.end);
        assert!(span.end <= input.len());
    }
    let json = parsed.document.to_json().unwrap();
    let decoded = mathwright_ir::MathIrDocument::from_json(&json).unwrap();
    assert_eq!(decoded, parsed.document);

    let ast = serde_json::json!({
        "input_schema": "ast-json/1",
        "expression": parsed.document.expression,
        "source_map": [],
        "diagnostics": [],
        "extensions": {},
    })
    .to_string();
    let ast_parsed = parse_with_format(
        ast.as_bytes(),
        InputFormat::AstJson,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_or_else(|error| panic!("AST JSON roundtrip failed: {error}"));
    assert_eq!(ast_parsed.format, InputFormat::AstJson);
    ast_parsed.document.validate().unwrap();

    let error = parse_with_format(
        input.as_bytes(),
        InputFormat::TypstMath,
        &ParseOptions::default(),
        &InputLimits {
            max_nodes: 3,
            ..InputLimits::default()
        },
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
    let error = parse_err("cancel(x, angle: #400deg)");
    assert_eq!(error.code, "typst_invalid_option");
    assert!(error.span.is_some());
    assert_eq!(error.format, Some(InputFormat::TypstMath));
}

#[test]
fn typst_color_contexts_text_spans_and_combining_accents() {
    let colored = parse("cancel(a, stroke: #123456) + #text(fill: #654321, b)");
    let children = root_children(&colored.document.expression);
    assert_eq!(
        children[0].presentation.stroke_color,
        Some(mathwright_ir::IrColor::rgb(0x12, 0x34, 0x56))
    );
    assert!(matches!(
        &children[2].kind,
        NodeKind::Color { color, .. }
            if *color == mathwright_ir::IrColor::rgb(0x65, 0x43, 0x21)
    ));

    let input = "#text(fill: #ff0000, x) + y";
    let parsed = parse(input);
    let children = root_children(&parsed.document.expression);
    let end = input.find(')').unwrap() + 1;
    assert_eq!(children[0].span.map(|span| span.end), Some(end));

    assert_eq!(parse_err("#textual").code, "typst_unsupported");
    assert_eq!(parse_err("#text.foo").code, "typst_unsupported");

    let accents = parse("macron(x) + diaer(y) + dot.double(z) + overline(w)");
    let children = root_children(&accents.document.expression);
    assert!(matches!(
        &children[0].kind,
        NodeKind::Accent {
            accent: AccentSpec::Above('\u{0304}'),
            ..
        }
    ));
    assert!(matches!(
        &children[2].kind,
        NodeKind::Accent {
            accent: AccentSpec::Above('\u{0308}'),
            ..
        }
    ));
    assert!(matches!(
        &children[4].kind,
        NodeKind::Accent {
            accent: AccentSpec::Dots { count: 2 },
            ..
        }
    ));
    assert!(matches!(
        &children[6].kind,
        NodeKind::Accent {
            accent: AccentSpec::Overline,
            ..
        }
    ));
}

#[test]
fn typst_version_one_inputs_keep_previous_semantics() {
    let old_inputs = [
        "(a+b)/c",
        "x_i^2",
        "sqrt(x^2 + y^2)",
        "mat(1, 2; 3, 4)",
        "cases(x & \"if\" x > 0, -x)",
        "hat(x) + overline(y)",
        "cancel(x)",
        "cal(L) + hat(x)",
    ];
    for input in old_inputs {
        let parsed = parse(input);
        parsed.document.validate().unwrap();
        assert!(parsed.losses.is_empty(), "{input}");
    }
    let cancel = parse("cancel(x)");
    let children = root_children(&cancel.document.expression);
    assert!(matches!(&children[0].kind, NodeKind::Strike { .. }));
    let hints = &children[0].presentation;
    assert!(hints.length_percent.is_none());
    assert!(hints.length_em.is_none());
    assert!(hints.inverted.is_none());
    assert!(hints.cross.is_none());
    assert!(hints.angle.is_none());
    assert!(hints.stroke_width.is_none());
    assert!(hints.stroke_color.is_none());
}
