//! TeX frontend conversion to canonical Math IR and internal layout lowering.
//!
//! The public IR is [`mathwright_ir::MathIrDocument`]. The older TeX-oriented [`Expr`] stays
//! private inside the TeX frontend and layout implementation and is never exported as the
//! public IR contract.

use mathwright_font::{LimitKind, MathStyle, MathwrightError, TextStyle as FontTextStyle};
use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSize, DelimiterSpec, DiagnosticStage, GridKind, IrColor,
    IrNode, LimitsPlacement, MATH_IR_SCHEMA_VERSION, MathIrDocument, MathRole, MathVariant, NodeId,
    NodeKind, PhantomMode as IrPhantomMode, SmashMode as IrSmashMode, SourceMapEntry, SourceSpan,
    TextStyle as IrTextStyle,
};
use mathwright_scene::Color;

use crate::ir::{
    AccentKind, Align, AtomClass, DelimSize, DelimSpec, EnvKind, Expr, FracKind, LimitsMode,
    PhantomMode, SmashMode,
};
use crate::limits::Limits;
use crate::parser::parse_tex_with_display;

/// Input format identifier used by the TeX frontend.
pub const TEX_INPUT_FORMAT: &str = "tex";

/// Parses a TeX expression into canonical Math IR.
pub fn parse(tex: &str, limits: &Limits) -> Result<MathIrDocument, MathwrightError> {
    parse_tex_ir(tex, limits, false)
}

/// Parses a TeX expression with an initial display style into canonical Math IR.
pub fn parse_with_display(
    tex: &str,
    limits: &Limits,
    display: bool,
) -> Result<MathIrDocument, MathwrightError> {
    parse_tex_ir(tex, limits, display)
}

/// Deserializes a canonical Math IR document from JSON and validates it.
pub fn parse_ir_json(text: &str) -> Result<MathIrDocument, MathwrightError> {
    Ok(MathIrDocument::from_json(text)?)
}

/// Parses a TeX expression into canonical Math IR.
pub fn parse_tex_ir(
    tex: &str,
    limits: &Limits,
    display: bool,
) -> Result<MathIrDocument, MathwrightError> {
    if tex.len() as u64 > limits.max_input_bytes {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::InputBytes,
            limit: limits.max_input_bytes,
        });
    }
    let expr = parse_tex_with_display(tex, limits, display)?;
    let mut next_id: NodeId = 0;
    let root = expr_to_node(&expr, &mut next_id);
    let mut document = MathIrDocument::new(root)
        .with_input_format(TEX_INPUT_FORMAT)
        .with_display(display);
    if let Some(span) = SourceSpan::new(0, tex.len()) {
        document.expression.span = Some(span);
        document.source_map.push(SourceMapEntry {
            node_id: document.expression.id,
            span,
            input_format: Some(TEX_INPUT_FORMAT.to_string()),
        });
    }
    validate_limits(&document, limits)?;
    document.validate()?;
    Ok(document)
}

/// Converts an internal TeX expression into a canonical IR document.
pub fn expr_to_document(
    expr: &Expr,
    display: bool,
    input_format: &str,
    source_len: usize,
) -> MathIrDocument {
    let mut next_id: NodeId = 0;
    let root = expr_to_node(expr, &mut next_id);
    let mut document = MathIrDocument::new(root)
        .with_input_format(input_format)
        .with_display(display);
    if let Some(span) = SourceSpan::new(0, source_len) {
        document.expression.span = Some(span);
        document.source_map.push(SourceMapEntry {
            node_id: document.expression.id,
            span,
            input_format: Some(input_format.to_string()),
        });
    }
    document
}

/// Lowers a canonical IR document into the internal layout AST while enforcing limits.
pub fn lower_ir_to_expr(
    document: &MathIrDocument,
    limits: &Limits,
) -> Result<Expr, MathwrightError> {
    document.validate()?;
    validate_limits(document, limits)?;
    let mut state = LowerState { nodes: 0 };
    lower_node(&document.expression, limits, 0, &mut state)
}

fn validate_limits(document: &MathIrDocument, limits: &Limits) -> Result<(), MathwrightError> {
    if document.source_map.len() as u64 > limits.max_source_map_entries {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::SourceMapEntries,
            limit: limits.max_source_map_entries,
        });
    }
    let mut state = LimitState { nodes: 0 };
    check_node_limits(&document.expression, 0, limits, &mut state)
}

struct LimitState {
    nodes: u64,
}

fn check_node_limits(
    node: &IrNode,
    depth: u64,
    limits: &Limits,
    state: &mut LimitState,
) -> Result<(), MathwrightError> {
    state.nodes += 1;
    if state.nodes > limits.max_nodes {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::Nodes,
            limit: limits.max_nodes,
        });
    }
    if depth > limits.max_depth {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::Depth,
            limit: limits.max_depth,
        });
    }
    if let NodeKind::Grid { rows, .. } = &node.kind {
        if rows.len() as u64 > limits.max_grid_rows {
            return Err(MathwrightError::ResourceLimit {
                kind: LimitKind::GridRows,
                limit: limits.max_grid_rows,
            });
        }
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0) as u64;
        if columns > limits.max_grid_columns {
            return Err(MathwrightError::ResourceLimit {
                kind: LimitKind::GridColumns,
                limit: limits.max_grid_columns,
            });
        }
    }
    let mut error = None;
    node.visit_children(&mut |child| {
        if error.is_none()
            && let Err(found) = check_node_limits(child, depth + 1, limits, state)
        {
            error = Some(found);
        }
    });
    if let Some(error) = error {
        return Err(error);
    }
    Ok(())
}

fn expr_to_node(expr: &Expr, next_id: &mut NodeId) -> IrNode {
    let id = *next_id;
    *next_id += 1;
    let mut fraction_form: Option<&'static str> = None;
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
        Expr::Frac { num, den, kind } => {
            let (node_kind, form) = fraction_to_kind(num, den, kind, next_id);
            fraction_form = Some(form);
            node_kind
        }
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
        Expr::Delim { left, body, right } => NodeKind::Fenced {
            left: delimiter_spec_to_ir(left.clone()),
            body: Box::new(expr_to_node(body, next_id)),
            right: delimiter_spec_to_ir(right.clone()),
        },
        Expr::FixedDelim {
            glyph,
            scale,
            class,
        } => NodeKind::Delimiter {
            glyph: *glyph,
            scale: *scale,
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
        Expr::Text { value, style } => NodeKind::Text {
            text: value.clone(),
            style: text_style_to_ir(*style),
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
        },
        Expr::Space { em } => NodeKind::Space { em: *em },
        Expr::Environment { kind, cols, rows } => NodeKind::Grid {
            kind: grid_kind_to_ir(*kind),
            columns: cols.iter().map(|align| align_to_ir(*align)).collect(),
            rows: rows
                .iter()
                .map(|row| row.iter().map(|cell| expr_to_node(cell, next_id)).collect())
                .collect(),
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
        },
        Expr::Cancel { body } => NodeKind::Strike {
            body: Box::new(expr_to_node(body, next_id)),
        },
        Expr::Phantom { body, mode } => NodeKind::Phantom {
            body: Box::new(expr_to_node(body, next_id)),
            mode: phantom_to_ir(*mode),
        },
        Expr::Smash { body, mode } => NodeKind::Smash {
            body: Box::new(expr_to_node(body, next_id)),
            mode: smash_to_ir(*mode),
        },
        Expr::Color { color, body } => NodeKind::Color {
            color: color_to_ir(*color),
            body: Box::new(expr_to_node(body, next_id)),
        },
        Expr::Class { class, body } => NodeKind::RoleOverride {
            role: role_from_atom(*class),
            body: Box::new(expr_to_node(body, next_id)),
        },
    };
    let mut node = IrNode::new(id, kind);
    if let Some(form) = fraction_form {
        node.extensions.insert(
            "frontend.tex.fraction".to_string(),
            serde_json::Value::String(form.to_string()),
        );
    }
    node
}

fn fraction_to_kind(
    num: &Expr,
    den: &Expr,
    kind: &FracKind,
    next_id: &mut NodeId,
) -> (NodeKind, &'static str) {
    let (bar, thickness, left, right, forced_display, form) = match kind {
        FracKind::Normal => (true, None, None, None, None, "normal"),
        FracKind::Above => (true, None, None, None, None, "above"),
        FracKind::Display => (true, None, None, None, Some(true), "display"),
        FracKind::Text => (true, None, None, None, Some(false), "text"),
        FracKind::Atop => (false, None, None, None, None, "atop"),
        FracKind::Choose => (false, None, Some('('), Some(')'), None, "choose"),
        FracKind::Binom => (false, None, Some('('), Some(')'), None, "binom"),
        FracKind::DisplayBinom => (
            false,
            None,
            Some('('),
            Some(')'),
            Some(true),
            "display_binom",
        ),
        FracKind::TextBinom => (false, None, Some('('), Some(')'), Some(false), "text_binom"),
        FracKind::Genfrac {
            rule_thickness,
            left,
            right,
        } => (
            rule_thickness.is_none(),
            *rule_thickness,
            *left,
            *right,
            None,
            "genfrac",
        ),
    };
    (
        NodeKind::Fraction {
            numerator: Box::new(expr_to_node(num, next_id)),
            denominator: Box::new(expr_to_node(den, next_id)),
            bar,
            thickness,
            left,
            right,
            forced_display,
        },
        form,
    )
}

struct LowerState {
    nodes: u64,
}

fn lower_node(
    node: &IrNode,
    limits: &Limits,
    depth: u64,
    state: &mut LowerState,
) -> Result<Expr, MathwrightError> {
    state.nodes += 1;
    if state.nodes > limits.max_nodes {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::Nodes,
            limit: limits.max_nodes,
        });
    }
    if depth > limits.max_depth {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::Depth,
            limit: limits.max_depth,
        });
    }
    let mut expr = match &node.kind {
        NodeKind::Row { children } => Expr::Row {
            atoms: children
                .iter()
                .map(|child| lower_node(child, limits, depth + 1, state))
                .collect::<Result<Vec<_>, _>>()?,
        },
        NodeKind::Identifier {
            text,
            variant,
            role,
        }
        | NodeKind::Number {
            text,
            variant,
            role,
        } => lower_symbol_text(text, *variant, *role),
        NodeKind::Operator {
            symbol,
            variant,
            role,
        } => lower_symbol_text(symbol, *variant, *role),
        NodeKind::Fraction {
            numerator,
            denominator,
            bar,
            thickness,
            left,
            right,
            forced_display,
        } => {
            let num = lower_node(numerator, limits, depth + 1, state)?;
            let den = lower_node(denominator, limits, depth + 1, state)?;
            let form = node
                .extensions
                .get("frontend.tex.fraction")
                .and_then(serde_json::Value::as_str);
            let kind =
                fraction_kind_from_ir(*bar, *thickness, *left, *right, *forced_display, form);
            Expr::Frac {
                num: Box::new(num),
                den: Box::new(den),
                kind,
            }
        }
        NodeKind::Radical { radicand, degree } => Expr::Radical {
            degree: degree
                .as_deref()
                .map(|degree| lower_node(degree, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            body: Box::new(lower_node(radicand, limits, depth + 1, state)?),
        },
        NodeKind::Scripts {
            base,
            superscript,
            subscript,
            limits: placement,
        } => Expr::Scripts {
            base: Box::new(lower_node(base, limits, depth + 1, state)?),
            sup: superscript
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            sub: subscript
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            limits: limits_mode_from_placement(*placement),
        },
        NodeKind::LargeOperator {
            symbol,
            limits_default,
        } => Expr::BigOp {
            op: *symbol,
            default_limits: *limits_default,
        },
        NodeKind::OperatorName {
            name,
            limits_default,
            role,
        } => Expr::OpName {
            name: name.clone(),
            default_limits: *limits_default,
            class: atom_from_role(*role),
        },
        NodeKind::Fenced { left, body, right } => Expr::Delim {
            left: delimiter_spec_from_ir(*left),
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            right: delimiter_spec_from_ir(*right),
        },
        NodeKind::Delimiter { glyph, scale, role } => Expr::FixedDelim {
            glyph: *glyph,
            scale: *scale,
            class: atom_from_role(*role),
        },
        NodeKind::Accent { base, accent } => Expr::Accent {
            base: Box::new(lower_node(base, limits, depth + 1, state)?),
            kind: accent_from_ir(accent),
        },
        NodeKind::Brace {
            body,
            annotation,
            over,
        } => Expr::Brace {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            annotation: annotation
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            over: *over,
        },
        NodeKind::Text { text, style } => Expr::Text {
            value: text.clone(),
            style: text_style_from_ir(*style),
        },
        NodeKind::Style { body, variant } => Expr::FontStyle {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            style: style_from_variant(*variant),
        },
        NodeKind::SizeMode {
            body,
            display,
            script_level,
        } => Expr::SizeMode {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            display: *display,
            script_level: *script_level,
        },
        NodeKind::Space { em } => Expr::Space { em: *em },
        NodeKind::Grid {
            kind,
            columns,
            rows,
        } => Expr::Environment {
            kind: grid_kind_from_ir(*kind),
            cols: columns.iter().map(|align| align_from_ir(*align)).collect(),
            rows: rows
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|cell| lower_node(cell, limits, depth + 1, state))
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()?,
        },
        NodeKind::Over {
            annotation,
            base,
            role,
        } => Expr::Overset {
            over: Box::new(lower_node(annotation, limits, depth + 1, state)?),
            body: Box::new(lower_node(base, limits, depth + 1, state)?),
            class: atom_from_role(*role),
        },
        NodeKind::Under {
            annotation,
            base,
            role,
        } => Expr::Underset {
            under: Box::new(lower_node(annotation, limits, depth + 1, state)?),
            body: Box::new(lower_node(base, limits, depth + 1, state)?),
            class: atom_from_role(*role),
        },
        NodeKind::Frame { body } => Expr::Boxed {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
        },
        NodeKind::Strike { body } => Expr::Cancel {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
        },
        NodeKind::Phantom { body, mode } => Expr::Phantom {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            mode: phantom_from_ir(*mode),
        },
        NodeKind::Smash { body, mode } => Expr::Smash {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            mode: smash_from_ir(*mode),
        },
        NodeKind::Color { color, body } => Expr::Color {
            color: color_from_ir(*color),
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
        },
        NodeKind::RoleOverride { role, body } => Expr::Class {
            class: atom_from_role(*role),
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
        },
        NodeKind::Group { body } => lower_node(body, limits, depth + 1, state)?,
    };
    if let Some(variant) = node.presentation.variant {
        expr = Expr::FontStyle {
            body: Box::new(expr),
            style: style_from_variant(variant),
        };
    }
    if let Some(color) = node.presentation.color {
        expr = Expr::Color {
            color: color_from_ir(color),
            body: Box::new(expr),
        };
    }
    Ok(expr)
}

fn lower_symbol_text(text: &str, variant: MathVariant, role: MathRole) -> Expr {
    let style = style_from_variant(variant);
    let class = atom_from_role(role);
    let mut atoms = Vec::new();
    for ch in text.chars() {
        atoms.push(Expr::Symbol { ch, class, style });
    }
    match atoms.len() {
        0 => Expr::Row { atoms },
        1 => atoms.pop().unwrap_or(Expr::Row { atoms }),
        _ => Expr::Row { atoms },
    }
}

fn fraction_kind_from_ir(
    bar: bool,
    thickness: Option<f64>,
    left: Option<char>,
    right: Option<char>,
    forced_display: Option<bool>,
    form: Option<&str>,
) -> FracKind {
    if let Some(form) = form {
        match form {
            "normal" => return FracKind::Normal,
            "above" => return FracKind::Above,
            "display" => return FracKind::Display,
            "text" => return FracKind::Text,
            "atop" => return FracKind::Atop,
            "choose" => return FracKind::Choose,
            "binom" => return FracKind::Binom,
            "display_binom" => return FracKind::DisplayBinom,
            "text_binom" => return FracKind::TextBinom,
            "genfrac" => {
                return FracKind::Genfrac {
                    rule_thickness: thickness,
                    left,
                    right,
                };
            }
            _ => {}
        }
    }
    if !bar {
        if left == Some('(') && right == Some(')') {
            return match forced_display {
                Some(true) => FracKind::DisplayBinom,
                Some(false) => FracKind::TextBinom,
                None => FracKind::Binom,
            };
        }
        if left.is_none() && right.is_none() && thickness.is_none() {
            return FracKind::Atop;
        }
    }
    if thickness.is_none() && left.is_none() && right.is_none() {
        return match forced_display {
            Some(true) => FracKind::Display,
            Some(false) => FracKind::Text,
            None if bar => FracKind::Normal,
            None => FracKind::Atop,
        };
    }
    FracKind::Genfrac {
        rule_thickness: thickness,
        left,
        right,
    }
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

fn atom_from_role(role: MathRole) -> AtomClass {
    match role {
        MathRole::Ordinary => AtomClass::Ord,
        MathRole::Operator => AtomClass::Op,
        MathRole::Binary => AtomClass::Bin,
        MathRole::Relation => AtomClass::Rel,
        MathRole::Opening => AtomClass::Open,
        MathRole::Closing => AtomClass::Close,
        MathRole::Punctuation => AtomClass::Punct,
        MathRole::Inner => AtomClass::Inner,
        MathRole::Fence => AtomClass::Open,
    }
}

fn variant_from_style(style: MathStyle) -> MathVariant {
    match style {
        MathStyle::Base | MathStyle::Roman => MathVariant::Normal,
        MathStyle::Bold => MathVariant::Bold,
        MathStyle::Italic => MathVariant::Italic,
        MathStyle::Blackboard => MathVariant::DoubleStruck,
        MathStyle::Calligraphic | MathStyle::Script => MathVariant::Script,
        MathStyle::Fraktur => MathVariant::Fraktur,
        MathStyle::SansSerif => MathVariant::SansSerif,
        MathStyle::Typewriter => MathVariant::Monospace,
    }
}

fn style_from_variant(variant: MathVariant) -> MathStyle {
    match variant {
        MathVariant::Normal => MathStyle::Roman,
        MathVariant::Italic => MathStyle::Italic,
        MathVariant::Bold => MathStyle::Bold,
        MathVariant::BoldItalic | MathVariant::BoldScript => MathStyle::Bold,
        MathVariant::Script => MathStyle::Calligraphic,
        MathVariant::Fraktur | MathVariant::BoldFraktur => MathStyle::Fraktur,
        MathVariant::DoubleStruck => MathStyle::Blackboard,
        MathVariant::SansSerif | MathVariant::SansSerifBold => MathStyle::SansSerif,
        MathVariant::Monospace => MathStyle::Typewriter,
    }
}

fn text_style_to_ir(style: FontTextStyle) -> IrTextStyle {
    IrTextStyle {
        bold: style.bold,
        italic: style.italic,
        mono: style.mono,
    }
}

fn text_style_from_ir(style: IrTextStyle) -> FontTextStyle {
    FontTextStyle {
        bold: style.bold,
        italic: style.italic,
        mono: style.mono,
    }
}

fn color_to_ir(color: Color) -> IrColor {
    IrColor {
        r: color.r,
        g: color.g,
        b: color.b,
        a: color.a,
    }
}

fn color_from_ir(color: IrColor) -> Color {
    Color {
        r: color.r,
        g: color.g,
        b: color.b,
        a: color.a,
    }
}

fn delimiter_spec_to_ir(spec: DelimSpec) -> DelimiterSpec {
    DelimiterSpec {
        glyph: spec.glyph,
        size: match spec.size {
            DelimSize::Auto => DelimiterSize::Auto,
            DelimSize::Fixed(scale) => DelimiterSize::Fixed(scale),
        },
    }
}

fn delimiter_spec_from_ir(spec: DelimiterSpec) -> DelimSpec {
    DelimSpec {
        glyph: spec.glyph,
        size: match spec.size {
            DelimiterSize::Auto => DelimSize::Auto,
            DelimiterSize::Fixed(scale) => DelimSize::Fixed(scale),
        },
    }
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

fn accent_from_ir(spec: &AccentSpec) -> AccentKind {
    match spec {
        AccentSpec::Above(ch) => AccentKind::Above(*ch),
        AccentSpec::Below(ch) => AccentKind::Below(*ch),
        AccentSpec::StretchAbove(ch) => AccentKind::StretchAbove(*ch),
        AccentSpec::StretchBelow(ch) => AccentKind::StretchBelow(*ch),
        AccentSpec::Overline => AccentKind::Overline,
        AccentSpec::Underline => AccentKind::Underline,
        AccentSpec::Bar => AccentKind::Bar,
        AccentSpec::ArrowAbove => AccentKind::Vec,
        AccentSpec::Dots { count } => AccentKind::Dot { count: *count },
    }
}

fn limits_placement_from_mode(mode: LimitsMode) -> LimitsPlacement {
    match mode {
        LimitsMode::Auto => LimitsPlacement::Auto,
        LimitsMode::Forced => LimitsPlacement::Forced,
        LimitsMode::Suppressed => LimitsPlacement::Suppressed,
    }
}

fn limits_mode_from_placement(placement: LimitsPlacement) -> LimitsMode {
    match placement {
        LimitsPlacement::Auto => LimitsMode::Auto,
        LimitsPlacement::Forced => LimitsMode::Forced,
        LimitsPlacement::Suppressed => LimitsMode::Suppressed,
    }
}

fn align_to_ir(align: Align) -> Alignment {
    match align {
        Align::Left => Alignment::Left,
        Align::Center => Alignment::Center,
        Align::Right => Alignment::Right,
    }
}

fn align_from_ir(align: Alignment) -> Align {
    match align {
        Alignment::Left => Align::Left,
        Alignment::Center => Align::Center,
        Alignment::Right => Align::Right,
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

fn grid_kind_from_ir(kind: GridKind) -> EnvKind {
    match kind {
        GridKind::Matrix { left, right } => EnvKind::Matrix { left, right },
        GridKind::Array => EnvKind::Array,
        GridKind::Cases { display } => EnvKind::Cases { display },
        GridKind::Aligned => EnvKind::Aligned,
        GridKind::AlignedAt { columns } => EnvKind::AlignedAt { columns },
        GridKind::Gathered => EnvKind::Gathered,
        GridKind::Substack => EnvKind::Substack,
    }
}

fn phantom_to_ir(mode: PhantomMode) -> IrPhantomMode {
    match mode {
        PhantomMode::Full => IrPhantomMode::Full,
        PhantomMode::Horizontal => IrPhantomMode::Horizontal,
        PhantomMode::Vertical => IrPhantomMode::Vertical,
    }
}

fn phantom_from_ir(mode: IrPhantomMode) -> PhantomMode {
    match mode {
        IrPhantomMode::Full => PhantomMode::Full,
        IrPhantomMode::Horizontal => PhantomMode::Horizontal,
        IrPhantomMode::Vertical => PhantomMode::Vertical,
    }
}

fn smash_to_ir(mode: SmashMode) -> IrSmashMode {
    match mode {
        SmashMode::Both => IrSmashMode::Both,
        SmashMode::Top => IrSmashMode::Top,
        SmashMode::Bottom => IrSmashMode::Bottom,
    }
}

fn smash_from_ir(mode: IrSmashMode) -> SmashMode {
    match mode {
        IrSmashMode::Both => SmashMode::Both,
        IrSmashMode::Top => SmashMode::Top,
        IrSmashMode::Bottom => SmashMode::Bottom,
    }
}

/// Returns the current canonical schema version for diagnostics or capabilities output.
pub fn math_ir_schema_version() -> &'static str {
    MATH_IR_SCHEMA_VERSION
}

/// Returns a diagnostic suitable for invalid IR errors.
pub fn ir_diagnostic(error: &mathwright_ir::IrError) -> mathwright_ir::Diagnostic {
    mathwright_ir::Diagnostic::error("ir_invalid", DiagnosticStage::Ir, error.message())
}
