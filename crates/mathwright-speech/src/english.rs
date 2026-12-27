//! Optional basic English renderer for `speech/1` documents.

use crate::types::{
    SpeechCancellationKind, SpeechDocument, SpeechGridKind, SpeechKind, SpeechNode, SpeechRole,
};

/// Renders a `speech/1` document to a deterministic basic English string.
///
/// This renderer is a reference implementation and a fallback for hosts that
/// cannot use a full external speech-rule engine.
pub fn to_english_text(document: &SpeechDocument) -> String {
    Renderer.render_node(&document.root)
}

struct Renderer;

impl Renderer {
    fn render_node(&self, node: &SpeechNode) -> String {
        match &node.kind {
            SpeechKind::Sequence | SpeechKind::Transparent | SpeechKind::GridCell => {
                self.render_sequence(&node.children)
            }
            SpeechKind::Token { role, text } => render_token(*role, text),
            SpeechKind::Fraction => {
                let numerator = self.child(node, 0);
                let denominator = self.child(node, 1);
                format!("the fraction with numerator {numerator} and denominator {denominator}")
            }
            SpeechKind::Binomial => {
                format!("{} choose {}", self.child(node, 0), self.child(node, 1))
            }
            SpeechKind::Radical { has_degree } => {
                let radicand = self.child(node, 0);
                if *has_degree {
                    let degree = self.child(node, 1);
                    match degree.as_str() {
                        "2" => format!("the square root of {radicand}"),
                        "3" => format!("the cube root of {radicand}"),
                        _ => format!("the root with index {degree} of {radicand}"),
                    }
                } else {
                    format!("the square root of {radicand}")
                }
            }
            SpeechKind::Scripts {
                has_subscript,
                has_superscript,
            } => self.render_scripts(node, *has_subscript, *has_superscript),
            SpeechKind::Fenced { left, right } => {
                self.render_fenced(node, left.as_deref(), right.as_deref())
            }
            SpeechKind::Middle { glyph } => {
                glyph.as_deref().map(delimiter_word).unwrap_or_default()
            }
            SpeechKind::AbsoluteValue => {
                format!("the absolute value of {}", self.child(node, 0))
            }
            SpeechKind::SetBuilder => format!(
                "the set of all {} such that {}",
                self.child(node, 0),
                self.child(node, 1)
            ),
            SpeechKind::Grid {
                kind,
                rows,
                columns,
            } => self.render_grid(node, kind, *rows, *columns),
            SpeechKind::GridRow => self.render_grid_row(node),
            SpeechKind::Accent { name } => {
                format!("{} with {name}", self.child(node, 0))
            }
            SpeechKind::Brace {
                over,
                has_annotation,
            } => {
                let body = self.child(node, 0);
                let name = if *over { "overbrace" } else { "underbrace" };
                if *has_annotation {
                    let annotation = self.child(node, 1);
                    format!("{body} with {name} labeled {annotation}")
                } else {
                    format!("{body} with {name}")
                }
            }
            SpeechKind::Over { .. } => {
                format!("{} with {} above", self.child(node, 0), self.child(node, 1))
            }
            SpeechKind::Under { .. } => {
                format!("{} with {} below", self.child(node, 0), self.child(node, 1))
            }
            SpeechKind::Attach { slots } => {
                let base = self.child(node, 0);
                let slots_text: Vec<String> = slots
                    .iter()
                    .enumerate()
                    .map(|(index, slot)| format!("{slot} {}", self.child(node, index + 1)))
                    .collect();
                if slots_text.is_empty() {
                    base
                } else {
                    format!("{base} with {}", slots_text.join(", "))
                }
            }
            SpeechKind::StretchyArrow { symbol, has_below } => {
                let arrow = relation_word(symbol);
                let above = self.child(node, 0);
                if *has_below {
                    format!(
                        "the {arrow} with {above} above and {} below",
                        self.child(node, 1)
                    )
                } else {
                    format!("the {arrow} with {above} above")
                }
            }
            SpeechKind::Boxed => format!("boxed {}", self.child(node, 0)),
            SpeechKind::Cancelled { kind } => {
                let word = match kind {
                    SpeechCancellationKind::Single | SpeechCancellationKind::Reverse => "cancelled",
                    SpeechCancellationKind::Cross => "crossed out",
                };
                format!("{word} {}", self.child(node, 0))
            }
            SpeechKind::Elided => String::new(),
            SpeechKind::Fallback { kind } => format!("unsupported {kind}"),
        }
    }

    fn child(&self, node: &SpeechNode, index: usize) -> String {
        node.children
            .get(index)
            .map(|child| self.render_node(child))
            .unwrap_or_default()
    }

    fn render_sequence(&self, children: &[SpeechNode]) -> String {
        let mut parts = Vec::new();
        let mut index = 0;
        while index < children.len() {
            if let Some((phrase, consumed)) = self.render_leading(children, index) {
                push_if_nonempty(&mut parts, phrase);
                index += consumed;
            } else {
                push_if_nonempty(&mut parts, self.render_node(&children[index]));
                index += 1;
            }
        }
        parts.join(" ")
    }

    fn render_leading(&self, children: &[SpeechNode], index: usize) -> Option<(String, usize)> {
        let node = children.get(index)?;
        match &node.kind {
            SpeechKind::Scripts {
                has_subscript,
                has_superscript,
            } => {
                let base = node.children.first()?;
                if let SpeechKind::Token {
                    role: SpeechRole::Function,
                    text,
                } = &base.kind
                {
                    if *has_subscript
                        && !*has_superscript
                        && let Some(limit_word) = limit_operator_word(text)
                    {
                        let condition = script_subscript(node, *has_subscript, *has_superscript)?;
                        let condition_text = self.render_limit_condition(condition);
                        let phrase = if matches!(text.as_str(), "lim" | "limsup" | "liminf") {
                            format!("the {limit_word} as {condition_text}")
                        } else {
                            format!("the {limit_word} over {condition_text}")
                        };
                        let body_count = body_count(&children[index + 1..]);
                        if body_count > 0 {
                            let body =
                                self.render_sequence(&children[index + 1..index + 1 + body_count]);
                            return Some((format!("{phrase} of {body}"), 1 + body_count));
                        }
                        return Some((phrase, 1));
                    }
                    if !*has_subscript {
                        let function = self.function_power_phrase(base, node, *has_superscript);
                        if let Some((operand, consumed)) =
                            self.consume_function_operand(children, index + 1)
                        {
                            return Some((format!("{function} of {operand}"), 1 + consumed));
                        }
                    }
                }
                if let SpeechKind::Token {
                    role: SpeechRole::LargeOperator,
                    text,
                } = &base.kind
                {
                    let phrase =
                        self.large_operator_phrase(text, node, *has_subscript, *has_superscript);
                    let body_count = body_count(&children[index + 1..]);
                    if body_count > 0 {
                        let body =
                            self.render_sequence(&children[index + 1..index + 1 + body_count]);
                        return Some((format!("{phrase} of {body}"), 1 + body_count));
                    }
                    return Some((phrase, 1));
                }
                None
            }
            SpeechKind::Token {
                role: SpeechRole::Function,
                text,
            } => {
                if let Some((operand, consumed)) =
                    self.consume_function_operand(children, index + 1)
                {
                    return Some((
                        format!("{} of {operand}", function_word(text)),
                        1 + consumed,
                    ));
                }
                None
            }
            SpeechKind::Token {
                role: SpeechRole::LargeOperator,
                text,
            } => {
                let body_count = body_count(&children[index + 1..]);
                if body_count > 0 {
                    let body = self.render_sequence(&children[index + 1..index + 1 + body_count]);
                    return Some((
                        format!("the {} of {body}", large_operator_word(text)),
                        1 + body_count,
                    ));
                }
                None
            }
            _ => None,
        }
    }

    fn consume_function_operand(
        &self,
        children: &[SpeechNode],
        start: usize,
    ) -> Option<(String, usize)> {
        let first = children.get(start)?;
        if let Some(result) = self.consume_parenthesized(children, start) {
            return Some(result);
        }
        if let SpeechKind::Fenced {
            left: Some(left),
            right: Some(right),
        } = &first.kind
            && left == "("
            && right == ")"
            && first.children.len() == 1
        {
            return Some((self.render_node(&first.children[0]), 1));
        }
        if is_operand_candidate(first) {
            return Some((self.render_node(first), 1));
        }
        None
    }

    fn consume_parenthesized(
        &self,
        children: &[SpeechNode],
        start: usize,
    ) -> Option<(String, usize)> {
        let first = children.get(start)?;
        if !matches!(
            &first.kind,
            SpeechKind::Token {
                role: SpeechRole::Delimiter,
                text
            } if text == "("
        ) {
            return None;
        }
        let mut depth = 0usize;
        for (offset, node) in children.iter().enumerate().skip(start) {
            if let SpeechKind::Token {
                role: SpeechRole::Delimiter,
                text,
            } = &node.kind
            {
                match text.as_str() {
                    "(" => depth += 1,
                    ")" => {
                        depth = depth.checked_sub(1)?;
                        if depth == 0 {
                            let inner = self.render_sequence(&children[start + 1..offset]);
                            if inner.is_empty() {
                                return None;
                            }
                            return Some((inner, offset - start + 1));
                        }
                    }
                    _ => {}
                }
            }
        }
        None
    }

    fn function_power_phrase(
        &self,
        base: &SpeechNode,
        script: &SpeechNode,
        has_superscript: bool,
    ) -> String {
        let name = match &base.kind {
            SpeechKind::Token {
                role: SpeechRole::Function,
                text,
            } => function_word(text),
            _ => self.render_node(base),
        };
        if has_superscript && let Some(superscript) = script_superscript(script, false, true) {
            return format!("{name} {}", self.power_suffix(superscript));
        }
        name
    }

    fn render_scripts(
        &self,
        node: &SpeechNode,
        has_subscript: bool,
        has_superscript: bool,
    ) -> String {
        let base = node
            .children
            .first()
            .map(|child| self.grouped(child))
            .unwrap_or_default();
        let subscript = if has_subscript {
            node.children.get(1)
        } else {
            None
        };
        let superscript = script_superscript(node, has_subscript, has_superscript);
        let mut parts = vec![base];
        if let Some(subscript) = subscript {
            parts.push(format!("sub {}", self.render_node(subscript)));
        }
        if let Some(superscript) = superscript {
            parts.push(self.power_suffix(superscript));
        }
        parts.join(" ")
    }

    fn power_suffix(&self, superscript: &SpeechNode) -> String {
        match &superscript.kind {
            SpeechKind::Token {
                role: SpeechRole::Number,
                text,
            } if text == "2" => "squared".to_string(),
            SpeechKind::Token {
                role: SpeechRole::Number,
                text,
            } if text == "3" => "cubed".to_string(),
            _ => format!("to the power {}", self.render_node(superscript)),
        }
    }

    fn grouped(&self, node: &SpeechNode) -> String {
        let text = self.render_node(node);
        if matches!(node.kind, SpeechKind::Sequence) && node.children.len() > 1 {
            format!("({text})")
        } else {
            text
        }
    }

    fn large_operator_phrase(
        &self,
        symbol: &str,
        script: &SpeechNode,
        has_subscript: bool,
        has_superscript: bool,
    ) -> String {
        let word = large_operator_word(symbol);
        let subscript = if has_subscript {
            script_subscript(script, has_subscript, has_superscript)
                .map(|child| self.render_node(child))
        } else {
            None
        };
        let superscript = script_superscript(script, has_subscript, has_superscript)
            .map(|child| self.render_node(child));
        match (subscript, superscript) {
            (Some(subscript), Some(superscript)) => {
                format!("the {word} from {subscript} to {superscript}")
            }
            (Some(subscript), None) => format!("the {word} with lower limit {subscript}"),
            (None, Some(superscript)) => format!("the {word} with upper limit {superscript}"),
            (None, None) => format!("the {word}"),
        }
    }

    fn render_limit_condition(&self, node: &SpeechNode) -> String {
        if let SpeechKind::Sequence = &node.kind
            && node.children.len() == 3
            && let SpeechKind::Token {
                role: SpeechRole::Relation,
                text,
            } = &node.children[1].kind
            && matches!(text.as_str(), "→" | "->" | "\\to")
        {
            return format!(
                "{} approaches {}",
                self.render_node(&node.children[0]),
                self.render_node(&node.children[2])
            );
        }
        self.render_node(node)
    }

    fn render_fenced(&self, node: &SpeechNode, left: Option<&str>, right: Option<&str>) -> String {
        let mut parts = Vec::new();
        if let Some(left) = left {
            push_if_nonempty(&mut parts, delimiter_word(left));
        }
        for child in &node.children {
            push_if_nonempty(&mut parts, self.render_node(child));
        }
        if let Some(right) = right {
            push_if_nonempty(&mut parts, delimiter_word(right));
        }
        parts.join(" ")
    }

    fn render_grid(
        &self,
        node: &SpeechNode,
        kind: &SpeechGridKind,
        rows: usize,
        columns: usize,
    ) -> String {
        let header = match kind {
            SpeechGridKind::Matrix { .. } => format!("the {rows} by {columns} matrix"),
            SpeechGridKind::Array => format!("the {rows} by {columns} array"),
            SpeechGridKind::Cases { .. } => format!("the {rows} cases"),
            SpeechGridKind::Aligned => "the aligned equations".to_string(),
            SpeechGridKind::AlignedAt { columns } => {
                format!("the aligned equations with {columns} column pairs")
            }
            SpeechGridKind::Gathered => "the gathered equations".to_string(),
            SpeechGridKind::Substack => "the substack".to_string(),
        };
        let rows_text: Vec<String> = node
            .children
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let cells: Vec<String> = row
                    .children
                    .iter()
                    .map(|cell| self.render_node(cell))
                    .collect();
                match kind {
                    SpeechGridKind::Cases { .. } if cells.len() == 2 => {
                        format!("case {}: {} if {}", index + 1, cells[0], cells[1])
                    }
                    SpeechGridKind::Cases { .. } => {
                        format!("case {}: {}", index + 1, cells.join(", "))
                    }
                    SpeechGridKind::Aligned | SpeechGridKind::AlignedAt { .. } => {
                        format!("row {}: {}", index + 1, cells.join(" "))
                    }
                    _ => format!("row {}: {}", index + 1, cells.join(", ")),
                }
            })
            .collect();
        if rows_text.is_empty() {
            header
        } else {
            format!("{header}. {}", rows_text.join(". "))
        }
    }

    fn render_grid_row(&self, node: &SpeechNode) -> String {
        node.children
            .iter()
            .map(|cell| self.render_node(cell))
            .filter(|part| !part.trim().is_empty())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn script_subscript(
    node: &SpeechNode,
    has_subscript: bool,
    _has_superscript: bool,
) -> Option<&SpeechNode> {
    if has_subscript {
        node.children.get(1)
    } else {
        None
    }
}

fn script_superscript(
    node: &SpeechNode,
    has_subscript: bool,
    has_superscript: bool,
) -> Option<&SpeechNode> {
    if !has_superscript {
        return None;
    }
    node.children.get(if has_subscript { 2 } else { 1 })
}

fn is_operand_candidate(node: &SpeechNode) -> bool {
    !matches!(
        node.kind,
        SpeechKind::Token {
            role: SpeechRole::Operator
                | SpeechRole::Relation
                | SpeechRole::Punctuation
                | SpeechRole::Delimiter
                | SpeechRole::LargeOperator,
            ..
        } | SpeechKind::Elided
    )
}

fn is_top_level_operator(node: &SpeechNode) -> bool {
    matches!(
        node.kind,
        SpeechKind::Token {
            role: SpeechRole::Operator | SpeechRole::Relation | SpeechRole::Punctuation,
            ..
        }
    )
}

fn body_count(children: &[SpeechNode]) -> usize {
    let mut count = 0;
    for child in children {
        if count > 0 && is_top_level_operator(child) {
            break;
        }
        count += 1;
    }
    count
}

fn render_token(role: SpeechRole, text: &str) -> String {
    match role {
        SpeechRole::Number | SpeechRole::Identifier | SpeechRole::Text => text.to_string(),
        SpeechRole::Function => function_word(text),
        SpeechRole::Delimiter => delimiter_word(text),
        SpeechRole::Punctuation => punctuation_word(text),
        SpeechRole::LargeOperator => large_operator_word(text),
        SpeechRole::Operator => operator_word(text),
        SpeechRole::Relation => relation_word(text),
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
        "limsup" => "limit superior".to_string(),
        "liminf" => "limit inferior".to_string(),
        "max" => "maximum".to_string(),
        "min" => "minimum".to_string(),
        "sup" => "supremum".to_string(),
        "inf" => "infimum".to_string(),
        "log" => "logarithm".to_string(),
        "ln" => "natural logarithm".to_string(),
        "exp" => "exponential".to_string(),
        other => other.to_string(),
    }
}

fn limit_operator_word(name: &str) -> Option<&'static str> {
    match name {
        "lim" => Some("limit"),
        "limsup" => Some("limit superior"),
        "liminf" => Some("limit inferior"),
        "max" => Some("maximum"),
        "min" => Some("minimum"),
        "sup" => Some("supremum"),
        "inf" => Some("infimum"),
        _ => None,
    }
}

fn operator_word(symbol: &str) -> String {
    match symbol {
        "+" => "plus".to_string(),
        "-" | "−" => "minus".to_string(),
        "±" => "plus or minus".to_string(),
        "∓" => "minus or plus".to_string(),
        "*" | "×" | "·" | "⋅" => "times".to_string(),
        "/" => "divided by".to_string(),
        "!" => "factorial".to_string(),
        "⋯" | "…" => "dot dot dot".to_string(),
        "∂" => "partial".to_string(),
        other => symbol_word(other),
    }
}

fn relation_word(symbol: &str) -> String {
    match symbol {
        "=" => "equals".to_string(),
        "≠" => "is not equal to".to_string(),
        "<" => "is less than".to_string(),
        ">" => "is greater than".to_string(),
        "≤" => "is less than or equal to".to_string(),
        "≥" => "is greater than or equal to".to_string(),
        "≈" => "is approximately equal to".to_string(),
        "≡" => "is congruent to".to_string(),
        "∼" => "is similar to".to_string(),
        "∈" => "is an element of".to_string(),
        "∉" => "is not an element of".to_string(),
        "⊂" => "is a subset of".to_string(),
        "⊆" => "is a subset of or equal to".to_string(),
        "→" | "->" => "right arrow".to_string(),
        "←" => "left arrow".to_string(),
        "↔" => "left right arrow".to_string(),
        "↦" => "maps to".to_string(),
        "⇒" => "implies".to_string(),
        "⇔" => "if and only if".to_string(),
        "∴" => "therefore".to_string(),
        "∵" => "because".to_string(),
        other => operator_word(other),
    }
}

fn large_operator_word(symbol: &str) -> String {
    match symbol {
        "∑" => "sum".to_string(),
        "∏" => "product".to_string(),
        "∐" => "coproduct".to_string(),
        "∫" => "integral".to_string(),
        "∬" => "double integral".to_string(),
        "∭" => "triple integral".to_string(),
        "∮" => "contour integral".to_string(),
        "⋃" => "union".to_string(),
        "⋂" => "intersection".to_string(),
        "⨁" => "direct sum".to_string(),
        "⨂" => "direct product".to_string(),
        other => symbol_word(other),
    }
}

fn symbol_word(symbol: &str) -> String {
    match symbol {
        "∞" => "infinity".to_string(),
        "∀" => "for all".to_string(),
        "∃" => "there exists".to_string(),
        "¬" => "not".to_string(),
        "∧" => "and".to_string(),
        "∨" => "or".to_string(),
        ":" => "colon".to_string(),
        other => other.to_string(),
    }
}

fn punctuation_word(symbol: &str) -> String {
    match symbol {
        "," => "comma".to_string(),
        ";" => "semicolon".to_string(),
        ":" => "colon".to_string(),
        "." => "period".to_string(),
        other => other.to_string(),
    }
}

fn delimiter_word(glyph: &str) -> String {
    match glyph {
        "." | "" => String::new(),
        "(" => "open parenthesis".to_string(),
        ")" => "close parenthesis".to_string(),
        "[" => "open bracket".to_string(),
        "]" => "close bracket".to_string(),
        "{" => "open brace".to_string(),
        "}" => "close brace".to_string(),
        "|" => "vertical bar".to_string(),
        "‖" => "double vertical bar".to_string(),
        "⟨" => "left angle bracket".to_string(),
        "⟩" => "right angle bracket".to_string(),
        other => format!("delimiter {other}"),
    }
}

fn push_if_nonempty(parts: &mut Vec<String>, part: String) {
    let trimmed = part.trim();
    if !trimmed.is_empty() {
        parts.push(trimmed.to_string());
    }
}
