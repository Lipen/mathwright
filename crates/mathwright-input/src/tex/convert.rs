//! Conversion from the internal TeX AST to canonical Math IR nodes.

use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSpec, FencedMiddle, GridKind, IrColor, IrNode, LimitsPlacement,
    MathRole, MathVariant, NodeId, NodeKind, PhantomMode as IrPhantomMode,
    SmashMode as IrSmashMode, SourceSpan,
};

use crate::tex::ir::{
    AccentKind, Align, AtomClass, DelimSpec, EnvKind, Expr, FracKind, LimitsMode, MathStyle,
    PhantomMode, SmashMode,
};

pub(crate) fn expr_to_node(expr: &Expr, next_id: &mut NodeId) -> IrNode {
    expr_to_node_with_span(expr, next_id, None)
}

fn expr_to_node_with_span(
    expr: &Expr,
    next_id: &mut NodeId,
    inherited_span: Option<SourceSpan>,
) -> IrNode {
    if let Expr::Spanned { span, body } = expr {
        let mut node = expr_to_node_with_span(body, next_id, Some(*span));
        node.span = Some(*span);
        return node;
    }
    if let Expr::BreakBefore { hint, body } = expr {
        let mut node = expr_to_node_with_span(body, next_id, inherited_span);
        node.presentation.break_before = Some(*hint);
        return node;
    }
    if let Expr::Frac {
        num,
        den,
        kind,
        align,
    } = expr
    {
        return fraction_to_node(num, den, kind, *align, next_id, inherited_span);
    }
    let id = *next_id;
    *next_id += 1;
    let kind = match expr {
        Expr::Symbol { ch, class, style } => {
            let role = role_from_atom(*class);
            let variant = variant_from_style(*style);
            if ch.is_alphabetic() {
                NodeKind::Identifier {
                    text: ch.to_string(),
                    variant,
                    role,
                }
            } else if ch.is_numeric() {
                NodeKind::Number {
                    text: ch.to_string(),
                    variant,
                    role,
                }
            } else {
                NodeKind::Operator {
                    symbol: ch.to_string(),
                    variant,
                    role,
                }
            }
        }
        Expr::Row { atoms } => NodeKind::Row {
            children: atoms
                .iter()
                .map(|atom| expr_to_node(atom, next_id))
                .collect(),
        },
        Expr::Frac { .. } => unreachable!("fractions are handled before allocation"),
        Expr::Radical { degree, body } => NodeKind::Radical {
            radicand: Box::new(expr_to_node(body, next_id)),
            degree: degree
                .as_deref()
                .map(|degree| Box::new(expr_to_node(degree, next_id))),
        },
        Expr::Scripts {
            base,
            sup,
            sub,
            limits,
        } => NodeKind::Scripts {
            base: Box::new(expr_to_node(base, next_id)),
            superscript: sup
                .as_deref()
                .map(|node| Box::new(expr_to_node(node, next_id))),
            subscript: sub
                .as_deref()
                .map(|node| Box::new(expr_to_node(node, next_id))),
            limits: limits_placement_from_mode(*limits),
        },
        Expr::BigOp { op, default_limits } => NodeKind::LargeOperator {
            symbol: *op,
            limits_default: *default_limits,
        },
        Expr::OpName {
            name,
            default_limits,
            class,
        } => NodeKind::OperatorName {
            name: name.clone(),
            limits_default: *default_limits,
            role: role_from_atom(*class),
        },
        Expr::Delim {
            left,
            body,
            right,
            middle,
        } => {
            let body = expr_to_node(body, next_id);
            let middle = middle
                .iter()
                .map(|part| FencedMiddle {
                    delimiter: delimiter_spec_to_ir(&part.delim),
                    body: Box::new(expr_to_node(&part.body, next_id)),
                })
                .collect();
            NodeKind::Fenced {
                left: delimiter_spec_to_ir(left),
                body: Box::new(body),
                right: delimiter_spec_to_ir(right),
                middle,
            }
        }
        Expr::FixedDelim {
            glyph,
            scale: _,
            class,
        } => NodeKind::Delimiter {
            glyph: *glyph,
            role: role_from_atom(*class),
        },
        Expr::Accent { base, kind } => NodeKind::Accent {
            base: Box::new(expr_to_node(base, next_id)),
            accent: accent_to_ir(kind),
        },
        Expr::Brace {
            body,
            annotation,
            over,
        } => NodeKind::Brace {
            body: Box::new(expr_to_node(body, next_id)),
            annotation: annotation
                .as_deref()
                .map(|node| Box::new(expr_to_node(node, next_id))),
            over: *over,
        },
        Expr::Text { value, style: _ } => NodeKind::Text {
            text: value.clone(),
        },
        Expr::FontStyle { body, style } => NodeKind::Style {
            body: Box::new(expr_to_node(body, next_id)),
            variant: variant_from_style(*style),
        },
        Expr::SizeMode {
            body,
            display,
            script_level,
        } => NodeKind::SizeMode {
            body: Box::new(expr_to_node(body, next_id)),
            display: *display,
            script_level: *script_level,
            cramped: false,
        },
        Expr::Space { em } => NodeKind::Space { em: *em },
        Expr::Environment { kind, cols, rows } => NodeKind::Grid {
            kind: grid_kind_to_ir(*kind),
            columns: cols.iter().map(|align| align_to_ir(*align)).collect(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(|cell| expr_to_node(cell, next_id)).collect())
                .collect(),
            augment: None,
        },
        Expr::Overset { over, body, class } => NodeKind::Over {
            annotation: Box::new(expr_to_node(over, next_id)),
            base: Box::new(expr_to_node(body, next_id)),
            role: role_from_atom(*class),
        },
        Expr::Underset { under, body, class } => NodeKind::Under {
            annotation: Box::new(expr_to_node(under, next_id)),
            base: Box::new(expr_to_node(body, next_id)),
            role: role_from_atom(*class),
        },
        Expr::Boxed { body } => NodeKind::Frame {
            body: Box::new(expr_to_node(body, next_id)),
            background: None,
            padding: None,
            border: true,
        },
        Expr::ColorBox { color, body } => NodeKind::Frame {
            body: Box::new(expr_to_node(body, next_id)),
            background: Some(color_to_ir(*color)),
            padding: Some(0.12),
            border: false,
        },
        Expr::Cancel { body, kind } => NodeKind::Strike {
            body: Box::new(expr_to_node(body, next_id)),
            kind: *kind,
        },
        Expr::Phantom { body, mode } => NodeKind::Phantom {
            body: Box::new(expr_to_node(body, next_id)),
            mode: phantom_to_ir(*mode),
        },
        Expr::Smash { body, mode } => NodeKind::Smash {
            body: Box::new(expr_to_node(body, next_id)),
            mode: smash_to_ir(*mode),
        },
        Expr::Lap { body, align } => NodeKind::Lap {
            body: Box::new(expr_to_node(body, next_id)),
            align: align_to_ir(*align),
        },
        Expr::StretchyArrow {
            symbol,
            above,
            below,
        } => NodeKind::StretchyArrow {
            symbol: *symbol,
            above: Box::new(expr_to_node(above, next_id)),
            below: below
                .as_deref()
                .map(|node| Box::new(expr_to_node(node, next_id))),
        },
        Expr::Color { color, body } => NodeKind::Color {
            color: color_to_ir(*color),
            body: Box::new(expr_to_node(body, next_id)),
        },
        Expr::Class { class, body } => NodeKind::RoleOverride {
            role: role_from_atom(*class),
            body: Box::new(expr_to_node(body, next_id)),
        },
        Expr::BreakBefore { .. } => unreachable!("break hints are handled before allocation"),
        Expr::Spanned { .. } => unreachable!("spanned expressions are handled before allocation"),
    };
    let mut node = IrNode::new(id, kind);
    match expr {
        Expr::FixedDelim { scale, .. } => node.presentation.size = Some(*scale),
        Expr::Text { style, .. } if *style != mathwright_ir::TextStyle::NORMAL => {
            node.presentation.text_style = Some(text_style_to_ir(*style));
        }
        _ => {}
    }
    node
}

fn fraction_to_node(
    num: &Expr,
    den: &Expr,
    kind: &FracKind,
    align: Option<Align>,
    next_id: &mut NodeId,
    inherited_span: Option<SourceSpan>,
) -> IrNode {
    let (bar, thickness, left, right, forced_display) = match kind {
        FracKind::Normal | FracKind::Above => (true, None, None, None, None),
        FracKind::Display => (true, None, None, None, Some(true)),
        FracKind::Text => (true, None, None, None, Some(false)),
        FracKind::Atop => (false, None, None, None, None),
        FracKind::Choose | FracKind::Binom => (false, None, Some('('), Some(')'), None),
        FracKind::DisplayBinom => (false, None, Some('('), Some(')'), Some(true)),
        FracKind::TextBinom => (false, None, Some('('), Some(')'), Some(false)),
        FracKind::Genfrac {
            bar,
            rule_thickness,
            left,
            right,
            forced_display,
        } => (*bar, *rule_thickness, *left, *right, *forced_display),
    };
    let outer_id = *next_id;
    *next_id += 1;
    let fraction_id = if left.is_some() || right.is_some() {
        let id = *next_id;
        *next_id += 1;
        id
    } else {
        outer_id
    };
    let mut fraction = IrNode::new(
        fraction_id,
        NodeKind::Fraction {
            numerator: Box::new(expr_to_node(num, next_id)),
            denominator: Box::new(expr_to_node(den, next_id)),
        },
    );
    fraction.presentation.bar = Some(bar);
    fraction.presentation.thickness = thickness;
    fraction.presentation.display = forced_display;
    if let Some(align) = align {
        fraction.presentation.align = Some(align_to_ir(align));
    }
    if fraction_id != outer_id {
        fraction.span = inherited_span;
        let mut fenced = IrNode::new(
            outer_id,
            NodeKind::Fenced {
                left: DelimiterSpec::new(left),
                body: Box::new(fraction),
                right: DelimiterSpec::new(right),
                middle: Vec::new(),
            },
        );
        fenced.span = inherited_span;
        return fenced;
    }
    fraction
}

fn role_from_atom(class: AtomClass) -> MathRole {
    match class {
        AtomClass::Ord => MathRole::Ordinary,
        AtomClass::Op => MathRole::Operator,
        AtomClass::Bin => MathRole::Binary,
        AtomClass::Rel => MathRole::Relation,
        AtomClass::Open => MathRole::Opening,
        AtomClass::Close => MathRole::Closing,
        AtomClass::Punct => MathRole::Punctuation,
        AtomClass::Inner => MathRole::Inner,
    }
}

fn variant_from_style(style: MathStyle) -> MathVariant {
    match style {
        MathStyle::Base | MathStyle::Roman => MathVariant::Normal,
        MathStyle::Bold => MathVariant::Bold,
        MathStyle::BoldItalic => MathVariant::BoldItalic,
        MathStyle::Italic => MathVariant::Italic,
        MathStyle::Blackboard => MathVariant::DoubleStruck,
        MathStyle::Calligraphic => MathVariant::Calligraphic,
        MathStyle::Script => MathVariant::Script,
        MathStyle::Fraktur => MathVariant::Fraktur,
        MathStyle::SansSerif => MathVariant::SansSerif,
        MathStyle::Typewriter => MathVariant::Monospace,
    }
}

fn text_style_to_ir(style: mathwright_ir::TextStyle) -> mathwright_ir::TextStyle {
    style
}

fn color_to_ir(color: IrColor) -> IrColor {
    color
}

fn delimiter_spec_to_ir(spec: &DelimSpec) -> DelimiterSpec {
    let _ = spec.size;
    DelimiterSpec::new(spec.glyph)
}

fn accent_to_ir(kind: &AccentKind) -> AccentSpec {
    match kind {
        AccentKind::Above(ch) => AccentSpec::Above(*ch),
        AccentKind::Below(ch) => AccentSpec::Below(*ch),
        AccentKind::StretchAbove(ch) => AccentSpec::StretchAbove(*ch),
        AccentKind::StretchBelow(ch) => AccentSpec::StretchBelow(*ch),
        AccentKind::Overline => AccentSpec::Overline,
        AccentKind::Underline => AccentSpec::Underline,
        AccentKind::Bar => AccentSpec::Bar,
        AccentKind::Vec => AccentSpec::ArrowAbove,
        AccentKind::Dot { count } => AccentSpec::Dots { count: *count },
    }
}

fn limits_placement_from_mode(mode: LimitsMode) -> LimitsPlacement {
    match mode {
        LimitsMode::Auto => LimitsPlacement::Auto,
        LimitsMode::Forced => LimitsPlacement::Forced,
        LimitsMode::Suppressed => LimitsPlacement::Suppressed,
    }
}

fn align_to_ir(align: Align) -> Alignment {
    match align {
        Align::Left => Alignment::Left,
        Align::Center => Alignment::Center,
        Align::Right => Alignment::Right,
    }
}

fn grid_kind_to_ir(kind: EnvKind) -> GridKind {
    match kind {
        EnvKind::Matrix { left, right } => GridKind::Matrix { left, right },
        EnvKind::Array => GridKind::Array,
        EnvKind::Cases { display } => GridKind::Cases { display },
        EnvKind::Aligned => GridKind::Aligned,
        EnvKind::AlignedAt { columns } => GridKind::AlignedAt { columns },
        EnvKind::Gathered => GridKind::Gathered,
        EnvKind::Substack => GridKind::Substack,
    }
}

fn phantom_to_ir(mode: PhantomMode) -> IrPhantomMode {
    match mode {
        PhantomMode::Full => IrPhantomMode::Full,
        PhantomMode::Horizontal => IrPhantomMode::Horizontal,
        PhantomMode::Vertical => IrPhantomMode::Vertical,
    }
}

fn smash_to_ir(mode: SmashMode) -> IrSmashMode {
    match mode {
        SmashMode::Both => IrSmashMode::Both,
        SmashMode::Top => IrSmashMode::Top,
        SmashMode::Bottom => IrSmashMode::Bottom,
    }
}
