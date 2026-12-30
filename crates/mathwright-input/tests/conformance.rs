//! Shared conformance corpus across TeX, AST JSON, MathML and UnicodeMath.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_input::{Frontend, InputLimits, TexFrontend};
use mathwright_input::{
    InputFormat, LossKind, MathMlFrontend, ParseOptions, ParsedInput, UnicodeMathFrontend,
    parse_with_format,
};
use mathwright_ir::{IrNode, MathIrDocument, MathRole, NodeKind};

fn limits() -> InputLimits {
    InputLimits {
        max_input_bytes: 32 * 1024,
        max_nodes: 4096,
        ..InputLimits::default()
    }
}

fn parse(format: InputFormat, input: &str) -> ParsedInput {
    parse_with_format(
        input.as_bytes(),
        format,
        &ParseOptions::default(),
        &limits(),
    )
    .unwrap_or_else(|error| panic!("{format} failed for {input:?}: {error}"))
}

fn normalize_node(node: &IrNode) -> serde_json::Value {
    match &node.kind {
        NodeKind::Row { children } => {
            let normalized: Vec<serde_json::Value> =
                children.iter().map(normalize_node).collect::<Vec<_>>();
            if normalized.len() == 1 {
                return normalized[0].clone();
            }
            serde_json::json!({ "type": "row", "children": normalized })
        }
        NodeKind::Style { body, variant } => {
            let body = normalize_node(body);
            serde_json::json!({ "type": "style", "variant": variant, "body": body })
        }
        NodeKind::Identifier {
            text,
            variant,
            role,
        } => serde_json::json!({
            "type": "identifier",
            "text": text,
            "variant": variant,
            "role": role,
        }),
        NodeKind::Number {
            text,
            variant,
            role,
        } => serde_json::json!({
            "type": "number",
            "text": text,
            "variant": variant,
            "role": role,
        }),
        NodeKind::Operator {
            symbol,
            variant,
            role,
        } => serde_json::json!({
            "type": "operator",
            "symbol": symbol,
            "variant": variant,
            "role": role,
        }),
        NodeKind::Fraction {
            numerator,
            denominator,
        } => serde_json::json!({
            "type": "fraction",
            "numerator": normalize_node(numerator),
            "denominator": normalize_node(denominator),
            "bar": node.presentation.bar,
            "thickness": node.presentation.thickness,
            "display": node.presentation.display,
        }),
        NodeKind::Radical { radicand, degree } => serde_json::json!({
            "type": "radical",
            "radicand": normalize_node(radicand),
            "degree": degree.as_deref().map(normalize_node),
        }),
        NodeKind::Scripts {
            base,
            superscript,
            subscript,
            limits,
        } => {
            let limits = match limits {
                mathwright_ir::LimitsPlacement::Auto => mathwright_ir::LimitsPlacement::Auto,
                other => *other,
            };
            serde_json::json!({
                "type": "scripts",
                "base": normalize_node(base),
                "superscript": superscript.as_deref().map(normalize_node),
                "subscript": subscript.as_deref().map(normalize_node),
                "limits": limits,
            })
        }
        NodeKind::LargeOperator {
            symbol,
            limits_default,
        } => serde_json::json!({
            "type": "large_operator",
            "symbol": symbol,
            "limits_default": limits_default,
        }),
        NodeKind::OperatorName {
            name,
            limits_default,
            role,
        } => serde_json::json!({
            "type": "operator_name",
            "name": name,
            "limits_default": limits_default,
            "role": role,
        }),
        NodeKind::Fenced {
            left,
            body,
            right,
            middle,
        } => serde_json::json!({
            "type": "fenced",
            "left": left,
            "body": normalize_node(body),
            "right": right,
            "middle": middle
                .iter()
                .map(|part| serde_json::json!({
                    "delimiter": part.delimiter,
                    "body": normalize_node(&part.body),
                }))
                .collect::<Vec<_>>(),
        }),
        NodeKind::Delimiter { glyph, role } => serde_json::json!({
            "type": "delimiter",
            "glyph": glyph,
            "role": role,
            "size": node.presentation.size,
            "horizontal": node.presentation.horizontal,
        }),
        NodeKind::Middle { glyph } => serde_json::json!({
            "type": "middle",
            "glyph": glyph,
        }),
        NodeKind::Accent { base, accent } => serde_json::json!({
            "type": "accent",
            "base": normalize_node(base),
            "accent": accent,
            "scale": node.presentation.accent_scale,
        }),
        NodeKind::Attach {
            base,
            top,
            bottom,
            top_left,
            bottom_left,
            top_right,
            bottom_right,
        } => serde_json::json!({
            "type": "attach",
            "base": normalize_node(base),
            "top": top.as_deref().map(normalize_node),
            "bottom": bottom.as_deref().map(normalize_node),
            "top_left": top_left.as_deref().map(normalize_node),
            "bottom_left": bottom_left.as_deref().map(normalize_node),
            "top_right": top_right.as_deref().map(normalize_node),
            "bottom_right": bottom_right.as_deref().map(normalize_node),
        }),
        NodeKind::Brace {
            body,
            annotation,
            over,
        } => serde_json::json!({
            "type": "brace",
            "body": normalize_node(body),
            "annotation": annotation.as_deref().map(normalize_node),
            "over": over,
        }),
        NodeKind::Text { text } => serde_json::json!({
            "type": "text",
            "text": text,
            "style": node.presentation.text_style.unwrap_or_default(),
        }),
        NodeKind::SizeMode {
            body,
            display,
            script_level,
            cramped,
        } => serde_json::json!({
            "type": "size_mode",
            "body": normalize_node(body),
            "display": display,
            "script_level": script_level,
            "cramped": cramped,
        }),
        NodeKind::Space { em } => serde_json::json!({ "type": "space", "em": em }),
        NodeKind::Grid {
            kind,
            columns,
            rows,
            augment,
        } => serde_json::json!({
            "type": "grid",
            "kind": kind,
            "columns": columns,
            "augment": augment,
            "row_gap": node.presentation.row_gap,
            "column_gap": node.presentation.column_gap,
            "reverse": node.presentation.reverse,
            "rows": rows
                .iter()
                .map(|row| row.iter().map(normalize_node).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
        }),
        NodeKind::Over {
            annotation,
            base,
            role,
        } => serde_json::json!({
            "type": "over",
            "annotation": normalize_node(annotation),
            "base": normalize_node(base),
            "role": role,
        }),
        NodeKind::Under {
            annotation,
            base,
            role,
        } => serde_json::json!({
            "type": "under",
            "annotation": normalize_node(annotation),
            "base": normalize_node(base),
            "role": role,
        }),
        NodeKind::Frame {
            body,
            background,
            padding,
            border,
        } => serde_json::json!({
            "type": "frame",
            "body": normalize_node(body),
            "background": background,
            "padding": padding,
            "border": border,
        }),
        NodeKind::Strike { body, kind } => serde_json::json!({
            "type": "strike",
            "body": normalize_node(body),
            "kind": kind,
            "length_percent": node.presentation.length_percent,
            "length_em": node.presentation.length_em,
            "inverted": node.presentation.inverted.unwrap_or(false),
            "cross": node.presentation.cross.unwrap_or(false),
            "angle": node.presentation.angle,
            "stroke_width": node.presentation.stroke_width,
            "stroke_color": node.presentation.stroke_color,
        }),
        NodeKind::Phantom { body, mode } => serde_json::json!({
            "type": "phantom",
            "body": normalize_node(body),
            "mode": mode,
        }),
        NodeKind::Smash { body, mode } => serde_json::json!({
            "type": "smash",
            "body": normalize_node(body),
            "mode": mode,
        }),
        NodeKind::Lap { body, align } => serde_json::json!({
            "type": "lap",
            "body": normalize_node(body),
            "align": align,
        }),
        NodeKind::StretchyArrow {
            symbol,
            above,
            below,
        } => serde_json::json!({
            "type": "stretchy_arrow",
            "symbol": symbol,
            "above": normalize_node(above),
            "below": below.as_deref().map(normalize_node),
        }),
        NodeKind::Color { color, body } => serde_json::json!({
            "type": "color",
            "color": color,
            "body": normalize_node(body),
        }),
        NodeKind::RoleOverride { role, body } => serde_json::json!({
            "type": "role_override",
            "role": role,
            "body": normalize_node(body),
        }),
        NodeKind::Group { body } => serde_json::json!({
            "type": "group",
            "body": normalize_node(body),
        }),
    }
}

fn normalize(document: &MathIrDocument) -> serde_json::Value {
    normalize_node(&document.expression)
}

fn ast_json_for(document: &MathIrDocument) -> String {
    serde_json::json!({
        "input_schema": mathwright_input::AST_JSON_SCHEMA_VERSION,
        "expression": document.expression,
        "source_map": [],
        "diagnostics": [],
        "extensions": document.extensions,
    })
    .to_string()
}

struct Case {
    name: &'static str,
    tex: &'static str,
    mathml: &'static str,
    unicodemath: &'static str,
    omml: &'static str,
    losses: &'static [LossKind],
}

const CASES: &[Case] = &[
    Case {
        name: "sum",
        tex: "x + 1",
        mathml: "<math><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></math>",
        unicodemath: "x+1",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x+1</m:t></m:r></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "fraction",
        tex: r"\frac{a+b}{c}",
        mathml: "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>",
        unicodemath: "(a+b)/c",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a+b</m:t></m:r></m:num><m:den><m:r><m:t>c</m:t></m:r></m:den></m:f></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "scripts",
        tex: "x_i^2",
        mathml: "<math><msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup></math>",
        unicodemath: "x_i^2",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSubSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sub><m:r><m:t>i</m:t></m:r></m:sub><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSubSup></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "unicode-superscript",
        tex: "x^2",
        mathml: "<math><msup><mi>x</mi><mn>2</mn></msup></math>",
        unicodemath: "x²",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:sSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "radical",
        tex: r"\sqrt{x^2+1}",
        mathml: "<math><msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow></msqrt></math>",
        unicodemath: "√(x²+1)",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:rad><m:radPr><m:degHide m:val="1"/></m:radPr><m:deg/><m:e><m:sSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup><m:r><m:t>+1</m:t></m:r></m:e></m:rad></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "degree-radical",
        tex: r"\sqrt[3]{x}",
        mathml: "<math><mroot><mi>x</mi><mn>3</mn></mroot></math>",
        unicodemath: "√[3]{x}",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:rad><m:radPr><m:degHide m:val="0"/></m:radPr><m:deg><m:r><m:t>3</m:t></m:r></m:deg><m:e><m:r><m:t>x</m:t></m:r></m:e></m:rad></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "fenced",
        tex: r"\left(a+b\right)",
        mathml: "<math><mrow><mo fence=\"true\" stretchy=\"true\">(</mo><mi>a</mi><mo>+</mo><mi>b</mi><mo fence=\"true\" stretchy=\"true\">)</mo></mrow></math>",
        unicodemath: "(a+b)",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:d><m:dPr><m:begChr m:val="("/><m:endChr m:val=")"/></m:dPr><m:e><m:r><m:t>a+b</m:t></m:r></m:e></m:d></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "large-operator",
        tex: r"\sum_{i=1}^{n} i",
        mathml: "<math><mrow><munderover><mo largeop=\"true\">∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><mi>i</mi></mrow></math>",
        unicodemath: "∑_{i=1}^n i",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:nary><m:naryPr><m:chr m:val="∑"/></m:naryPr><m:sub><m:r><m:t>i=1</m:t></m:r></m:sub><m:sup><m:r><m:t>n</m:t></m:r></m:sup><m:e><m:r><m:t>i</m:t></m:r></m:e></m:nary></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "operator-name",
        tex: r"\sin x",
        mathml: "<math><mrow><mi mathvariant=\"normal\">sin</mi><mi>x</mi></mrow></math>",
        unicodemath: "sin x",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:func><m:fName><m:r><m:rPr><m:sty m:val="p"/></m:rPr><m:t>sin</m:t></m:r></m:fName><m:e><m:r><m:t>x</m:t></m:r></m:e></m:func></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "matrix",
        tex: r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        mathml: "<math><mrow><mo fence=\"true\" stretchy=\"true\">(</mo><mtable columnalign=\"center\"><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo fence=\"true\" stretchy=\"true\">)</mo></mrow></math>",
        unicodemath: "■(a&b@c&d)",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:d><m:dPr><m:begChr m:val="("/><m:endChr m:val=")"/></m:dPr><m:e><m:m><m:mr><m:e><m:r><m:t>a</m:t></m:r></m:e><m:e><m:r><m:t>b</m:t></m:r></m:e></m:mr><m:mr><m:e><m:r><m:t>c</m:t></m:r></m:e><m:e><m:r><m:t>d</m:t></m:r></m:e></m:mr></m:m></m:e></m:d></m:oMath>"#,
        losses: &[],
    },
    Case {
        name: "ascii-aliases",
        tex: r"x \le 1 \cdot y",
        mathml: "<math><mrow><mi>x</mi><mo>≤</mo><mn>1</mn><mo>·</mo><mi>y</mi></mrow></math>",
        unicodemath: "x <= 1 * y",
        omml: r#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x≤1·y</m:t></m:r></m:oMath>"#,
        losses: &[LossKind::ApproximatedHint, LossKind::ApproximatedHint],
    },
];

#[test]
fn conformance_corpus_is_equivalent_across_formats() {
    for case in CASES {
        let reference = parse(InputFormat::Tex, case.tex);
        let expected = normalize(&reference.document);

        let ast = ast_json_for(&reference.document);
        let ast_parsed = parse(InputFormat::AstJson, &ast);
        assert_eq!(
            normalize(&ast_parsed.document),
            expected,
            "{} ast-json",
            case.name
        );

        let mathml = parse(InputFormat::MathMl, case.mathml);
        assert_eq!(
            normalize(&mathml.document),
            expected,
            "{} mathml; parsed: {}",
            case.name,
            serde_json::to_string(&mathml.document.expression).unwrap_or_default()
        );

        let unicode = parse(InputFormat::UnicodeMath, case.unicodemath);
        assert_eq!(
            normalize(&unicode.document),
            expected,
            "{} unicodemath; parsed: {}",
            case.name,
            serde_json::to_string(&unicode.document.expression).unwrap_or_default()
        );

        let omml = parse(InputFormat::Omml, case.omml);
        assert_eq!(
            normalize(&omml.document),
            expected,
            "{} omml; parsed: {}",
            case.name,
            serde_json::to_string(&omml.document.expression).unwrap_or_default()
        );
        assert!(omml.losses.is_empty(), "{} omml losses", case.name);
        assert_eq!(omml.format, InputFormat::Omml);

        let kinds: Vec<LossKind> = unicode.losses.iter().map(|loss| loss.kind).collect();
        assert_eq!(kinds, case.losses, "{} losses", case.name);
        assert_eq!(unicode.format, InputFormat::UnicodeMath);
    }
}

#[test]
fn asciimath_matches_tex_reference_cases() {
    let cases = [
        ("sum", "x + 1", "x + 1"),
        ("fraction", r"\frac{a+b}{c}", "(a+b)/c"),
        ("scripts", "x_i^2", "x_i^2"),
        ("radical", r"\sqrt{x^2+1}", "sqrt(x^2 + 1)"),
        ("degree-radical", r"\sqrt[3]{x}", "root(3)(x)"),
        ("fenced", r"\left(a+b\right)", "(a + b)"),
        ("large-operator", r"\sum_{i=1}^{n} i", "sum_(i=1)^n i"),
        ("operator-name", r"\sin x", "sin x"),
        (
            "matrix",
            r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
            "((a,b),(c,d))",
        ),
        ("binom", r"\binom{n}{k}", "binom(n)(k)"),
        ("accent", r"\hat{x}", "hat(x)"),
        ("strike", r"\cancel{x}", "cancel(x)"),
        ("text", r"\text{if} x > 0", "\"if\" x > 0"),
    ];
    for (name, tex, asciimath) in cases {
        let reference = parse(InputFormat::Tex, tex);
        let expected = normalize(&reference.document);
        let parsed = parse(InputFormat::AsciiMath, asciimath);
        assert_eq!(parsed.format, InputFormat::AsciiMath, "{name}");
        assert!(parsed.losses.is_empty(), "{name}");
        assert_eq!(
            normalize(&parsed.document),
            expected,
            "{name} asciimath; parsed: {}",
            serde_json::to_string(&parsed.document.expression).unwrap_or_default()
        );
    }
}

#[test]
fn typst_math_matches_tex_reference_cases() {
    let cases = [
        ("sum", "x + 1", "x + 1"),
        ("fraction", r"\frac{a+b}{c}", "(a+b)/c"),
        ("scripts", "x_i^2", "x_i^2"),
        ("radical", r"\sqrt{x^2+1}", "sqrt(x^2 + 1)"),
        ("degree-radical", r"\sqrt[3]{x}", "root(3, x)"),
        ("fenced", r"\left(a+b\right)", "lr((a+b))"),
        ("large-operator", r"\sum_{i=1}^{n} i", "sum_(i=1)^n i"),
        ("operator-name", r"\sin x", "sin x"),
        (
            "matrix",
            r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
            "mat(a, b; c, d)",
        ),
        ("binom", r"\binom{n}{k}", "binom(n, k)"),
        ("accent", r"\hat{x}", "hat(x)"),
        ("overline", r"\overline{a+b}", "overline(a + b)"),
        ("strike", r"\cancel{x}", "cancel(x)"),
        ("transition", r"\text{if} x > 0", "\"if\" x > 0"),
    ];
    for (name, tex, typst) in cases {
        let reference = parse(InputFormat::Tex, tex);
        let expected = normalize(&reference.document);
        let parsed = parse(InputFormat::TypstMath, typst);
        assert_eq!(parsed.format, InputFormat::TypstMath, "{name}");
        assert!(parsed.losses.is_empty(), "{name}");
        assert_eq!(
            normalize(&parsed.document),
            expected,
            "{name} typst; parsed: {}",
            serde_json::to_string(&parsed.document.expression).unwrap_or_default()
        );
    }
}

fn leaf(id: u32) -> IrNode {
    IrNode::new(
        id,
        NodeKind::Row {
            children: Vec::new(),
        },
    )
}

fn all_node_kinds() -> Vec<(&'static str, NodeKind)> {
    use mathwright_ir::{
        AccentSpec, Alignment, DelimiterSpec, GridKind, LimitsPlacement, MathRole, MathVariant,
        PhantomMode, SmashMode,
    };
    vec![
        (
            "row",
            NodeKind::Row {
                children: vec![leaf(1)],
            },
        ),
        (
            "identifier",
            NodeKind::Identifier {
                text: "x".to_string(),
                variant: MathVariant::Italic,
                role: MathRole::Ordinary,
            },
        ),
        (
            "number",
            NodeKind::Number {
                text: "1".to_string(),
                variant: MathVariant::Normal,
                role: MathRole::Ordinary,
            },
        ),
        (
            "operator",
            NodeKind::Operator {
                symbol: "+".to_string(),
                variant: MathVariant::Normal,
                role: MathRole::Binary,
            },
        ),
        (
            "fraction",
            NodeKind::Fraction {
                numerator: Box::new(leaf(1)),
                denominator: Box::new(leaf(2)),
            },
        ),
        (
            "radical",
            NodeKind::Radical {
                radicand: Box::new(leaf(1)),
                degree: Some(Box::new(leaf(2))),
            },
        ),
        (
            "scripts",
            NodeKind::Scripts {
                base: Box::new(leaf(1)),
                superscript: Some(Box::new(leaf(2))),
                subscript: Some(Box::new(leaf(3))),
                limits: LimitsPlacement::Forced,
            },
        ),
        (
            "large_operator",
            NodeKind::LargeOperator {
                symbol: '∑',
                limits_default: true,
            },
        ),
        (
            "operator_name",
            NodeKind::OperatorName {
                name: "sin".to_string(),
                limits_default: false,
                role: MathRole::Operator,
            },
        ),
        (
            "fenced",
            NodeKind::Fenced {
                left: DelimiterSpec::new(Some('(')),
                body: Box::new(leaf(1)),
                right: DelimiterSpec::new(Some(')')),
                middle: Vec::new(),
            },
        ),
        (
            "fenced-with-middle",
            NodeKind::Fenced {
                left: DelimiterSpec::new(Some('(')),
                body: Box::new(leaf(1)),
                right: DelimiterSpec::new(Some(')')),
                middle: vec![mathwright_ir::FencedMiddle {
                    delimiter: DelimiterSpec::new(Some('|')),
                    body: Box::new(leaf(2)),
                }],
            },
        ),
        (
            "delimiter",
            NodeKind::Delimiter {
                glyph: '(',
                role: MathRole::Opening,
            },
        ),
        (
            "accent",
            NodeKind::Accent {
                base: Box::new(leaf(1)),
                accent: AccentSpec::Dots { count: 2 },
            },
        ),
        (
            "brace",
            NodeKind::Brace {
                body: Box::new(leaf(1)),
                annotation: Some(Box::new(leaf(2))),
                over: true,
            },
        ),
        (
            "text",
            NodeKind::Text {
                text: "hello".to_string(),
            },
        ),
        (
            "style",
            NodeKind::Style {
                body: Box::new(leaf(1)),
                variant: MathVariant::DoubleStruck,
            },
        ),
        (
            "size_mode",
            NodeKind::SizeMode {
                body: Box::new(leaf(1)),
                display: true,
                script_level: 1,
                cramped: false,
            },
        ),
        ("space", NodeKind::Space { em: 0.5 }),
        (
            "grid",
            NodeKind::Grid {
                kind: GridKind::Matrix {
                    left: Some('('),
                    right: Some(')'),
                },
                columns: vec![Alignment::Left, Alignment::Center],
                rows: vec![vec![leaf(1), leaf(2)]],
                augment: None,
            },
        ),
        (
            "over",
            NodeKind::Over {
                annotation: Box::new(leaf(2)),
                base: Box::new(leaf(1)),
                role: MathRole::Ordinary,
            },
        ),
        (
            "under",
            NodeKind::Under {
                annotation: Box::new(leaf(2)),
                base: Box::new(leaf(1)),
                role: MathRole::Ordinary,
            },
        ),
        (
            "frame",
            NodeKind::Frame {
                body: Box::new(leaf(1)),
                background: None,
                padding: None,
                border: true,
            },
        ),
        (
            "color-frame",
            NodeKind::Frame {
                body: Box::new(leaf(1)),
                background: Some(mathwright_ir::IrColor::rgba(1, 2, 3, 4)),
                padding: Some(0.12),
                border: false,
            },
        ),
        (
            "strike",
            NodeKind::Strike {
                body: Box::new(leaf(1)),
                kind: mathwright_ir::StrikeKind::Single,
            },
        ),
        (
            "strike-cross",
            NodeKind::Strike {
                body: Box::new(leaf(1)),
                kind: mathwright_ir::StrikeKind::Cross,
            },
        ),
        (
            "phantom",
            NodeKind::Phantom {
                body: Box::new(leaf(1)),
                mode: PhantomMode::Vertical,
            },
        ),
        (
            "smash",
            NodeKind::Smash {
                body: Box::new(leaf(1)),
                mode: SmashMode::Top,
            },
        ),
        (
            "color",
            NodeKind::Color {
                color: mathwright_ir::IrColor::rgba(1, 2, 3, 4),
                body: Box::new(leaf(1)),
            },
        ),
        (
            "role_override",
            NodeKind::RoleOverride {
                role: MathRole::Ordinary,
                body: Box::new(leaf(1)),
            },
        ),
        (
            "group",
            NodeKind::Group {
                body: Box::new(leaf(1)),
            },
        ),
    ]
}

#[test]
fn ast_json_roundtrips_all_semantic_node_kinds() {
    for (name, kind) in all_node_kinds() {
        let mut document = MathIrDocument::new(IrNode::new(0, kind));
        document
            .extensions
            .insert("x".to_string(), serde_json::json!(1));
        let input = ast_json_for(&document);
        let parsed = parse(InputFormat::AstJson, &input);
        assert_eq!(parsed.document.expression, document.expression, "{name}");
        assert_eq!(parsed.document.extensions, document.extensions, "{name}");
    }
}

#[test]
fn tex_frontend_does_not_depend_on_layout_or_fonts() {
    let caps = TexFrontend.capabilities();
    assert_eq!(caps.format, InputFormat::Tex);
    assert!(caps.supported.iter().any(|item| item.contains("fractions")));
    let _ = MathMlFrontend;
    let _ = UnicodeMathFrontend;
}

#[test]
fn tex_symbol_commands_parse_with_expected_roles() {
    for (input, symbol, role) in [
        (r"\models", "⊨", MathRole::Relation),
        (r"\mid", "|", MathRole::Relation),
        (r"\vert", "|", MathRole::Ordinary),
        (r"\vdash", "⊢", MathRole::Relation),
        (r"\bot", "⊥", MathRole::Relation),
        (r"\top", "⊤", MathRole::Ordinary),
    ] {
        let parsed = parse(InputFormat::Tex, input);
        let NodeKind::Row { children } = &parsed.document.expression.kind else {
            panic!("{input}: expected a row");
        };
        let NodeKind::Operator {
            symbol: actual_symbol,
            role: actual_role,
            ..
        } = &children[0].kind
        else {
            panic!("{input}: expected an operator");
        };
        assert_eq!(actual_symbol, symbol, "{input}");
        assert_eq!(*actual_role, role, "{input}");
    }

    let parsed = parse(InputFormat::Tex, r"\aleph");
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("\\aleph: expected a row");
    };
    let NodeKind::Identifier {
        text: actual_text, ..
    } = &children[0].kind
    else {
        panic!("\\aleph: expected an identifier");
    };
    assert_eq!(actual_text, "ℵ");

    let parsed = parse(InputFormat::Tex, r"A \triangle B");
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("\\triangle: expected a row");
    };
    let NodeKind::Operator { symbol, role, .. } = &children[1].kind else {
        panic!("\\triangle: expected an operator");
    };
    assert_eq!(symbol, "△");
    assert_eq!(*role, MathRole::Binary);
}

#[test]
fn additional_tex_symbols_have_expected_roles_and_text_commands_expand() {
    for (input, symbol, role) in [
        (r"\prec", "≺", MathRole::Relation),
        (r"\lhd", "⊲", MathRole::Binary),
        (r"\unlhd", "⊴", MathRole::Binary),
        (r"\trianglelefteq", "⊴", MathRole::Relation),
        (r"\cdotp", "⋅", MathRole::Punctuation),
        (r"\ldotp", ".", MathRole::Punctuation),
        (r"\And", "&", MathRole::Binary),
    ] {
        let source = format!("A {input} B");
        let parsed = parse(InputFormat::Tex, &source);
        let NodeKind::Row { children } = &parsed.document.expression.kind else {
            panic!("{input}: expected a row");
        };
        let NodeKind::Operator {
            symbol: actual_symbol,
            role: actual_role,
            ..
        } = &children[1].kind
        else {
            panic!("{input}: expected an operator");
        };
        assert_eq!(actual_symbol, symbol, "{input}");
        assert_eq!(*actual_role, role, "{input}");
    }

    let parsed = parse(InputFormat::Tex, r"\bigodot");
    let NodeKind::Row { children } = &parsed.document.expression.kind else {
        panic!("\\bigodot: expected a row");
    };
    let NodeKind::LargeOperator { symbol, .. } = &children[0].kind else {
        panic!("\\bigodot: expected a large operator");
    };
    assert_eq!(symbol, &'⨀');

    for (input, expected) in [
        (r"\dag", "†"),
        (r"\S", "§"),
        (r"\copyright", "©"),
        (r"\text{\dag\ and \S}", "† and §"),
    ] {
        let parsed = parse(InputFormat::Tex, input);
        let NodeKind::Row { children } = &parsed.document.expression.kind else {
            panic!("{input}: expected a row");
        };
        let NodeKind::Text { text } = &children[0].kind else {
            panic!("{input}: expected text");
        };
        assert_eq!(text, expected, "{input}");
    }
}
