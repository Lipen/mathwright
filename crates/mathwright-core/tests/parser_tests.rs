//! Parser tests for the supported TeX subset and error model.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_core::ir::{
    AccentKind, AtomClass, EnvKind, Expr, FracKind, LimitsMode, PhantomMode, SmashMode,
};
use mathwright_core::{Limits, MathStyle, MathwrightError, lower_ir_to_expr, parse};

fn parse_ok(tex: &str) -> Expr {
    let document = parse(tex, &Limits::default())
        .unwrap_or_else(|error| panic!("parse failed for {tex:?}: {error}"));
    lower_ir_to_expr(&document, &Limits::default())
        .unwrap_or_else(|error| panic!("IR lowering failed for {tex:?}: {error}"))
}

fn row(atoms: Vec<Expr>) -> Expr {
    Expr::Row { atoms }
}

#[test]
fn parses_empty_and_single_letter() {
    assert_eq!(parse_ok(""), row(vec![]));
    assert_eq!(
        parse_ok("x"),
        row(vec![Expr::Symbol {
            ch: 'x',
            class: AtomClass::Ord,
            style: MathStyle::Italic,
        }])
    );
}

#[test]
fn lowercase_greek_commands_are_italic_and_uppercase_are_upright() {
    assert_eq!(
        parse_ok(r"\pi"),
        row(vec![Expr::Symbol {
            ch: 'π',
            class: AtomClass::Ord,
            style: MathStyle::Italic,
        }])
    );
    assert_eq!(
        parse_ok(r"\Pi"),
        row(vec![Expr::Symbol {
            ch: 'Π',
            class: AtomClass::Ord,
            style: MathStyle::Roman,
        }])
    );
}

#[test]
fn parses_fraction_and_scripts() {
    let expr = parse_ok(r"\frac{a+b}{c}");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    assert_eq!(atoms.len(), 1);
    match &atoms[0] {
        Expr::Frac { num, den, kind, .. } => {
            assert_eq!(*kind, FracKind::Normal);
            assert!(matches!(**num, Expr::Row { .. }));
            assert!(matches!(**den, Expr::Row { .. }));
        }
        other => panic!("expected frac, got {other:?}"),
    }

    let expr = parse_ok("x_i^2");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    match &atoms[0] {
        Expr::Scripts {
            sup, sub, limits, ..
        } => {
            assert!(sup.is_some());
            assert!(sub.is_some());
            assert_eq!(*limits, LimitsMode::Auto);
        }
        other => panic!("expected scripts, got {other:?}"),
    }
}

#[test]
fn parses_primes_and_limits_override() {
    let expr = parse_ok("f''(x)");
    let text = format!("{expr:?}");
    assert!(text.contains("Scripts"), "{text}");
    assert!(text.contains('\u{2032}'), "{text}");

    let expr = parse_ok(r"\sum\limits_{i=1}^{n} i");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    let Expr::Scripts { base, limits, .. } = &atoms[0] else {
        panic!("expected scripts, got {:?}", atoms[0]);
    };
    assert_eq!(*limits, LimitsMode::Forced);
    assert!(matches!(
        **base,
        Expr::BigOp {
            op: '∑',
            default_limits: true
        }
    ));
}

#[test]
fn parses_operator_classes_and_demotes_unary_bin() {
    let expr = parse_ok("-x");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    assert_eq!(atoms[0].class(), AtomClass::Ord);

    let expr = parse_ok(r"\sin x \le y");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    assert_eq!(atoms[0].class(), AtomClass::Op);
    assert_eq!(atoms[2].class(), AtomClass::Rel);
}

#[test]
fn parses_infix_fractions() {
    let document = parse(r"a \over b", &Limits::default()).unwrap();
    let mathwright_core::NodeKind::Row { children } = &document.expression.kind else {
        panic!("expected row");
    };
    assert!(matches!(
        &children[0].kind,
        mathwright_core::NodeKind::Fraction { .. }
    ));
    assert_eq!(children[0].presentation.bar, Some(true));
    assert_eq!(children[0].presentation.thickness, None);
    assert_eq!(children[0].presentation.display, None);

    let document = parse(r"n \choose k", &Limits::default()).unwrap();
    let mathwright_core::NodeKind::Row { children } = &document.expression.kind else {
        panic!("expected row");
    };
    let mathwright_core::NodeKind::Fenced {
        left, right, body, ..
    } = &children[0].kind
    else {
        panic!("expected fenced choose");
    };
    assert_eq!(left.glyph, Some('('));
    assert_eq!(right.glyph, Some(')'));
    assert!(matches!(
        &body.kind,
        mathwright_core::NodeKind::Fraction { .. }
    ));
    assert_eq!(body.presentation.bar, Some(false));
    assert_eq!(body.presentation.display, None);

    let document = parse(r"{a \over b}", &Limits::default()).unwrap();
    let mathwright_core::NodeKind::Row { children } = &document.expression.kind else {
        panic!("expected row");
    };
    let mathwright_core::NodeKind::Row { children: inner } = &children[0].kind else {
        panic!("expected grouped row");
    };
    assert!(matches!(
        &inner[0].kind,
        mathwright_core::NodeKind::Fraction { .. }
    ));
    assert_eq!(inner[0].presentation.bar, Some(true));
}

#[test]
fn parses_radicals_delimiters_and_accents() {
    let expr = parse_ok(r"\sqrt[3]{x^3}");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    assert!(matches!(
        &atoms[0],
        Expr::Radical {
            degree: Some(_),
            ..
        }
    ));

    let Expr::Row { atoms } = parse_ok(r"\left(\frac{a}{b}\right)^2") else {
        panic!("expected row");
    };
    assert!(
        matches!(&atoms[0], Expr::Scripts { base, .. } if matches!(**base, Expr::Delim { .. }))
    );

    let Expr::Row { atoms } = parse_ok(r"\widehat{abc}") else {
        panic!("expected row");
    };
    assert!(matches!(
        &atoms[0],
        Expr::Accent {
            kind: AccentKind::StretchAbove(_),
            ..
        }
    ));

    let Expr::Row { atoms } = parse_ok(r"\Biggl\{ x \biggr\}") else {
        panic!("expected row");
    };
    assert!(matches!(atoms[0], Expr::FixedDelim { scale, .. } if (scale - 3.0).abs() < 1e-9));
}

#[test]
fn parses_environments() {
    let expr = parse_ok(r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    match &atoms[0] {
        Expr::Environment { kind, rows, .. } => {
            assert_eq!(
                *kind,
                EnvKind::Matrix {
                    left: Some('('),
                    right: Some(')')
                }
            );
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].len(), 2);
        }
        other => panic!("expected environment, got {other:?}"),
    }

    let expr = parse_ok(r"\begin{array}{lcr} a & b & c \\ d & e & f \end{array}");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    assert!(
        matches!(&atoms[0], Expr::Environment { kind: EnvKind::Array, rows, .. } if rows.len() == 2)
    );

    let expr = parse_ok(r"\begin{alignedat}{2} a &= b & c &= d \\ e &= f & g &= h \end{alignedat}");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    assert!(matches!(
        &atoms[0],
        Expr::Environment {
            kind: EnvKind::AlignedAt { columns: 2 },
            rows,
            ..
        } if rows.len() == 2 && rows[0].len() == 4
    ));

    let expr = parse_ok(r"\substack{a \\ b \\ c}");
    let Expr::Row { atoms } = expr else {
        panic!("expected row");
    };
    assert!(matches!(
        &atoms[0],
        Expr::Environment {
            kind: EnvKind::Substack,
            rows,
            ..
        } if rows.len() == 3
    ));
}

#[test]
fn parses_text_font_styles_and_misc_commands() {
    let Expr::Row { atoms } = parse_ok(r"\text{hello \alpha} + \mathbf{x}") else {
        panic!("expected row");
    };
    match &atoms[0] {
        Expr::Text { value, .. } => assert_eq!(value, "hello \\alpha"),
        other => panic!("expected text, got {other:?}"),
    }
    assert!(matches!(
        &atoms[2],
        Expr::FontStyle {
            style: MathStyle::Bold,
            ..
        }
    ));

    let Expr::Row { atoms } = parse_ok(r"\phantom{x}\smash[t]{y}") else {
        panic!("expected row");
    };
    assert!(matches!(
        &atoms[0],
        Expr::Phantom {
            mode: PhantomMode::Full,
            ..
        }
    ));
    assert!(matches!(
        &atoms[1],
        Expr::Smash {
            mode: SmashMode::Top,
            ..
        }
    ));

    let Expr::Row { atoms } = parse_ok(r"\boxed{x}\cancel{y}\textcolor{red}{z}") else {
        panic!("expected row");
    };
    assert!(matches!(&atoms[0], Expr::Boxed { .. }));
    assert!(matches!(&atoms[1], Expr::Cancel { .. }));
    assert!(matches!(&atoms[2], Expr::Color { .. }));
}

#[test]
fn parses_style_switches_as_boundaries() {
    let Expr::Row { atoms } = parse_ok(r"\displaystyle \frac{a}{b}") else {
        panic!("expected row");
    };
    let Expr::SizeMode { body, display, .. } = &atoms[0] else {
        panic!("expected size mode, got {:?}", atoms[0]);
    };
    assert!(*display);
    assert!(matches!(**body, Expr::Row { .. }));

    let Expr::Row { atoms } = parse_ok(r"x^{\scriptstyle y}") else {
        panic!("expected row");
    };
    assert!(matches!(&atoms[0], Expr::Scripts { .. }));
}

#[test]
fn error_offsets_and_codes_are_precise() {
    match parse(r"\frac{a}{b", &Limits::default()) {
        Err(MathwrightError::Parse { offset, .. }) => assert_eq!(offset, 8),
        other => panic!("expected unclosed group parse error, got {other:?}"),
    }
    match parse("x}", &Limits::default()) {
        Err(MathwrightError::Parse { offset, .. }) => assert_eq!(offset, 1),
        other => panic!("expected unexpected brace error, got {other:?}"),
    }
    match parse(r"\unknowncommand{x}", &Limits::default()) {
        Err(MathwrightError::Unsupported {
            command, offset, ..
        }) => {
            assert_eq!(command, "unknowncommand");
            assert_eq!(offset, 0);
        }
        other => panic!("expected unsupported command error, got {other:?}"),
    }
    match parse(r"x^\frac{1}{2}^", &Limits::default()) {
        Err(MathwrightError::Parse { message, .. }) => {
            assert!(message.contains("double superscript"), "{message}");
        }
        other => panic!("expected double superscript, got {other:?}"),
    }
    match parse("a^", &Limits::default()) {
        Err(MathwrightError::Parse { message, .. }) => {
            assert!(message.contains("missing argument"), "{message}");
        }
        other => panic!("expected missing argument, got {other:?}"),
    }
    match parse(r"\left( a", &Limits::default()) {
        Err(MathwrightError::Parse { message, .. }) => {
            assert!(message.contains("matching \\right"), "{message}");
        }
        other => panic!("expected unmatched left, got {other:?}"),
    }
    match parse(r"\begin{matrix} a", &Limits::default()) {
        Err(MathwrightError::Parse { message, .. }) => {
            assert!(message.contains("unclosed"), "{message}");
        }
        other => panic!("expected unclosed environment, got {other:?}"),
    }
    match parse(r"\begin{matrix} a \end{pmatrix}", &Limits::default()) {
        Err(MathwrightError::Parse { message, .. }) => {
            assert!(message.contains("ended by"), "{message}");
        }
        other => panic!("expected mismatched environment, got {other:?}"),
    }
    match parse("α", &Limits::default()) {
        Err(MathwrightError::Parse { message, .. }) => {
            assert!(message.contains("Unicode"), "{message}");
        }
        other => panic!("expected unicode rejection, got {other:?}"),
    }
}

#[test]
fn enforces_input_and_depth_limits() {
    let limits = Limits {
        max_input_bytes: 4,
        ..Limits::default()
    };
    match parse("x+y+z", &limits) {
        Err(MathwrightError::ResourceLimit {
            kind,
            limit,
            actual,
        }) => {
            assert!(format!("{kind:?}").contains("InputBytes"));
            assert_eq!(limit, 4);
            assert_eq!(actual, 5);
        }
        other => panic!("expected input limit, got {other:?}"),
    }

    let limits = Limits {
        max_recursion_depth: 4,
        ..Limits::default()
    };
    let deep = format!("{}x{}", "{".repeat(10), "}".repeat(10));
    match parse(&deep, &limits) {
        Err(MathwrightError::ResourceLimit { kind, .. }) => {
            assert!(format!("{kind:?}").contains("RecursionDepth"));
        }
        other => panic!("expected depth limit, got {other:?}"),
    }
}

#[test]
fn parses_corpus_showcase_formulas() {
    let formulas = [
        r"e^{i\pi} + 1 = 0",
        r"\frac{a}{b} = \sqrt{x^2 + y^2}",
        r"\lim_{x \to 0} \frac{\sin x}{x} = 1",
        r"\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}",
        r"\prod_{k=1}^{n} k = n! \quad \int_0^1 x^2 \, dx = \frac{1}{3} \quad \oint_C \mathbf{F} \cdot d\mathbf{r}",
        r"\left(\frac{a}{b}\right)^2 = \frac{a^2}{b^2} \quad \left[\frac{1}{x}\right]_{x=2}^{4} \quad \left\{\frac{x}{y}\right\}",
        r"\Bigl(\frac{a}{b}\Bigr) \quad \biggl\{ x \biggr\} \quad \left\langle x \right\rangle \quad \left\| v \right\|",
        r"\sqrt[3]{x^3} \quad \binom{n}{k} = \frac{n!}{k!(n-k)!} \quad {a \choose b}",
        r"\boxed{x+1} \quad \cancel{x} \quad \phantom{x}y \quad f(x) = \begin{cases} x^2 & x \ge 0 \\ -x & x < 0 \end{cases}",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\begin{array}{lcr} a & b & c \\ d & e & f \end{array}",
        r"\begin{aligned} a &= b + c \\ d &= e \end{aligned}",
        r"\overbrace{a+b+c}^{\text{sum}} \quad \underbrace{x+y+z}_{\text{three}}",
        r"\overset{!}{=} \quad \underset{x}{\max} \quad \stackrel{\text{def}}{=} \quad \overline{a+b+c} \quad \underline{a+b+c}",
        r"\hat{x} \quad \widehat{abc} \quad \tilde{a} \quad \widetilde{abc} \quad \vec{v} \quad \dot{x} \quad \ddot{x}",
        r"\mathbb{R} \subseteq \mathbb{C} \quad \mathcal{F}(x) \quad \mathfrak{g}(x) \quad \mathrm{d}x \quad \mathbf{v} \quad \mathit{x}",
        r"\operatorname{rank}(A) \quad \sin x \quad \cos y \quad \tan z \quad \log_2 n \quad \bmod \quad \pmod{n}",
        r"\displaystyle \frac{a}{b} \quad \textstyle \frac{a}{b} \quad \text{distance} = v \cdot t \quad a \, b \; c \quad d \quad e",
        r"\sum\limits_{i=1}^{n} x_i \quad \sum\nolimits_{i=1}^{n} x_i \quad \int\limits_0^1 x\,dx \quad \int\nolimits_0^1 x\,dx",
    ];
    for formula in formulas {
        let expr = parse_ok(formula);
        assert!(format!("{expr:?}").starts_with("Row") || matches!(expr, Expr::Row { .. }));
    }
}

#[test]
fn parses_named_and_hex_colors() {
    use mathwright_scene::Color;
    let Expr::Row { atoms } = parse_ok(r"\textcolor{#abc}{x}") else {
        panic!("expected row");
    };
    match &atoms[0] {
        Expr::Color { color, .. } => assert_eq!(*color, Color::rgb(0xAA, 0xBB, 0xCC)),
        other => panic!("expected color, got {other:?}"),
    }
    let Expr::Row { atoms } = parse_ok(r"\textcolor{#11223344}{x}") else {
        panic!("expected row");
    };
    match &atoms[0] {
        Expr::Color { color, .. } => {
            assert_eq!(*color, Color::rgba(0x11, 0x22, 0x33, 0x44));
        }
        other => panic!("expected color, got {other:?}"),
    }
    let Expr::Row { atoms } = parse_ok(r"\textcolor{teal}{x}") else {
        panic!("expected row");
    };
    match &atoms[0] {
        Expr::Color { color, .. } => assert_eq!(*color, Color::rgb(0x00, 0x80, 0x80)),
        other => panic!("expected color, got {other:?}"),
    }
    match parse(r"\textcolor{nope}{x}", &Limits::default()) {
        Err(MathwrightError::Parse { message, .. }) => {
            assert!(message.contains("unknown color"), "{message}");
        }
        other => panic!("expected unknown color error, got {other:?}"),
    }
}

fn row_children(document: &mathwright_core::MathIrDocument) -> &[mathwright_core::IrNode] {
    match &document.expression.kind {
        mathwright_core::NodeKind::Row { children } => children,
        other => panic!("expected row, got {other:?}"),
    }
}

#[test]
fn parses_boxes_cancels_and_bold_symbol() {
    let document = parse(r"\fbox{x+1}", &Limits::default()).unwrap();
    let frame = &row_children(&document)[0];
    assert!(matches!(
        &frame.kind,
        mathwright_core::NodeKind::Frame {
            background: None,
            padding: None,
            border: true,
            ..
        }
    ));
    assert_eq!(frame.span.unwrap().start, 0);
    assert_eq!(frame.span.unwrap().end, r"\fbox{x+1}".len());
    assert!(
        document
            .source_map
            .iter()
            .any(|entry| entry.node_id == frame.id)
    );

    let document = parse(r"\colorbox{#11223344}{x}", &Limits::default()).unwrap();
    let frame = &row_children(&document)[0];
    match &frame.kind {
        mathwright_core::NodeKind::Frame {
            background,
            padding,
            border,
            ..
        } => {
            assert_eq!(
                *background,
                Some(mathwright_core::IrColor::rgba(0x11, 0x22, 0x33, 0x44))
            );
            assert_eq!(*padding, Some(0.12));
            assert!(!*border);
        }
        other => panic!("expected frame, got {other:?}"),
    }

    let document = parse(r"\bcancel{x}\xcancel{y}\cancel{z}", &Limits::default()).unwrap();
    let children = row_children(&document);
    assert!(matches!(
        &children[0].kind,
        mathwright_core::NodeKind::Strike {
            kind: mathwright_ir::StrikeKind::Reverse,
            ..
        }
    ));
    assert!(matches!(
        &children[1].kind,
        mathwright_core::NodeKind::Strike {
            kind: mathwright_ir::StrikeKind::Cross,
            ..
        }
    ));
    assert!(matches!(
        &children[2].kind,
        mathwright_core::NodeKind::Strike {
            kind: mathwright_ir::StrikeKind::Single,
            ..
        }
    ));
    assert!(children[0].span.is_some());
    assert!(children[1].span.is_some());

    let document = parse(r"\boldsymbol{x+y}", &Limits::default()).unwrap();
    let style = &row_children(&document)[0];
    assert!(matches!(
        &style.kind,
        mathwright_core::NodeKind::Style {
            variant: mathwright_ir::MathVariant::BoldItalic,
            ..
        }
    ));
    assert_eq!(style.span.unwrap().start, 0);
}

#[test]
fn parses_cfrac_and_genfrac_variants() {
    let document = parse(r"\cfrac[l]{a}{b}", &Limits::default()).unwrap();
    let frac = &row_children(&document)[0];
    assert!(matches!(
        &frac.kind,
        mathwright_core::NodeKind::Fraction { .. }
    ));
    assert_eq!(frac.presentation.bar, Some(true));
    assert_eq!(frac.presentation.display, Some(true));
    assert_eq!(
        frac.presentation.align,
        Some(mathwright_core::Alignment::Left)
    );

    let document = parse(r"\cfrac[r]{a}{b}\cfrac{a}{b}", &Limits::default()).unwrap();
    let children = row_children(&document);
    assert_eq!(
        children[0].presentation.align,
        Some(mathwright_core::Alignment::Right)
    );
    assert_eq!(
        children[1].presentation.align,
        Some(mathwright_core::Alignment::Center)
    );

    let document = parse(r"\genfrac{[}{]}{0pt}{1}{a}{b}", &Limits::default()).unwrap();
    let fenced = &row_children(&document)[0];
    let mathwright_core::NodeKind::Fenced {
        left, right, body, ..
    } = &fenced.kind
    else {
        panic!("expected fenced fraction, got {:?}", fenced.kind);
    };
    assert_eq!(left.glyph, Some('['));
    assert_eq!(right.glyph, Some(']'));
    assert!(matches!(
        &body.kind,
        mathwright_core::NodeKind::Fraction { .. }
    ));
    assert_eq!(body.presentation.bar, Some(false));
    assert_eq!(body.presentation.thickness, Some(0.0));
    assert_eq!(body.presentation.display, Some(false));

    let document = parse(r"\genfrac{}{}{}{}{a}{b}", &Limits::default()).unwrap();
    let frac = &row_children(&document)[0];
    assert!(matches!(
        &frac.kind,
        mathwright_core::NodeKind::Fraction { .. }
    ));
    assert_eq!(frac.presentation.bar, Some(true));
    assert_eq!(frac.presentation.thickness, None);
    assert_eq!(frac.presentation.display, None);

    let document = parse(r"\genfrac{}{}{1pt}{2}{a}{b}", &Limits::default()).unwrap();
    let wrapper = &row_children(&document)[0];
    let mathwright_core::NodeKind::SizeMode {
        body,
        display,
        script_level,
        ..
    } = &wrapper.kind
    else {
        panic!("expected size mode, got {:?}", wrapper.kind);
    };
    assert!(!*display);
    assert_eq!(*script_level, 1);
    assert!(body.span.is_some());
    assert!(matches!(
        &body.kind,
        mathwright_core::NodeKind::Fraction { .. }
    ));
    assert!(
        body.presentation
            .thickness
            .is_some_and(|value| (value - 0.1).abs() < 1e-12)
    );
    assert_eq!(body.presentation.display, Some(false));
    assert!(wrapper.span.is_some());
}

#[test]
fn parses_middle_delimiters_and_angle_aliases() {
    let document = parse(
        r"\left( a \middle| b \middle/ c \right)",
        &Limits::default(),
    )
    .unwrap();
    let fenced = &row_children(&document)[0];
    match &fenced.kind {
        mathwright_core::NodeKind::Fenced {
            left,
            right,
            middle,
            ..
        } => {
            assert_eq!(left.glyph, Some('('));
            assert_eq!(right.glyph, Some(')'));
            assert_eq!(middle.len(), 2);
            assert_eq!(middle[0].delimiter.glyph, Some('|'));
            assert_eq!(middle[1].delimiter.glyph, Some('/'));
        }
        other => panic!("expected fenced, got {other:?}"),
    }
    assert_eq!(fenced.span.unwrap().start, 0);
    assert_eq!(
        fenced.span.unwrap().end,
        r"\left( a \middle| b \middle/ c \right)".len()
    );

    let document = parse(r"\left\lang x \right\rang", &Limits::default()).unwrap();
    let fenced = &row_children(&document)[0];
    match &fenced.kind {
        mathwright_core::NodeKind::Fenced { left, right, .. } => {
            assert_eq!(left.glyph, Some('⟨'));
            assert_eq!(right.glyph, Some('⟩'));
        }
        other => panic!("expected fenced, got {other:?}"),
    }
    let document = parse(r"\lang x \rang", &Limits::default()).unwrap();
    let children = row_children(&document);
    assert!(matches!(
        &children[0].kind,
        mathwright_core::NodeKind::Operator { symbol, .. } if symbol == "⟨"
    ));
    assert!(matches!(
        &children[2].kind,
        mathwright_core::NodeKind::Operator { symbol, .. } if symbol == "⟩"
    ));
    assert!(children[0].span.is_some());
    assert!(children[2].span.is_some());
}

#[test]
fn new_tex_commands_report_stable_errors() {
    for tex in [
        r"\middle|",
        r"{\middle|}",
        r"\left( a \middle| b",
        r"\left( a \middle. b \right)",
        r"\right)",
        r"\cfrac[x]{a}{b}",
        r"\cfrac[l]{a}{b",
        r"\colorbox{nope}{x}",
    ] {
        match parse(tex, &Limits::default()) {
            Err(MathwrightError::Parse { message, .. }) => {
                assert!(!message.is_empty(), "{tex}");
            }
            other => panic!("expected parse error for {tex}, got {other:?}"),
        }
    }
    match parse(r"\genfrac{}{}{abc}{}{a}{b}", &Limits::default()) {
        Err(MathwrightError::Frontend { code, span, .. }) => {
            assert_eq!(code, "invalid_argument");
            assert_eq!(span.map(|span| span.start), Some(12));
        }
        other => panic!("expected invalid thickness, got {other:?}"),
    }
    match parse(r"\genfrac{}{}{-1pt}{}{a}{b}", &Limits::default()) {
        Err(MathwrightError::Frontend { code, .. }) => {
            assert_eq!(code, "invalid_argument");
        }
        other => panic!("expected invalid thickness, got {other:?}"),
    }
    match parse(r"\genfrac{}{}{1pt}{4}{a}{b}", &Limits::default()) {
        Err(MathwrightError::Unsupported { command, .. }) => {
            assert_eq!(command, "genfrac");
        }
        other => panic!("expected unsupported style, got {other:?}"),
    }
    match parse(r"\genfrac{\bad}{}{}{}{a}{b}", &Limits::default()) {
        Err(MathwrightError::Frontend { code, .. }) => {
            assert_eq!(code, "invalid_argument");
        }
        other => panic!("expected invalid delimiter, got {other:?}"),
    }
    match parse(r"\unknowncommand{x}", &Limits::default()) {
        Err(MathwrightError::Unsupported { command, .. }) => {
            assert_eq!(command, "unknowncommand");
        }
        other => panic!("expected unsupported command, got {other:?}"),
    }
}

#[test]
fn cfrac_and_genfrac_enforce_depth_limits() {
    let limits = Limits {
        max_recursion_depth: 2,
        ..Limits::default()
    };
    match parse(r"\cfrac{\cfrac{a}{b}}{c}", &limits) {
        Err(MathwrightError::ResourceLimit { .. }) => {}
        other => panic!("expected recursion limit, got {other:?}"),
    }
    match parse(r"\genfrac{}{}{}{}{\frac{a}{b}}{c}", &limits) {
        Err(MathwrightError::ResourceLimit { .. }) => {}
        other => panic!("expected recursion limit, got {other:?}"),
    }
}
