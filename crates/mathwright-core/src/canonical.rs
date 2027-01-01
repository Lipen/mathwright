//! Canonical Math IR input wrappers and internal layout lowering.
//!
//! Frontend parsing lives in `mathwright-input`; this module maps frontend results and structured errors into the core engine error model and lowers IR for layout.

use std::collections::BTreeMap;

use mathwright_font::{LimitKind, MathStyle, MathwrightError, TextStyle as FontTextStyle};
use mathwright_input::{
    InputError, InputFormat, InputLimits, ParseOptions, ParsedInput, PartialParsedInput, Preamble,
    parse_partial_with_preamble, parse_with_format, parse_with_preamble,
};
use mathwright_ir::{
    AccentSpec, Alignment, DelimiterSize, DelimiterSpec, DiagnosticStage, GridKind, IrColor,
    IrNode, LimitsPlacement, MATH_IR_SCHEMA_VERSION, MathIrDocument, MathRole, MathVariant, NodeId,
    NodeKind, PhantomMode as IrPhantomMode, SmashMode as IrSmashMode, TextStyle as IrTextStyle,
};
use mathwright_model::BlockId;
use mathwright_scene::Color;

use crate::ir::{
    AccentKind, Align, AtomClass, DelimMiddle, DelimSize, DelimSpec, EnvKind, Expr, FracKind,
    LimitsMode, PhantomMode, SmashMode,
};
use crate::limits::Limits;

/// Input format identifier used by the TeX frontend.
pub const TEX_INPUT_FORMAT: &str = "tex";

/// Converts core engine limits into the frontend limit contract.
pub fn input_limits(limits: &Limits) -> InputLimits {
    InputLimits {
        max_input_bytes: limits.max_input_bytes,
        max_recursion_depth: limits.max_recursion_depth,
        max_nodes: limits.max_nodes,
        max_depth: limits.max_depth,
        max_source_map_entries: limits.max_source_map_entries,
        max_grid_rows: limits.max_grid_rows,
        max_grid_columns: limits.max_grid_columns,
    }
}

/// Maps a frontend error into the shared engine error type.
pub fn map_input_error(
    error: InputError,
    source: &[u8],
    fallback_format: Option<InputFormat>,
) -> MathwrightError {
    let text = std::str::from_utf8(source).unwrap_or("");
    let format = error
        .format
        .or(fallback_format)
        .map(|format| format.as_str().to_string());
    let offset = error.offset();
    match error.code.as_str() {
        "parse" => MathwrightError::parse(error.message, offset.unwrap_or(0), text),
        "unsupported" => {
            let command = error
                .details
                .as_ref()
                .and_then(|details| details.get("command"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string();
            MathwrightError::unsupported(command, error.offset().unwrap_or(0), text)
        }
        "resource_limit" => {
            let kind_name = error
                .details
                .as_ref()
                .and_then(|details| details.get("limit_name"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or("input_bytes");
            let limit = error
                .details
                .as_ref()
                .and_then(|details| details.get("limit"))
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0);
            MathwrightError::ResourceLimit {
                kind: limit_kind_from_name(kind_name),
                limit,
                actual: error
                    .details
                    .as_ref()
                    .and_then(|details| details.get("actual"))
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(limit),
            }
        }
        _ => {
            let location = error
                .span
                .and_then(|span| mathwright_ir::SourceIndex::new(text).location(span.start));
            MathwrightError::Frontend {
                code: error.code,
                message: error.message.into(),
                span: error.span,
                path: error.path.map(String::into_boxed_str),
                format: format.map(String::into_boxed_str),
                details: error.details.map(Box::new),
                line: location
                    .and_then(|l| u32::try_from(l.line).ok())
                    .unwrap_or(0),
                column: location
                    .and_then(|l| u32::try_from(l.column).ok())
                    .unwrap_or(0),
            }
        }
    }
}

fn limit_kind_from_name(name: &str) -> LimitKind {
    match name {
        "recursion_depth" => LimitKind::RecursionDepth,
        "nodes" => LimitKind::Nodes,
        "depth" => LimitKind::Depth,
        "source_map_entries" => LimitKind::SourceMapEntries,
        "grid_rows" => LimitKind::GridRows,
        "grid_columns" => LimitKind::GridColumns,
        _ => LimitKind::InputBytes,
    }
}

/// Parses any supported input format into a parsed result and mapping diagnostics.
pub fn parse_input(
    input: &[u8],
    format: InputFormat,
    options: ParseOptions,
    limits: &Limits,
) -> Result<ParsedInput, MathwrightError> {
    let fallback = (format != InputFormat::Auto).then_some(format);
    parse_with_format(input, format, &options, &input_limits(limits))
        .map_err(|error| map_input_error(error, input, fallback))
}

/// Parses bytes with opt-in partial recovery using an explicit preamble.
pub(crate) fn parse_partial_input_with_preamble(
    input: &[u8],
    format: InputFormat,
    options: ParseOptions,
    limits: &Limits,
    preamble: &Preamble,
) -> Result<PartialParsedInput, MathwrightError> {
    let fallback = (format != InputFormat::Auto).then_some(format);
    parse_partial_with_preamble(input, format, &options, &input_limits(limits), preamble)
        .map_err(|error| map_input_error(error, input, fallback))
}

/// Parses any supported input format using an explicit preamble.
pub fn parse_input_with_preamble(
    input: &[u8],
    format: InputFormat,
    options: ParseOptions,
    limits: &Limits,
    preamble: &Preamble,
) -> Result<ParsedInput, MathwrightError> {
    let fallback = (format != InputFormat::Auto).then_some(format);
    parse_with_preamble(input, format, &options, &input_limits(limits), preamble)
        .map_err(|error| map_input_error(error, input, fallback))
}

/// Parses a UTF-8 string in an explicit or auto format.
pub fn parse_input_text(
    input: &str,
    format: InputFormat,
    options: ParseOptions,
    limits: &Limits,
) -> Result<ParsedInput, MathwrightError> {
    parse_input(input.as_bytes(), format, options, limits)
}

/// Parses a UTF-8 string using an explicit preamble.
pub fn parse_input_text_with_preamble(
    input: &str,
    format: InputFormat,
    options: ParseOptions,
    limits: &Limits,
    preamble: &Preamble,
) -> Result<ParsedInput, MathwrightError> {
    parse_input_with_preamble(input.as_bytes(), format, options, limits, preamble)
}

/// Parses a TeX expression into canonical Math IR.
pub fn parse_tex_ir(
    tex: &str,
    limits: &Limits,
    display: bool,
) -> Result<MathIrDocument, MathwrightError> {
    parse_input_text(tex, InputFormat::Tex, ParseOptions { display }, limits)
        .map(|parsed| parsed.document)
}

/// Parses a TeX expression into canonical Math IR using an explicit registry.
pub fn parse_tex_ir_with_preamble(
    tex: &str,
    limits: &Limits,
    display: bool,
    preamble: &Preamble,
) -> Result<MathIrDocument, MathwrightError> {
    parse_input_text_with_preamble(
        tex,
        InputFormat::Tex,
        ParseOptions { display },
        limits,
        preamble,
    )
    .map(|parsed| parsed.document)
}

/// Parses a TeX expression and returns the full frontend result.
pub fn parse_tex_parsed(
    tex: &str,
    limits: &Limits,
    display: bool,
) -> Result<ParsedInput, MathwrightError> {
    parse_input_text(tex, InputFormat::Tex, ParseOptions { display }, limits)
}

/// Parses a TeX expression with an explicit preamble and returns the full result.
pub fn parse_tex_parsed_with_preamble(
    tex: &str,
    limits: &Limits,
    display: bool,
    preamble: &Preamble,
) -> Result<ParsedInput, MathwrightError> {
    parse_input_text_with_preamble(
        tex,
        InputFormat::Tex,
        ParseOptions { display },
        limits,
        preamble,
    )
}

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

/// Lowers a canonical IR document into the internal layout AST while enforcing limits.
pub fn lower_ir_to_expr(
    document: &MathIrDocument,
    limits: &Limits,
) -> Result<Expr, MathwrightError> {
    document.validate()?;
    validate_limits(document, limits)?;
    let mut state = LowerState {
        nodes: 0,
        tags: None,
    };
    lower_node(&document.expression, limits, 0, &mut state)
}

pub(crate) fn lower_ir_to_blocked_expr(
    document: &MathIrDocument,
    limits: &Limits,
    tags: &BTreeMap<NodeId, BlockId>,
) -> Result<Expr, MathwrightError> {
    document.validate()?;
    validate_limits(document, limits)?;
    let mut state = LowerState {
        nodes: 0,
        tags: Some(tags),
    };
    lower_node(&document.expression, limits, 0, &mut state)
}

fn validate_limits(document: &MathIrDocument, limits: &Limits) -> Result<(), MathwrightError> {
    if document.source_map.len() as u64 > limits.max_source_map_entries {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::SourceMapEntries,
            limit: limits.max_source_map_entries,
            actual: document.source_map.len() as u64,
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
            actual: state.nodes,
        });
    }
    if depth > limits.max_depth {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::Depth,
            limit: limits.max_depth,
            actual: depth,
        });
    }
    if let NodeKind::Grid { rows, .. } = &node.kind {
        if rows.len() as u64 > limits.max_grid_rows {
            return Err(MathwrightError::ResourceLimit {
                kind: LimitKind::GridRows,
                limit: limits.max_grid_rows,
                actual: rows.len() as u64,
            });
        }
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0) as u64;
        if columns > limits.max_grid_columns {
            return Err(MathwrightError::ResourceLimit {
                kind: LimitKind::GridColumns,
                limit: limits.max_grid_columns,
                actual: columns,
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
struct LowerState<'a> {
    nodes: u64,
    tags: Option<&'a BTreeMap<NodeId, BlockId>>,
}

fn lower_node<'a>(
    node: &IrNode,
    limits: &Limits,
    depth: u64,
    state: &mut LowerState<'a>,
) -> Result<Expr, MathwrightError> {
    state.nodes += 1;
    if state.nodes > limits.max_nodes {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::Nodes,
            limit: limits.max_nodes,
            actual: state.nodes,
        });
    }
    if depth > limits.max_depth {
        return Err(MathwrightError::ResourceLimit {
            kind: LimitKind::Depth,
            limit: limits.max_depth,
            actual: depth,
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
        } => {
            let num = lower_node(numerator, limits, depth + 1, state)?;
            let den = lower_node(denominator, limits, depth + 1, state)?;
            let kind = fraction_kind_from_ir(
                node.presentation.bar.unwrap_or(true),
                node.presentation.thickness,
                node.presentation.display,
            );
            Expr::Frac {
                num: Box::new(num),
                den: Box::new(den),
                kind,
                align: node
                    .presentation
                    .align
                    .map(align_from_ir)
                    .unwrap_or(Align::Center),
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
        NodeKind::Fenced {
            left,
            body,
            right,
            middle,
        } => {
            let delimiter_size = node
                .presentation
                .delimiter_size
                .unwrap_or(DelimiterSize::Auto);
            Expr::Delim {
                left: delimiter_spec_from_ir(*left, delimiter_size),
                body: Box::new(lower_node(body, limits, depth + 1, state)?),
                right: delimiter_spec_from_ir(*right, delimiter_size),
                middle: middle
                    .iter()
                    .map(|part| {
                        Ok(DelimMiddle {
                            delim: delimiter_spec_from_ir(part.delimiter, delimiter_size),
                            body: Box::new(lower_node(&part.body, limits, depth + 1, state)?),
                        })
                    })
                    .collect::<Result<Vec<_>, MathwrightError>>()?,
            }
        }
        NodeKind::Delimiter { glyph, role } => Expr::FixedDelim {
            glyph: *glyph,
            scale: node.presentation.size.unwrap_or(1.0),
            class: atom_from_role(*role),
            horizontal: node.presentation.horizontal.unwrap_or(false),
        },
        NodeKind::Middle { glyph } => Expr::Middle {
            glyph: *glyph,
            class: AtomClass::Inner,
        },
        NodeKind::Accent { base, accent } => Expr::Accent {
            base: Box::new(lower_node(base, limits, depth + 1, state)?),
            kind: accent_from_ir(accent),
            scale: node.presentation.accent_scale,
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
        NodeKind::Text { text } => Expr::Text {
            value: text.clone(),
            style: text_style_from_ir(node.presentation.text_style.unwrap_or(IrTextStyle::NORMAL)),
        },
        NodeKind::Style { body, variant } => Expr::FontStyle {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            style: style_from_variant(*variant),
        },
        NodeKind::SizeMode {
            body,
            display,
            script_level,
            cramped,
        } => Expr::SizeMode {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            display: *display,
            script_level: *script_level,
            cramped: *cramped,
        },
        NodeKind::Space { em } => Expr::Space { em: *em },
        NodeKind::Grid {
            kind,
            columns,
            rows,
            augment,
        } => {
            let lowered: Vec<Vec<Expr>> = rows
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|cell| lower_node(cell, limits, depth + 1, state))
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()?;
            let reverse = node.presentation.reverse.unwrap_or(false);
            let kind = match *kind {
                GridKind::Cases { display } => EnvKind::Cases {
                    display,
                    reversed: reverse,
                },
                other => grid_kind_from_ir(other),
            };
            Expr::Environment {
                kind,
                cols: columns.iter().map(|align| align_from_ir(*align)).collect(),
                rows: lowered,
                augment: *augment,
                row_gap: node.presentation.row_gap,
                column_gap: node.presentation.column_gap,
            }
        }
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
        NodeKind::Frame {
            body,
            background,
            padding,
            border,
        } => Expr::Boxed {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            background: background.map(color_from_ir),
            padding: *padding,
            border: *border,
        },
        NodeKind::Strike { body, kind } => Expr::Cancel {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            kind: *kind,
            length_percent: node.presentation.length_percent,
            length_em: node.presentation.length_em,
            inverted: node.presentation.inverted.unwrap_or(false),
            cross: node.presentation.cross.unwrap_or(false),
            angle: node.presentation.angle,
            stroke_width: node.presentation.stroke_width,
            stroke_color: node.presentation.stroke_color.map(color_from_ir),
        },
        NodeKind::Attach {
            base,
            top,
            bottom,
            top_left,
            bottom_left,
            top_right,
            bottom_right,
        } => Expr::Attach {
            base: Box::new(lower_node(base, limits, depth + 1, state)?),
            top: top
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            bottom: bottom
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            top_left: top_left
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            bottom_left: bottom_left
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            top_right: top_right
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
            bottom_right: bottom_right
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
        },
        NodeKind::Phantom { body, mode } => Expr::Phantom {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            mode: phantom_from_ir(*mode),
        },
        NodeKind::Smash { body, mode } => Expr::Smash {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            mode: smash_from_ir(*mode),
        },
        NodeKind::Lap { body, align } => Expr::Lap {
            body: Box::new(lower_node(body, limits, depth + 1, state)?),
            align: align_from_ir(*align),
        },
        NodeKind::StretchyArrow {
            symbol,
            above,
            below,
        } => Expr::StretchyArrow {
            symbol: *symbol,
            above: Box::new(lower_node(above, limits, depth + 1, state)?),
            below: below
                .as_deref()
                .map(|node| lower_node(node, limits, depth + 1, state).map(Box::new))
                .transpose()?,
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
    if let Some(size) = node.presentation.size
        && !matches!(node.kind, NodeKind::Delimiter { .. })
    {
        expr = Expr::Scale {
            body: Box::new(expr),
            factor: size,
        };
    }
    if node.presentation.cramped == Some(true) {
        expr = Expr::Cramped {
            body: Box::new(expr),
        };
    }
    if let Some(block_id) = state.tags.and_then(|tags| tags.get(&node.id).copied()) {
        expr = Expr::BlockTag {
            block_id,
            body: Box::new(expr),
        };
    }
    if let Some(hint) = node.presentation.break_before {
        expr = Expr::BreakBefore {
            hint,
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
    forced_display: Option<bool>,
) -> FracKind {
    if thickness.is_none() {
        match (bar, forced_display) {
            (true, None) => return FracKind::Normal,
            (true, Some(true)) => return FracKind::Display,
            (true, Some(false)) => return FracKind::Text,
            (false, None) => return FracKind::Atop,
            (false, Some(_)) => {}
        }
    }
    FracKind::Genfrac {
        bar,
        rule_thickness: thickness,
        left: None,
        right: None,
        forced_display,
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
fn style_from_variant(variant: MathVariant) -> MathStyle {
    match variant {
        MathVariant::Normal => MathStyle::Roman,
        MathVariant::Italic => MathStyle::Italic,
        MathVariant::Bold => MathStyle::Bold,
        MathVariant::BoldItalic => MathStyle::BoldItalic,
        MathVariant::BoldScript => MathStyle::Bold,
        MathVariant::Calligraphic => MathStyle::Calligraphic,
        MathVariant::Script => MathStyle::Script,
        MathVariant::Fraktur | MathVariant::BoldFraktur => MathStyle::Fraktur,
        MathVariant::DoubleStruck => MathStyle::Blackboard,
        MathVariant::SansSerif => MathStyle::SansSerif,
        MathVariant::SansSerifBold => MathStyle::SansSerifBold,
        MathVariant::Monospace => MathStyle::Typewriter,
    }
}
fn text_style_from_ir(style: IrTextStyle) -> FontTextStyle {
    FontTextStyle {
        bold: style.bold,
        italic: style.italic,
        mono: style.mono,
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
fn delimiter_spec_from_ir(spec: DelimiterSpec, size: DelimiterSize) -> DelimSpec {
    DelimSpec {
        glyph: spec.glyph,
        size: match size {
            DelimiterSize::Auto => DelimSize::Auto,
            DelimiterSize::Fixed(scale) => DelimSize::Fixed(scale),
            DelimiterSize::Relative(scale) => DelimSize::Relative(scale),
        },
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
fn limits_mode_from_placement(placement: LimitsPlacement) -> LimitsMode {
    match placement {
        LimitsPlacement::Auto => LimitsMode::Auto,
        LimitsPlacement::Forced => LimitsMode::Forced,
        LimitsPlacement::Suppressed => LimitsMode::Suppressed,
    }
}
fn align_from_ir(align: Alignment) -> Align {
    match align {
        Alignment::Left => Align::Left,
        Alignment::Center => Align::Center,
        Alignment::Right => Align::Right,
    }
}
fn grid_kind_from_ir(kind: GridKind) -> EnvKind {
    match kind {
        GridKind::Matrix { left, right } => EnvKind::Matrix { left, right },
        GridKind::Array => EnvKind::Array,
        GridKind::Cases { display } => EnvKind::Cases {
            display,
            reversed: false,
        },
        GridKind::Aligned => EnvKind::Aligned,
        GridKind::AlignedAt { columns } => EnvKind::AlignedAt { columns },
        GridKind::Gathered => EnvKind::Gathered,
        GridKind::Substack => EnvKind::Substack,
    }
}
fn phantom_from_ir(mode: IrPhantomMode) -> PhantomMode {
    match mode {
        IrPhantomMode::Full => PhantomMode::Full,
        IrPhantomMode::Horizontal => PhantomMode::Horizontal,
        IrPhantomMode::Vertical => PhantomMode::Vertical,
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
