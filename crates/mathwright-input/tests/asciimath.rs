//! AsciiMath frontend behavior, diagnostics and limits.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_input::{
    AsciiMathFrontend, Frontend, InputFormat, InputLimits, LossKind, ParseOptions,
    parse_with_format,
};
use mathwright_ir::{AccentSpec, GridKind, MathRole, MathVariant, NodeKind};

fn parse(input: &str) -> mathwright_input::ParsedInput {
    parse_with_format(
        input.as_bytes(),
        InputFormat::AsciiMath,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_or_else(|error| panic!("AsciiMath parse failed for {input:?}: {error}"))
}

fn parse_err(input: &str) -> mathwright_input::InputError {
    parse_with_format(
        input.as_bytes(),
        InputFormat::AsciiMath,
        &ParseOptions::default(),
        &InputLimits::default(),
    )
    .unwrap_err()
}

fn root_children(node: &mathwright_ir::IrNode) -> &[mathwright_ir::IrNode] {
    match &node.kind {
        NodeKind::Row { children } => children,
        other => panic!("expected row, got {other:?}"),
    }
}

fn unwrap_single_row(node: &mathwright_ir::IrNode) -> &mathwright_ir::IrNode {
    match &node.kind {
        NodeKind::Row { children } if children.len() == 1 => &children[0],
        _ => node,
    }
}

#[test]
fn asciimath_registry_and_capabilities_are_exposed() {
    assert_eq!(InputFormat::AsciiMath.as_str(), "asciimath");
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
    assert!(InputFormat::all().contains(&InputFormat::AsciiMath));
    let caps = AsciiMathFrontend.capabilities();
    assert_eq!(caps.format, InputFormat::AsciiMath);
    assert_eq!(caps.versions, &["asciimath/1"]);
    assert!(caps.supported.iter().any(|item| item.contains("matrices")));
    assert!(caps.unsupported.iter().any(|item| item.contains("id()")));
    assert_eq!(caps.loss_codes, &["identifier_split"]);
    assert_eq!(AsciiMathFrontend.format(), InputFormat::AsciiMath);
}

#[test]
fn asciimath_parses_linear_algebra_and_scripts() {
    let parsed = parse("sum_(i=1)^n i^3 = ((n(n+1))/2)^2");
    assert_eq!(parsed.format, InputFormat::AsciiMath);
    assert_eq!(
        parsed.document.metadata.input_format.as_deref(),
        Some("asciimath")
    );
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 4);
    let NodeKind::Scripts {
        base,
        superscript,
        subscript,
        ..
    } = &children[0].kind
    else {
        panic!("expected sum scripts, got {:?}", children[0].kind);
    };
    assert!(matches!(
        &base.kind,
        NodeKind::LargeOperator {
            symbol: '∑',
            limits_default: true
        }
    ));
    assert!(subscript.is_some());
    assert!(superscript.is_some());
    let NodeKind::Operator { symbol, role, .. } = &children[2].kind else {
        panic!("expected relation");
    };
    assert_eq!(symbol, "=");
    assert_eq!(*role, MathRole::Relation);
    let NodeKind::Scripts {
        base, superscript, ..
    } = &children[3].kind
    else {
        panic!("expected powered fraction, got {:?}", children[2].kind);
    };
    assert!(superscript.is_some());
    let NodeKind::Fenced {
        left, right, body, ..
    } = &base.kind
    else {
        panic!("expected grouping fence, got {:?}", base.kind);
    };
    assert_eq!(left.glyph, Some('('));
    assert_eq!(right.glyph, Some(')'));
    assert!(matches!(&body.kind, NodeKind::Fraction { .. }));
}

#[test]
fn asciimath_parses_fractions_roots_functions_and_primes() {
    let parsed = parse("(a+b)/c + sqrt(x^2 + y^2) + root(3)(x)");
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 5);
    let NodeKind::Fraction {
        numerator,
        denominator,
    } = &children[0].kind
    else {
        panic!("expected fraction, got {:?}", children[0].kind);
    };
    assert!(matches!(&numerator.kind, NodeKind::Row { children } if children.len() == 3));
    assert!(matches!(&denominator.kind, NodeKind::Row { .. }));
    let NodeKind::Radical {
        radicand,
        degree: None,
    } = &children[2].kind
    else {
        panic!("expected square root, got {:?}", children[2].kind);
    };
    assert!(matches!(&radicand.kind, NodeKind::Row { .. }));
    let NodeKind::Radical {
        degree: Some(degree),
        ..
    } = &children[4].kind
    else {
        panic!("expected root, got {:?}", children[4].kind);
    };
    assert!(matches!(&degree.kind, NodeKind::Number { text, .. } if text == "3"));

    let parsed = parse("x_i^2 + f''(x) + sin(x)");
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 7);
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
    let NodeKind::Scripts { superscript, .. } = &children[2].kind else {
        panic!("expected prime scripts");
    };
    assert!(
        matches!(superscript.as_deref().map(|node| &node.kind), Some(NodeKind::Row { children }) if children.len() == 2)
    );
    assert!(matches!(&children[3].kind, NodeKind::Fenced { .. }));
    let NodeKind::OperatorName { name, .. } = &children[5].kind else {
        panic!("expected operator name, got {:?}", children[5].kind);
    };
    assert_eq!(name, "sin");
    assert!(matches!(&children[6].kind, NodeKind::Fenced { .. }));
}

#[test]
fn asciimath_parses_greek_symbols_and_unknown_word_split() {
    let parsed = parse("alpha + beta <= oo");
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 5);
    assert!(
        matches!(&children[0].kind, NodeKind::Identifier { text, variant: MathVariant::Italic, .. } if text == "α")
    );
    assert!(matches!(&children[2].kind, NodeKind::Identifier { text, .. } if text == "β"));
    assert!(
        matches!(&children[3].kind, NodeKind::Operator { symbol, role: MathRole::Relation, .. } if symbol == "≤")
    );
    assert!(matches!(&children[4].kind, NodeKind::Operator { symbol, .. } if symbol == "∞"));

    let parsed = parse("ab + xy");
    assert_eq!(parsed.losses.len(), 2);
    assert!(
        parsed
            .losses
            .iter()
            .all(|loss| loss.code == "identifier_split")
    );
    assert!(
        parsed
            .losses
            .iter()
            .all(|loss| loss.kind == LossKind::ApproximatedHint)
    );
    let children = root_children(&parsed.document.expression);
    let first = &children[0];
    assert!(matches!(&first.kind, NodeKind::Row { children } if children.len() == 2));
}

#[test]
fn asciimath_maps_sup_and_sub_words_to_relations() {
    let parsed = parse("a sup b sub c");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 5);
    for (index, symbol) in [(1, "⊃"), (3, "⊂")] {
        assert!(
            matches!(
                &children[index].kind,
                NodeKind::Operator {
                    symbol: actual,
                    role: MathRole::Relation,
                    ..
                } if actual == symbol
            ),
            "expected relation {symbol} at child {index}, got {:?}",
            children[index].kind
        );
    }
}

#[test]
fn asciimath_maps_extra_dialect_symbols_and_signs() {
    let parsed = parse("a ox b lt= c gt= d");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 7);
    for (index, symbol, role) in [
        (1, "⊗", MathRole::Binary),
        (3, "≤", MathRole::Relation),
        (5, "≥", MathRole::Relation),
    ] {
        assert!(
            matches!(
                &children[index].kind,
                NodeKind::Operator { symbol: actual, role: actual_role, .. }
                    if actual == symbol && *actual_role == role
            ),
            "unexpected operator at {index}: {:?}",
            children[index].kind
        );
    }

    let parsed = parse("a ** b *** c");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 5);
    assert!(matches!(
        &children[1].kind,
        NodeKind::Operator { symbol, .. } if symbol == "∗"
    ));
    assert!(matches!(
        &children[3].kind,
        NodeKind::Operator { symbol, .. } if symbol == "⋆"
    ));

    let parsed = parse("x^-1 + a/-b");
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 3);
    let NodeKind::Scripts {
        superscript: Some(superscript),
        ..
    } = &children[0].kind
    else {
        panic!("expected scripted negative exponent");
    };
    let NodeKind::Row {
        children: sup_children,
    } = &superscript.kind
    else {
        panic!("expected negative exponent row");
    };
    assert!(matches!(
        &sup_children[0].kind,
        NodeKind::RoleOverride { role: MathRole::Ordinary, body }
            if matches!(&body.kind, NodeKind::Operator { symbol, .. } if symbol == "−")
    ));
    let NodeKind::Fraction { denominator, .. } = &children[2].kind else {
        panic!("expected fraction");
    };
    let NodeKind::Row {
        children: den_children,
    } = &denominator.kind
    else {
        panic!("expected denominator row");
    };
    assert!(matches!(
        &den_children[0].kind,
        NodeKind::RoleOverride { role: MathRole::Ordinary, body }
            if matches!(&body.kind, NodeKind::Operator { symbol, .. } if symbol == "−")
    ));

    let parsed = parse("sqrt -x");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Radical { radicand, .. } = &children[0].kind else {
        panic!("expected signed radical");
    };
    let NodeKind::Row {
        children: rad_children,
    } = &radicand.kind
    else {
        panic!("expected radical row");
    };
    assert!(matches!(
        &rad_children[0].kind,
        NodeKind::RoleOverride {
            role: MathRole::Ordinary,
            ..
        }
    ));

    let parsed = parse("varepsilon + epsilon");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(&children[0].kind, NodeKind::Identifier { text, .. } if text == "ɛ"));
    assert!(matches!(&children[2].kind, NodeKind::Identifier { text, .. } if text == "ϵ"));

    let parsed = parse("/_\\ + frown + diamond + square");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    for (index, symbol) in [(0, "△"), (2, "⌢"), (4, "⋄"), (6, "□")] {
        assert!(
            matches!(&children[index].kind, NodeKind::Operator { symbol: actual, .. } if actual == symbol),
            "unexpected symbol at {index}: {:?}",
            children[index].kind
        );
    }

    let parsed = parse("|__ + __| + |~ + ~|");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    for (index, symbol) in [(0, "⌊"), (2, "⌋"), (4, "⌈"), (6, "⌉")] {
        assert!(
            matches!(&children[index].kind, NodeKind::Operator { symbol: actual, .. } if actual == symbol),
            "unexpected fence symbol at {index}: {:?}",
            children[index].kind
        );
    }

    let parsed = parse("a /_ b + c /_\\ d");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    for (index, symbol) in [(1, "∠"), (5, "△")] {
        assert!(
            matches!(&children[index].kind, NodeKind::Operator { symbol: actual, .. } if actual == symbol),
            "unexpected slash symbol at {index}: {:?}",
            children[index].kind
        );
    }

    let parsed = parse(r"a \\ b + a setminus b");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    for (index, symbol) in [(1, "∖"), (3, "+"), (5, "∖")] {
        assert!(
            matches!(&children[index].kind, NodeKind::Operator { symbol: actual, .. } if actual == symbol),
            "unexpected setminus at {index}: {:?}",
            children[index].kind
        );
    }

    let parsed = parse("a quad b qquad c");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    assert!(
        matches!(&children[1].kind, NodeKind::Space { em } if (*em - 1.0).abs() < f64::EPSILON)
    );
    assert!(
        matches!(&children[3].kind, NodeKind::Space { em } if (*em - 2.0).abs() < f64::EPSILON)
    );

    let parsed = parse("sqrt _|_ + x^__|");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Radical { radicand, .. } = &children[0].kind else {
        panic!("expected bottom radical");
    };
    let radicand = unwrap_single_row(radicand);
    assert!(matches!(&radicand.kind, NodeKind::Operator { symbol, .. } if symbol == "⊥"));
    let NodeKind::Scripts {
        superscript: Some(superscript),
        ..
    } = &children[2].kind
    else {
        panic!("expected floor superscript");
    };
    assert!(matches!(&superscript.kind, NodeKind::Operator { symbol, .. } if symbol == "⌋"));
}

#[test]
fn asciimath_preserves_semantic_fences_in_operands() {
    let parsed = parse("sqrt|x| + x^|y| + frac|a| |b|");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Radical { radicand, .. } = &children[0].kind else {
        panic!("expected radical");
    };
    let radicand = unwrap_single_row(radicand);
    assert!(
        matches!(&radicand.kind, NodeKind::Fenced { left, right, .. }
        if left.glyph == Some('|') && right.glyph == Some('|'))
    );
    let NodeKind::Scripts {
        superscript: Some(superscript),
        ..
    } = &children[2].kind
    else {
        panic!("expected scripted abs fence");
    };
    let superscript = unwrap_single_row(superscript);
    assert!(
        matches!(&superscript.kind, NodeKind::Fenced { left, right, .. }
        if left.glyph == Some('|') && right.glyph == Some('|'))
    );
    let NodeKind::Fraction {
        numerator,
        denominator,
    } = &children[4].kind
    else {
        panic!("expected fraction");
    };
    let numerator = unwrap_single_row(numerator);
    let denominator = unwrap_single_row(denominator);
    assert!(
        matches!(&numerator.kind, NodeKind::Fenced { left, right, .. }
        if left.glyph == Some('|') && right.glyph == Some('|'))
    );
    assert!(
        matches!(&denominator.kind, NodeKind::Fenced { left, right, .. }
        if left.glyph == Some('|') && right.glyph == Some('|'))
    );
}

#[test]
fn asciimath_does_not_steal_script_like_symbols_after_terms() {
    let parsed = parse("a ^^ b ^^^ c _|_ d __| e");
    assert!(parsed.losses.is_empty());
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 9);
    for (index, symbol) in [(1, "∧"), (3, "⋀"), (5, "⊥"), (7, "⌋")] {
        assert!(
            matches!(&children[index].kind, NodeKind::Operator { symbol: actual, .. } if actual == symbol),
            "unexpected symbol at {index}: {:?}",
            children[index].kind
        );
    }
}

#[test]
fn asciimath_keeps_abs_fences_out_of_matrix_detection() {
    let parsed = parse("(|a|,|b|)");
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 1);
    let NodeKind::Fenced {
        left, right, body, ..
    } = &children[0].kind
    else {
        panic!("expected ordinary fence, got {:?}", children[0].kind);
    };
    assert_eq!(left.glyph, Some('('));
    assert_eq!(right.glyph, Some(')'));
    let NodeKind::Row {
        children: body_children,
    } = &body.kind
    else {
        panic!("expected row inside fence");
    };
    assert_eq!(body_children.len(), 3);
    assert!(matches!(&body_children[0].kind, NodeKind::Fenced { .. }));
    assert!(matches!(&body_children[2].kind, NodeKind::Fenced { .. }));

    let parsed = parse("|:x:|");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Fenced { left, right, .. } = &children[0].kind else {
        panic!("expected |-group fence");
    };
    assert_eq!(left.glyph, Some('|'));
    assert_eq!(right.glyph, Some('|'));
}

#[test]
fn asciimath_parses_fences_matrices_and_cases() {
    let parsed = parse("[[a,b,|,c],[d,e,|,f]]");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid {
        kind,
        rows,
        augment,
        ..
    } = &children[0].kind
    else {
        panic!("expected matrix, got {:?}", children[0].kind);
    };
    assert!(matches!(
        kind,
        GridKind::Matrix {
            left: Some('['),
            right: Some(']')
        }
    ));
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].len(), 3);
    assert_eq!(*augment, Some(2));

    let parsed = parse("((a,b),(c,d))");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid { kind, .. } = &children[0].kind else {
        panic!("expected matrix, got {:?}", children[0].kind);
    };
    assert!(matches!(
        kind,
        GridKind::Matrix {
            left: Some('('),
            right: Some(')')
        }
    ));

    let parsed = parse("{(x, x >= 0),(-x, x < 0):}");
    let children = root_children(&parsed.document.expression);
    let NodeKind::Grid { kind, rows, .. } = &children[0].kind else {
        panic!("expected cases, got {:?}", children[0].kind);
    };
    assert!(matches!(kind, GridKind::Cases { display: false }));
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].len(), 2);

    for (input, left, right) in [
        ("|x|", '|', '|'),
        ("||x||", '‖', '‖'),
        ("(:x:)", '⟨', '⟩'),
        ("floor(x)", '⌊', '⌋'),
        ("ceil(x)", '⌈', '⌉'),
        ("abs(x)", '|', '|'),
        ("norm(x)", '‖', '‖'),
    ] {
        let parsed = parse(input);
        let children = root_children(&parsed.document.expression);
        let NodeKind::Fenced {
            left: l, right: r, ..
        } = &children[0].kind
        else {
            panic!("expected fence for {input}: {:?}", children[0].kind);
        };
        assert_eq!(l.glyph, Some(left), "{input}");
        assert_eq!(r.glyph, Some(right), "{input}");
    }
}

#[test]
fn asciimath_parses_commands_accents_styles_text_and_colors() {
    let parsed = parse(r#"hat(x) + vec(v) + bar(z) + obrace(a+b) + ubrace(c)_(d) + cancel(t)"#);
    let children = root_children(&parsed.document.expression);
    assert_eq!(children.len(), 11);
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
            accent: AccentSpec::ArrowAbove,
            ..
        }
    ));
    assert!(matches!(
        &children[4].kind,
        NodeKind::Accent {
            accent: AccentSpec::Overline,
            ..
        }
    ));
    assert!(matches!(
        &children[6].kind,
        NodeKind::Brace { over: true, .. }
    ));
    assert!(matches!(&children[8].kind, NodeKind::Scripts { .. }));
    assert!(matches!(&children[10].kind, NodeKind::Strike { .. }));

    let parsed = parse(r#"color(red)(x+1) + bb "Ab" + text(hello world) + "hi""#);
    let children = root_children(&parsed.document.expression);
    let NodeKind::Color { color, .. } = &children[0].kind else {
        panic!("expected color");
    };
    assert_eq!((color.r, color.g, color.b, color.a), (255, 0, 0, 255));
    let NodeKind::Style { variant, body } = &children[2].kind else {
        panic!("expected style, got {:?}", children[2].kind);
    };
    assert_eq!(*variant, MathVariant::Bold);
    assert!(matches!(&body.kind, NodeKind::Row { children } if children.len() == 2));
    assert!(matches!(&children[4].kind, NodeKind::Text { text } if text == "hello world"));
    assert!(matches!(&children[6].kind, NodeKind::Text { text } if text == "hi"));

    let parsed = parse("frac(a)(b) + binom(n)(k) + overset(x)(=) + underset(y)(~)");
    let children = root_children(&parsed.document.expression);
    assert!(matches!(&children[0].kind, NodeKind::Fraction { .. }));
    assert!(matches!(&children[2].kind, NodeKind::Fenced { .. }));
    assert!(matches!(&children[4].kind, NodeKind::Over { .. }));
    assert!(matches!(&children[6].kind, NodeKind::Under { .. }));
}

#[test]
fn asciimath_reports_diagnostics_and_limits() {
    for (input, code) in [
        ("(", "asciimath_unclosed"),
        ("|", "asciimath_unclosed"),
        (")", "asciimath_unexpected_token"),
        ("sqrt", "asciimath_missing_operand"),
        ("x^", "asciimath_missing_operand"),
        ("x^2^3", "asciimath_duplicate_script"),
        ("a/b/c", "asciimath_ambiguous"),
        ("\\frac{a}{b}", "asciimath_unsupported"),
        ("color(nope)(x)", "asciimath_invalid_color"),
        ("x )", "asciimath_unexpected_token"),
        ("x # y", "asciimath_unknown_character"),
        ("id(x)", "asciimath_unsupported"),
        ("[[a,,b]]", "asciimath_invalid_matrix"),
    ] {
        let error = parse_with_format(
            input.as_bytes(),
            InputFormat::AsciiMath,
            &ParseOptions::default(),
            &InputLimits::default(),
        )
        .map(|parsed| panic!("{input:?} unexpectedly parsed: {parsed:?}"))
        .unwrap_err();
        assert_eq!(error.code, code, "input {input:?}: {error:?}");
        assert_eq!(error.format, Some(InputFormat::AsciiMath));
        assert!(error.span.is_some(), "missing span for {input:?}");
    }

    let limits = InputLimits {
        max_input_bytes: 4,
        ..InputLimits::default()
    };
    let error = parse_with_format(
        b"x + y",
        InputFormat::AsciiMath,
        &ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");

    let limits = InputLimits {
        max_depth: 2,
        ..InputLimits::default()
    };
    let error = parse_with_format(
        b"((((x))))",
        InputFormat::AsciiMath,
        &ParseOptions::default(),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code, "resource_limit");
}

#[test]
fn asciimath_errors_have_byte_spans_and_document_spans_cover_nodes() {
    let error = parse_err("sqrt");
    assert_eq!(error.span.map(|span| (span.start, span.end)), Some((0, 4)));
    let error = parse_err("x + #");
    assert!(error.span.is_some());

    let input = "sum_(i=1)^n i^2 + sqrt(x)";
    let parsed = parse(input);
    let mut nodes = Vec::new();
    parsed
        .document
        .expression
        .visit(&mut |node| nodes.push(node));
    assert!(!nodes.is_empty());
    for node in nodes {
        let span = node.span.unwrap();
        assert!(span.start <= span.end);
        assert!(span.end <= input.len());
        assert!(
            parsed
                .document
                .source_map
                .iter()
                .any(|entry| entry.node_id == node.id && entry.span == span)
        );
    }
    parsed.document.validate().unwrap();
}

#[test]
fn asciimath_handles_extension_bindings() {
    let parsed = parse("a coloneqq b eqqcolon c dblcolon d");
    let children = root_children(&parsed.document.expression);
    let symbols: Vec<&str> = children
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Operator { symbol, .. } => Some(symbol.as_str()),
            _ => None,
        })
        .collect();
    assert!(symbols.contains(&"≔"));
    assert!(symbols.contains(&"≕"));
    assert!(symbols.contains(&"∷"));
    assert!(parsed.losses.is_empty());
}

#[test]
fn asciimath_direct_parse_rejects_invalid_utf8() {
    let error = AsciiMathFrontend
        .parse(
            &[0xff, 0xfe],
            &ParseOptions::default(),
            &InputLimits::default(),
        )
        .unwrap_err();
    assert_eq!(error.code, "invalid_utf8");
    assert_eq!(error.format, Some(InputFormat::AsciiMath));
}
