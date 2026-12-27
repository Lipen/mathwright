//! Throwaway research prototype for a neutral `speech/1` plan built from Math IR.
//!
//! This example is intentionally outside the public contract and is expected to be
//! removed or promoted after the speech accessibility research decision.

use std::error::Error;
use std::io;

use mathwright_core::{Limits, parse_tex_ir, to_math_ml_document_with_display};
use mathwright_ir::{
    AccentSpec, DelimiterSpec, GridKind, IrNode, MathRole, NodeId, NodeKind, SourceSpan,
};
use serde::Serialize;

const SPEECH_SCHEMA_VERSION: &str = "speech/1";

#[derive(Serialize)]
struct SpeechDocument {
    schema_version: &'static str,
    root: SpeechNode,
}

#[derive(Serialize)]
struct SpeechNode {
    #[serde(skip_serializing_if = "Option::is_none")]
    node: Option<NodeId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    span: Option<SourceSpan>,
    kind: SpeechKind,
    children: Vec<SpeechNode>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum SpeechKind {
    Sequence,
    Token(SpeechToken),
    Fraction,
    Radical {
        has_degree: bool,
    },
    Scripts {
        has_subscript: bool,
        has_superscript: bool,
    },
    Fenced {
        left: Option<String>,
        right: Option<String>,
    },
    Middle {
        glyph: Option<String>,
    },
    Grid {
        kind: String,
        rows: usize,
        columns: usize,
    },
    GridRow,
    GridCell,
    Accent {
        name: String,
    },
    Brace {
        over: bool,
        has_annotation: bool,
    },
    Over {
        role: String,
    },
    Under {
        role: String,
    },
    Attach {
        slots: Vec<String>,
    },
    StretchyArrow {
        symbol: String,
        has_below: bool,
    },
    Transparent,
    Elided,
    #[allow(dead_code)]
    Fallback {
        kind: String,
    },
}

#[derive(Serialize)]
struct SpeechToken {
    role: SpeechRole,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum SpeechRole {
    Number,
    Identifier,
    Operator,
    Relation,
    Function,
    Text,
    Delimiter,
    Punctuation,
}

#[derive(Serialize)]
struct CorpusEntry {
    name: &'static str,
    tex: &'static str,
    ir_nodes: usize,
    speech_nodes: usize,
    mapped_ir_nodes: usize,
    fallbacks: usize,
    text: String,
    mathml: String,
    document: SpeechDocument,
}

#[derive(Serialize)]
struct CorpusOutput {
    schema_version: &'static str,
    entries: Vec<CorpusEntry>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let corpus = corpus();
    let limits = Limits::default();
    let json = std::env::args().any(|arg| arg == "--json");
    let mut entries = Vec::new();
    let mut failures = 0usize;

    for (name, tex) in corpus {
        let document = match parse_tex_ir(tex, &limits, true) {
            Ok(document) => document,
            Err(error) => {
                eprintln!("parse failed for {name}: {tex:?}: {error}");
                failures += 1;
                continue;
            }
        };
        let speech = SpeechDocument {
            schema_version: SPEECH_SCHEMA_VERSION,
            root: map_node(&document.expression),
        };
        let text = render_text(&speech.root);
        let fallbacks = count_fallbacks(&speech.root);
        if fallbacks > 0 {
            eprintln!("fallback present for {name}: {tex:?}");
            failures += 1;
        }
        let mathml = to_math_ml_document_with_display(&document, true);
        entries.push(CorpusEntry {
            name,
            tex,
            ir_nodes: count_ir_nodes(&document.expression),
            speech_nodes: count_speech_nodes(&speech.root),
            mapped_ir_nodes: count_mapped_ir_nodes(&speech.root),
            fallbacks,
            text,
            mathml,
            document: speech,
        });
    }

    if json {
        let output = CorpusOutput {
            schema_version: SPEECH_SCHEMA_VERSION,
            entries,
        };
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        println!(
            "speech prototype corpus: {} formulas, {} failures",
            entries.len(),
            failures
        );
        for entry in &entries {
            println!("## {}", entry.name);
            println!("TeX: {}", entry.tex);
            println!("IR nodes: {}", entry.ir_nodes);
            println!("Speech nodes: {}", entry.speech_nodes);
            println!("Mapped IR nodes: {}", entry.mapped_ir_nodes);
            println!("Fallbacks: {}", entry.fallbacks);
            println!("Speech: {}", entry.text);
            println!();
        }
    }

    if failures > 0 {
        return Err(Box::new(io::Error::other(format!(
            "{failures} corpus formulas failed prototype mapping"
        ))));
    }
    Ok(())
}

fn corpus() -> Vec<(&'static str, &'static str)> {
    vec![
        ("energy-mass", "e = mc^2"),
        ("fraction", "\\frac{a+b}{c}"),
        ("nested-fraction", "\\frac{1}{1+\\frac{1}{x}}"),
        ("square-root", "\\sqrt{x}"),
        ("cube-root", "\\sqrt[3]{x^2+1}"),
        ("scripts", "x_i^j"),
        ("subscript-group", "x_{i+1}"),
        ("sum", "\\sum_{i=1}^{n} i"),
        ("integral", "\\int_0^1 x^2 dx"),
        ("product", "\\prod_{k=1}^n a_k"),
        ("limit", "\\lim_{x \\to 0} \\frac{\\sin x}{x}"),
        ("trig-identity", "\\sin^2 x + \\cos^2 x = 1"),
        (
            "cases",
            "f(x) = \\begin{cases} x^2 & x \\ge 0 \\\\ -x & x < 0 \\end{cases}",
        ),
        ("matrix", "\\begin{matrix} a & b \\\\ c & d \\end{matrix}"),
        (
            "pmatrix",
            "\\begin{pmatrix} 1 & 2 \\\\ 3 & 4 \\end{pmatrix}",
        ),
        ("fenced-fraction", "\\left( \\frac{a}{b} \\right)"),
        ("middle-delimiter", "\\left\\{ x \\middle| x > 0 \\right\\}"),
        ("accents", "\\hat{x} + \\overline{y} + \\vec{z}"),
        ("overbrace", "\\overbrace{a+b}^{n}"),
        ("underbrace", "\\underbrace{x_1 + \\cdots + x_n}_{n}"),
        ("text", "\\text{if } x > 0"),
        ("color", "\\color{red}{x + y}"),
        ("phantom", "\\phantom{x} + y"),
        ("boxed", "\\boxed{x^2 + y^2}"),
        ("stretchy-arrow", "\\xrightarrow{f} y"),
        ("operator-name", "\\operatorname{rank}(A)"),
        ("binomial", "\\binom{n}{k}"),
        (
            "aligned",
            "\\begin{aligned} a &= b \\\\ c &= d \\end{aligned}",
        ),
        ("absolute-value", "\\left| x \\right|"),
    ]
}

fn wrap(node: &IrNode, kind: SpeechKind, children: Vec<SpeechNode>) -> SpeechNode {
    SpeechNode {
        node: Some(node.id),
        span: node.span,
        kind,
        children,
    }
}

fn synthetic(kind: SpeechKind, children: Vec<SpeechNode>) -> SpeechNode {
    SpeechNode {
        node: None,
        span: None,
        kind,
        children,
    }
}

fn token(node: &IrNode, role: SpeechRole, text: String) -> SpeechNode {
    wrap(
        node,
        SpeechKind::Token(SpeechToken { role, text }),
        Vec::new(),
    )
}

fn map_children(children: &[IrNode]) -> Vec<SpeechNode> {
    children.iter().map(map_node).collect()
}

fn map_node(node: &IrNode) -> SpeechNode {
    match &node.kind {
        NodeKind::Row { children } => wrap(node, SpeechKind::Sequence, map_children(children)),
        NodeKind::Identifier { text, .. } => token(node, SpeechRole::Identifier, text.clone()),
        NodeKind::Number { text, .. } => token(node, SpeechRole::Number, text.clone()),
        NodeKind::Operator { symbol, role, .. } => {
            token(node, operator_role(*role), symbol.clone())
        }
        NodeKind::Fraction {
            numerator,
            denominator,
        } => wrap(
            node,
            SpeechKind::Fraction,
            vec![map_node(numerator), map_node(denominator)],
        ),
        NodeKind::Radical { radicand, degree } => {
            let mut children = vec![map_node(radicand)];
            if let Some(degree) = degree {
                children.push(map_node(degree));
            }
            wrap(
                node,
                SpeechKind::Radical {
                    has_degree: degree.is_some(),
                },
                children,
            )
        }
        NodeKind::Scripts {
            base,
            superscript,
            subscript,
            ..
        } => {
            let mut children = vec![map_node(base)];
            if let Some(subscript) = subscript {
                children.push(map_node(subscript));
            }
            if let Some(superscript) = superscript {
                children.push(map_node(superscript));
            }
            wrap(
                node,
                SpeechKind::Scripts {
                    has_subscript: subscript.is_some(),
                    has_superscript: superscript.is_some(),
                },
                children,
            )
        }
        NodeKind::LargeOperator { symbol, .. } => {
            token(node, SpeechRole::Operator, symbol.to_string())
        }
        NodeKind::OperatorName { name, .. } => token(node, SpeechRole::Function, name.clone()),
        NodeKind::Fenced {
            left,
            right,
            body,
            middle,
        } => {
            let mut children = vec![map_node(body)];
            for part in middle {
                children.push(synthetic(
                    SpeechKind::Middle {
                        glyph: delimiter_text(&part.delimiter),
                    },
                    Vec::new(),
                ));
                children.push(map_node(&part.body));
            }
            wrap(
                node,
                SpeechKind::Fenced {
                    left: delimiter_text(left),
                    right: delimiter_text(right),
                },
                children,
            )
        }
        NodeKind::Delimiter { glyph, .. } => token(node, SpeechRole::Delimiter, glyph.to_string()),
        NodeKind::Accent { base, accent } => wrap(
            node,
            SpeechKind::Accent {
                name: accent_name(accent),
            },
            vec![map_node(base)],
        ),
        NodeKind::Brace {
            body,
            annotation,
            over,
        } => {
            let mut children = vec![map_node(body)];
            if let Some(annotation) = annotation {
                children.push(map_node(annotation));
            }
            wrap(
                node,
                SpeechKind::Brace {
                    over: *over,
                    has_annotation: annotation.is_some(),
                },
                children,
            )
        }
        NodeKind::Text { text } => token(node, SpeechRole::Text, text.clone()),
        NodeKind::Style { body, .. }
        | NodeKind::SizeMode { body, .. }
        | NodeKind::Frame { body, .. }
        | NodeKind::Strike { body, .. }
        | NodeKind::Smash { body, .. }
        | NodeKind::Lap { body, .. }
        | NodeKind::Color { body, .. }
        | NodeKind::RoleOverride { body, .. }
        | NodeKind::Group { body } => wrap(node, SpeechKind::Transparent, vec![map_node(body)]),
        NodeKind::Space { .. } => wrap(node, SpeechKind::Transparent, Vec::new()),
        NodeKind::Grid {
            kind,
            columns,
            rows,
            ..
        } => {
            let children = rows
                .iter()
                .map(|row| {
                    let cells = row
                        .iter()
                        .map(|cell| synthetic(SpeechKind::GridCell, vec![map_node(cell)]))
                        .collect();
                    synthetic(SpeechKind::GridRow, cells)
                })
                .collect();
            let column_count = if columns.is_empty() {
                rows.iter().map(Vec::len).max().unwrap_or(0)
            } else {
                columns.len()
            };
            wrap(
                node,
                SpeechKind::Grid {
                    kind: grid_kind_name(kind).to_string(),
                    rows: rows.len(),
                    columns: column_count,
                },
                children,
            )
        }
        NodeKind::Over {
            annotation,
            base,
            role,
        } => wrap(
            node,
            SpeechKind::Over {
                role: role_name(*role).to_string(),
            },
            vec![map_node(base), map_node(annotation)],
        ),
        NodeKind::Under {
            annotation,
            base,
            role,
        } => wrap(
            node,
            SpeechKind::Under {
                role: role_name(*role).to_string(),
            },
            vec![map_node(base), map_node(annotation)],
        ),
        NodeKind::Phantom { .. } => wrap(node, SpeechKind::Elided, Vec::new()),
        NodeKind::StretchyArrow {
            symbol,
            above,
            below,
        } => {
            let mut children = vec![map_node(above)];
            if let Some(below) = below {
                children.push(map_node(below));
            }
            wrap(
                node,
                SpeechKind::StretchyArrow {
                    symbol: symbol.to_string(),
                    has_below: below.is_some(),
                },
                children,
            )
        }
        NodeKind::Attach {
            base,
            top,
            bottom,
            top_left,
            bottom_left,
            top_right,
            bottom_right,
        } => {
            let mut children = vec![map_node(base)];
            let mut slots = Vec::new();
            for (label, slot) in [
                ("top", top),
                ("bottom", bottom),
                ("top left", top_left),
                ("bottom left", bottom_left),
                ("top right", top_right),
                ("bottom right", bottom_right),
            ] {
                if let Some(child) = slot {
                    slots.push(label.to_string());
                    children.push(map_node(child));
                }
            }
            wrap(node, SpeechKind::Attach { slots }, children)
        }
        NodeKind::Middle { glyph } => token(node, SpeechRole::Delimiter, glyph.to_string()),
    }
}

fn delimiter_text(spec: &DelimiterSpec) -> Option<String> {
    spec.glyph.map(|glyph| glyph.to_string())
}

fn operator_role(role: MathRole) -> SpeechRole {
    match role {
        MathRole::Relation => SpeechRole::Relation,
        MathRole::Punctuation => SpeechRole::Punctuation,
        MathRole::Opening | MathRole::Closing | MathRole::Fence | MathRole::Inner => {
            SpeechRole::Delimiter
        }
        MathRole::Ordinary | MathRole::Operator | MathRole::Binary => SpeechRole::Operator,
    }
}

fn role_name(role: MathRole) -> &'static str {
    match role {
        MathRole::Ordinary => "ordinary",
        MathRole::Operator => "operator",
        MathRole::Binary => "binary",
        MathRole::Relation => "relation",
        MathRole::Opening => "opening",
        MathRole::Closing => "closing",
        MathRole::Punctuation => "punctuation",
        MathRole::Fence => "fence",
        MathRole::Inner => "inner",
    }
}

fn grid_kind_name(kind: &GridKind) -> &'static str {
    match kind {
        GridKind::Matrix { .. } => "matrix",
        GridKind::Array => "array",
        GridKind::Cases { .. } => "cases",
        GridKind::Aligned => "aligned",
        GridKind::AlignedAt { .. } => "aligned",
        GridKind::Gathered => "gathered",
        GridKind::Substack => "substack",
    }
}

fn accent_name(accent: &AccentSpec) -> String {
    match accent {
        AccentSpec::Above(ch)
        | AccentSpec::Below(ch)
        | AccentSpec::StretchAbove(ch)
        | AccentSpec::StretchBelow(ch) => accent_char_name(*ch),
        AccentSpec::Overline => "overline".to_string(),
        AccentSpec::Underline => "underline".to_string(),
        AccentSpec::Bar => "bar".to_string(),
        AccentSpec::ArrowAbove => "vector arrow".to_string(),
        AccentSpec::Dots { count } => match count {
            1 => "dot".to_string(),
            2 => "double dot".to_string(),
            _ => "triple dot".to_string(),
        },
    }
}

fn accent_char_name(ch: char) -> String {
    match ch {
        '^' | '\u{0302}' => "hat".to_string(),
        '~' | '\u{0303}' => "tilde".to_string(),
        '¯' | '\u{0304}' => "macron".to_string(),
        '´' | '\u{0301}' => "acute".to_string(),
        '`' | '\u{0300}' => "grave".to_string(),
        '˙' | '\u{0307}' => "dot".to_string(),
        '¨' | '\u{0308}' => "double dot".to_string(),
        '˘' | '\u{0306}' => "breve".to_string(),
        'ˇ' | '\u{030C}' => "caron".to_string(),
        other => format!("accent {other}"),
    }
}

fn render_text(node: &SpeechNode) -> String {
    match &node.kind {
        SpeechKind::Sequence | SpeechKind::Transparent => {
            join_nonempty(node.children.iter().map(render_text))
        }
        SpeechKind::Token(token) => render_token(token),
        SpeechKind::Fraction => {
            let numerator = node.children.first().map(grouped_text).unwrap_or_default();
            let denominator = node.children.get(1).map(grouped_text).unwrap_or_default();
            format!("{numerator} over {denominator}")
        }
        SpeechKind::Radical { has_degree } => {
            let radicand = node.children.first().map(grouped_text).unwrap_or_default();
            if *has_degree {
                let degree = node.children.get(1).map(grouped_text).unwrap_or_default();
                format!("root with index {degree} of {radicand}")
            } else {
                format!("root of {radicand}")
            }
        }
        SpeechKind::Scripts {
            has_subscript,
            has_superscript,
        } => {
            let mut rendered = vec![node.children.first().map(grouped_text).unwrap_or_default()];
            let mut index = 1;
            if *has_subscript {
                let subscript = node
                    .children
                    .get(index)
                    .map(render_text)
                    .unwrap_or_default();
                rendered.push(format!("subscript {subscript}"));
                index += 1;
            }
            if *has_superscript {
                let superscript = node
                    .children
                    .get(index)
                    .map(render_text)
                    .unwrap_or_default();
                rendered.push(format!("superscript {superscript}"));
            }
            join_nonempty(rendered)
        }
        SpeechKind::Fenced { left, right } => {
            let mut rendered = Vec::new();
            if let Some(left) = left {
                push_if_nonempty(&mut rendered, render_delimiter_glyph(left));
            }
            for child in &node.children {
                push_if_nonempty(&mut rendered, render_text(child));
            }
            if let Some(right) = right {
                push_if_nonempty(&mut rendered, render_delimiter_glyph(right));
            }
            join_nonempty(rendered)
        }
        SpeechKind::Middle { glyph } => glyph
            .as_deref()
            .map(render_delimiter_glyph)
            .unwrap_or_default(),
        SpeechKind::Grid {
            kind,
            rows,
            columns,
        } => {
            let rendered_rows: Vec<String> = node
                .children
                .iter()
                .enumerate()
                .map(|(index, row)| format!("row {}: {}", index + 1, render_text(row)))
                .collect();
            if rendered_rows.is_empty() {
                format!("{kind} with {rows} rows and {columns} columns")
            } else {
                format!(
                    "{kind} with {rows} rows and {columns} columns. {}",
                    rendered_rows.join(". ")
                )
            }
        }
        SpeechKind::GridRow => node
            .children
            .iter()
            .map(render_text)
            .filter(|part| !part.trim().is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        SpeechKind::GridCell => join_nonempty(node.children.iter().map(render_text)),
        SpeechKind::Accent { name } => {
            let base = node.children.first().map(grouped_text).unwrap_or_default();
            format!("{base} with {name} accent")
        }
        SpeechKind::Brace {
            over,
            has_annotation,
        } => {
            let name = if *over { "overbrace" } else { "underbrace" };
            let body = node.children.first().map(render_text).unwrap_or_default();
            if *has_annotation {
                let annotation = node.children.get(1).map(render_text).unwrap_or_default();
                format!("{name} {body}, labeled {annotation}")
            } else {
                format!("{name} {body}")
            }
        }
        SpeechKind::Over { .. } => {
            let base = node.children.first().map(grouped_text).unwrap_or_default();
            let annotation = node.children.get(1).map(render_text).unwrap_or_default();
            format!("{base} with {annotation} above")
        }
        SpeechKind::Under { .. } => {
            let base = node.children.first().map(grouped_text).unwrap_or_default();
            let annotation = node.children.get(1).map(render_text).unwrap_or_default();
            format!("{base} with {annotation} below")
        }
        SpeechKind::Attach { slots } => {
            let base = node.children.first().map(grouped_text).unwrap_or_default();
            let parts: Vec<String> = slots
                .iter()
                .zip(node.children.iter().skip(1))
                .map(|(slot, child)| format!("{slot} {}", render_text(child)))
                .collect();
            if parts.is_empty() {
                base
            } else {
                format!("{base} with {}", parts.join(", "))
            }
        }
        SpeechKind::StretchyArrow { symbol, has_below } => {
            let above = node.children.first().map(render_text).unwrap_or_default();
            let mut rendered = format!("arrow {symbol} labeled above {above}");
            if *has_below {
                let below = node.children.get(1).map(render_text).unwrap_or_default();
                rendered.push_str(&format!(", below {below}"));
            }
            rendered
        }
        SpeechKind::Elided => String::new(),
        SpeechKind::Fallback { kind } => format!("unsupported {kind}"),
    }
}

fn grouped_text(node: &SpeechNode) -> String {
    let text = render_text(node);
    if matches!(node.kind, SpeechKind::Sequence) && node.children.len() > 1 {
        format!("({text})")
    } else {
        text
    }
}

fn render_token(token: &SpeechToken) -> String {
    match token.role {
        SpeechRole::Delimiter => render_delimiter_glyph(&token.text),
        SpeechRole::Operator | SpeechRole::Relation => symbol_word(&token.text),
        SpeechRole::Punctuation => punctuation_word(&token.text),
        SpeechRole::Function => function_word(&token.text),
        SpeechRole::Number | SpeechRole::Identifier | SpeechRole::Text => token.text.clone(),
    }
}

fn function_word(name: &str) -> String {
    match name {
        "sin" => "sine".to_string(),
        "cos" => "cosine".to_string(),
        "tan" => "tangent".to_string(),
        "cot" => "cotangent".to_string(),
        "sec" => "secant".to_string(),
        "csc" => "cosecant".to_string(),
        "lim" => "limit".to_string(),
        "log" => "logarithm".to_string(),
        "ln" => "natural logarithm".to_string(),
        "exp" => "exponential".to_string(),
        other => other.to_string(),
    }
}

fn symbol_word(symbol: &str) -> String {
    match symbol {
        "+" => "plus".to_string(),
        "-" | "−" => "minus".to_string(),
        "±" => "plus or minus".to_string(),
        "∓" => "minus or plus".to_string(),
        "*" | "×" | "·" | "⋅" => "times".to_string(),
        "/" => "divided by".to_string(),
        "=" => "equals".to_string(),
        "≠" => "not equal to".to_string(),
        "<" => "less than".to_string(),
        ">" => "greater than".to_string(),
        "≤" => "less than or equal to".to_string(),
        "≥" => "greater than or equal to".to_string(),
        "→" => "right arrow".to_string(),
        "←" => "left arrow".to_string(),
        "↔" => "left right arrow".to_string(),
        "⇒" => "implies".to_string(),
        "⇔" => "if and only if".to_string(),
        "∈" => "is an element of".to_string(),
        "∑" => "sum".to_string(),
        "∏" => "product".to_string(),
        "∫" => "integral".to_string(),
        "∞" => "infinity".to_string(),
        other => other.to_string(),
    }
}

fn punctuation_word(symbol: &str) -> String {
    match symbol {
        "," => "comma".to_string(),
        ";" => "semicolon".to_string(),
        ":" => "colon".to_string(),
        other => other.to_string(),
    }
}

fn render_delimiter_glyph(glyph: &str) -> String {
    match glyph {
        "." | "" => String::new(),
        "(" => "left parenthesis".to_string(),
        ")" => "right parenthesis".to_string(),
        "[" => "left bracket".to_string(),
        "]" => "right bracket".to_string(),
        "{" => "left brace".to_string(),
        "}" => "right brace".to_string(),
        "|" => "vertical bar".to_string(),
        "‖" => "double vertical bar".to_string(),
        other => format!("delimiter {other}"),
    }
}

fn join_nonempty<I>(parts: I) -> String
where
    I: IntoIterator<Item = String>,
{
    let mut rendered = Vec::new();
    for part in parts {
        push_if_nonempty(&mut rendered, part);
    }
    rendered.join(" ")
}

fn push_if_nonempty(parts: &mut Vec<String>, part: String) {
    let trimmed = part.trim();
    if !trimmed.is_empty() {
        parts.push(trimmed.to_string());
    }
}

fn count_ir_nodes(node: &IrNode) -> usize {
    let mut count = 0;
    node.visit(&mut |_| count += 1);
    count
}

fn count_speech_nodes(node: &SpeechNode) -> usize {
    1 + node.children.iter().map(count_speech_nodes).sum::<usize>()
}

fn count_mapped_ir_nodes(node: &SpeechNode) -> usize {
    usize::from(node.node.is_some())
        + node
            .children
            .iter()
            .map(count_mapped_ir_nodes)
            .sum::<usize>()
}

fn count_fallbacks(node: &SpeechNode) -> usize {
    usize::from(matches!(node.kind, SpeechKind::Fallback { .. }))
        + node.children.iter().map(count_fallbacks).sum::<usize>()
}
