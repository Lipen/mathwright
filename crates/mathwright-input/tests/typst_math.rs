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
    assert_eq!(caps.versions, &["typst-math-subset/1"]);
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
        bar,
        ..
    } = &children[0].kind
    else {
        panic!("expected fraction");
    };
    assert!(*bar);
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
    let NodeKind::Fraction {
        bar, left, right, ..
    } = &children[0].kind
    else {
        panic!("expected fraction");
    };
    assert!(!*bar);
    assert_eq!(*left, Some('('));
    assert_eq!(*right, Some(')'));

    let parsed = parse("mat(1, 2; 3, 4)");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        kind: GridKind::Matrix { left, right },
        columns,
        rows,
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
    assert!(matches!(left.size, DelimiterSize::Auto));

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
        ("mat(1, 2, augment: #1)", "typst_invalid_option"),
        ("cases(1, 2, delim: \"[\")", "typst_invalid_option"),
        ("x^", "typst_missing_operand"),
        ("x^2^3", "typst_duplicate_attachment"),
        ("$x", "typst_unexpected_dollar"),
        ("x$", "typst_unexpected_dollar"),
        ("/* unclosed", "typst_unclosed"),
        ("x ©", "typst_unknown_symbol"),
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
