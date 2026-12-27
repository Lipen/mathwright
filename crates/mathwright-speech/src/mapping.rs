//! Deterministic lowering of Math IR into a neutral `speech/1` plan.

use mathwright_ir::{
    AccentSpec, DelimiterSpec, FencedMiddle, GridKind, IrNode, MathIrDocument, MathRole, NodeKind,
    SourceSpan, StrikeKind,
};

use crate::types::{
    SpeechCancellationKind, SpeechDocument, SpeechGridKind, SpeechKind, SpeechNode, SpeechRole,
};

/// Builds a neutral `speech/1` plan from a canonical Math IR document.
pub fn to_speech_document(document: &MathIrDocument) -> SpeechDocument {
    SpeechDocument::new(map_node(&document.expression))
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
        } => map_scripts(node, base, superscript.as_deref(), subscript.as_deref()),
        NodeKind::LargeOperator { symbol, .. } => {
            token(node, SpeechRole::LargeOperator, symbol.to_string())
        }
        NodeKind::OperatorName { name, .. } => token(node, SpeechRole::Function, name.clone()),
        NodeKind::Fenced {
            left,
            right,
            body,
            middle,
        } => map_fenced(node, left, right, body, middle),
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
        | NodeKind::Color { body, .. }
        | NodeKind::RoleOverride { body, .. }
        | NodeKind::Group { body }
        | NodeKind::Smash { body, .. }
        | NodeKind::Lap { body, .. } => wrap(node, SpeechKind::Transparent, vec![map_node(body)]),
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
                    kind: speech_grid_kind(kind),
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
        NodeKind::Frame { body, border, .. } => {
            if *border {
                wrap(node, SpeechKind::Boxed, vec![map_node(body)])
            } else {
                wrap(node, SpeechKind::Transparent, vec![map_node(body)])
            }
        }
        NodeKind::Strike { body, kind } => wrap(
            node,
            SpeechKind::Cancelled {
                kind: cancellation_kind(*kind),
            },
            vec![map_node(body)],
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

fn map_children(children: &[IrNode]) -> Vec<SpeechNode> {
    children.iter().map(map_node).collect()
}

fn map_fenced(
    node: &IrNode,
    left: &DelimiterSpec,
    right: &DelimiterSpec,
    body: &IrNode,
    middle: &[FencedMiddle],
) -> SpeechNode {
    let left_glyph = left.glyph;
    let right_glyph = right.glyph;

    if middle.is_empty()
        && left_glyph == Some('(')
        && right_glyph == Some(')')
        && let Some((numerator, denominator)) = binomial_fraction(body)
    {
        return normalized(
            node,
            &[body, numerator, denominator],
            SpeechKind::Binomial,
            vec![map_node(numerator), map_node(denominator)],
        );
    }
    if middle.is_empty() && left_glyph == Some('|') && right_glyph == Some('|') {
        return wrap(node, SpeechKind::AbsoluteValue, vec![map_node(body)]);
    }
    if middle.len() == 1
        && left_glyph == Some('{')
        && right_glyph == Some('}')
        && let Some(part) = middle.first()
        && part.delimiter.glyph == Some('|')
    {
        return normalized(
            node,
            &[body, &part.body],
            SpeechKind::SetBuilder,
            vec![map_node(body), map_node(&part.body)],
        );
    }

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
            left: left_glyph.map(|glyph| glyph.to_string()),
            right: right_glyph.map(|glyph| glyph.to_string()),
        },
        children,
    )
}

fn binomial_fraction(node: &IrNode) -> Option<(&IrNode, &IrNode)> {
    match &node.kind {
        NodeKind::Fraction {
            numerator,
            denominator,
        } if node.presentation.bar == Some(false) => {
            Some((numerator.as_ref(), denominator.as_ref()))
        }
        NodeKind::Row { children } if children.len() == 1 => binomial_fraction(&children[0]),
        _ => None,
    }
}

fn map_scripts(
    node: &IrNode,
    base: &IrNode,
    superscript: Option<&IrNode>,
    subscript: Option<&IrNode>,
) -> SpeechNode {
    if let NodeKind::Brace {
        body,
        annotation: None,
        over,
    } = &base.kind
    {
        if *over {
            if let Some(annotation) = superscript
                && subscript.is_none()
            {
                return normalized(
                    node,
                    &[base, annotation],
                    SpeechKind::Brace {
                        over: true,
                        has_annotation: true,
                    },
                    vec![map_node(body), map_node(annotation)],
                );
            }
        } else if let Some(annotation) = subscript
            && superscript.is_none()
        {
            return normalized(
                node,
                &[base, annotation],
                SpeechKind::Brace {
                    over: false,
                    has_annotation: true,
                },
                vec![map_node(body), map_node(annotation)],
            );
        }
    }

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

fn delimiter_text(spec: &DelimiterSpec) -> Option<String> {
    spec.glyph.map(|glyph| glyph.to_string())
}

fn token(node: &IrNode, role: SpeechRole, text: String) -> SpeechNode {
    wrap(node, SpeechKind::Token { role, text }, Vec::new())
}

fn wrap(node: &IrNode, kind: SpeechKind, children: Vec<SpeechNode>) -> SpeechNode {
    SpeechNode {
        node: Some(node.id),
        span: node.span,
        kind,
        children,
    }
}

fn normalized(
    node: &IrNode,
    extras: &[&IrNode],
    kind: SpeechKind,
    children: Vec<SpeechNode>,
) -> SpeechNode {
    SpeechNode {
        node: Some(node.id),
        span: node.span.or_else(|| combine_spans(extras)),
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

fn combine_spans(nodes: &[&IrNode]) -> Option<SourceSpan> {
    let mut spans = nodes.iter().filter_map(|node| node.span);
    let first = spans.next()?;
    let mut start = first.start;
    let mut end = first.end;
    for span in spans {
        start = start.min(span.start);
        end = end.max(span.end);
    }
    Some(SourceSpan { start, end })
}

fn operator_role(role: MathRole) -> SpeechRole {
    match role {
        MathRole::Relation => SpeechRole::Relation,
        MathRole::Punctuation => SpeechRole::Punctuation,
        MathRole::Opening | MathRole::Closing | MathRole::Fence => SpeechRole::Delimiter,
        MathRole::Ordinary | MathRole::Operator | MathRole::Binary | MathRole::Inner => {
            SpeechRole::Operator
        }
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

fn speech_grid_kind(kind: &GridKind) -> SpeechGridKind {
    match kind {
        GridKind::Matrix { left, right } => SpeechGridKind::Matrix {
            left: left.map(|glyph| glyph.to_string()),
            right: right.map(|glyph| glyph.to_string()),
        },
        GridKind::Array => SpeechGridKind::Array,
        GridKind::Cases { display } => SpeechGridKind::Cases { display: *display },
        GridKind::Aligned => SpeechGridKind::Aligned,
        GridKind::AlignedAt { columns } => SpeechGridKind::AlignedAt { columns: *columns },
        GridKind::Gathered => SpeechGridKind::Gathered,
        GridKind::Substack => SpeechGridKind::Substack,
    }
}

fn cancellation_kind(kind: StrikeKind) -> SpeechCancellationKind {
    match kind {
        StrikeKind::Single => SpeechCancellationKind::Single,
        StrikeKind::Reverse => SpeechCancellationKind::Reverse,
        StrikeKind::Cross => SpeechCancellationKind::Cross,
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
        '¯' | '\u{0304}' => "overline".to_string(),
        '´' | '\u{0301}' => "acute".to_string(),
        '`' | '\u{0300}' => "grave".to_string(),
        '˙' | '\u{0307}' => "dot".to_string(),
        '¨' | '\u{0308}' => "double dot".to_string(),
        '˘' | '\u{0306}' => "breve".to_string(),
        'ˇ' | '\u{030C}' => "caron".to_string(),
        '\u{20D7}' | '→' => "vector arrow".to_string(),
        other => format!("accent {other}"),
    }
}
