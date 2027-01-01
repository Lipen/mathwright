//! Breakable inline formula fragments for host-owned paragraph layout.

use std::collections::BTreeMap;

use mathwright_font::{Diagnostic, FontSet, MathFontProvider, MathwrightError};
use mathwright_ir::{MathIrDocument, NodeId, SourceSpan};
use mathwright_model::BlockId;
use mathwright_scene::{Color, PathCmd, Scene, SceneItem};
use serde::{Deserialize, Serialize};

use crate::canonical::lower_ir_to_blocked_expr;
use crate::ir::{AtomClass, Expr};
use crate::limits::Limits;

use super::{
    Box, BuildCtx, Layout, MU_EM, SPACE_CLASS, SPACING_TABLE, class_index, layout_scene, model,
};

/// Schema identifier for the inline fragment result.
pub use mathwright_contract::INLINE_FRAGMENTS_SCHEMA_VERSION;

/// Break priority for one inter-fragment gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InlineBreakPriority {
    /// The host must not break at this gap.
    Forbidden,
    /// An ordinary discretionary break.
    Allowed,
    /// A good break, below relations.
    Good,
    /// The highest-priority break, before a top-level relation.
    Priority,
}

/// One self-contained rendered fragment of an inline formula.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineFragment {
    /// Zero-based fragment index in the returned sequence.
    pub index: u32,
    /// Source span for the fragment, when the frontend provided one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span: Option<SourceSpan>,
    /// Fragment advance width in root `em`.
    ///
    /// Usually non-negative, but explicit negative spacing such as `\!` produces a signed width.
    pub width: f64,
    /// Fragment ascent above the shared baseline in root `em`.
    pub ascent: f64,
    /// Fragment descent below the shared baseline in root `em`.
    pub descent: f64,
    /// Baseline position in the fragment's local top-down canvas, equal to `ascent`.
    pub baseline: f64,
    /// Self-contained path commands in root `em` with y pointing down from the fragment top.
    pub paths: Vec<InlineFragmentPath>,
}

/// One path in a fragment in the same shape as `draw-commands/1` items.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineFragmentPath {
    /// SVG path data using `M`, `L`, `Q`, `C` and `Z` commands.
    pub d: String,
    /// Fill color as `#rrggbb`, `#rrggbbaa` or `currentColor`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// Stroke color as `#rrggbb`, `#rrggbbaa` or `currentColor`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<String>,
    /// Stroke width in root `em`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
}

/// Gap between two adjacent fragments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineGap {
    /// Index of the fragment before this gap.
    pub after: u32,
    /// Math spacing width in root `em` when fragments share a line.
    pub width: f64,
    /// Break permission and priority before the next fragment.
    pub break_before: InlineBreakPriority,
}

/// Ordered inline fragments and gaps for a host paragraph engine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineFragments {
    /// Stable schema identifier.
    pub schema_version: String,
    /// Coordinate unit, always `em`.
    pub units: String,
    /// Paint convention, always `theme`.
    pub paint: String,
    /// Total advance width when fragments are placed sequentially without breaks.
    ///
    /// Clamped to zero when negative spacing would make the complete formula width negative.
    pub width: f64,
    /// Maximum ascent across fragments in root `em`.
    pub ascent: f64,
    /// Maximum descent across fragments in root `em`.
    pub descent: f64,
    /// Ordered breakable fragments.
    pub fragments: Vec<InlineFragment>,
    /// Gaps between adjacent fragments.
    pub gaps: Vec<InlineGap>,
    /// Non-fatal diagnostics from parsing or layout.
    pub warnings: Vec<Diagnostic>,
}

/// Lays out an inline formula as self-contained breakable fragments.
///
/// Only the root `Row` is split into fragments. All nested constructs remain atomic.
pub fn layout_inline_fragments(
    document: &MathIrDocument,
    fonts: &FontSet,
    limits: &Limits,
    display: bool,
) -> Result<InlineFragments, MathwrightError> {
    let block_ids = model::block_ids_by_node(&document.expression);
    let expr = lower_ir_to_blocked_expr(document, limits, &block_ids)?;
    let provider = fonts
        .default_math()
        .ok_or_else(|| MathwrightError::font("no default math font registered"))?;
    let math_font = fonts
        .default_math_id()
        .ok_or_else(|| MathwrightError::font("no default math font registered"))?;
    let mut layout = Layout {
        fonts,
        provider,
        limits,
        math_font,
        warnings: Vec::new(),
        has_lap: false,
    };
    let mut ctx = layout.root_ctx(display);
    let (root_block_id, atoms) = root_row(&expr, layout.provider, &mut ctx);
    if let Some(atoms) = atoms
        && !atoms.is_empty()
        && !atoms
            .iter()
            .any(|atom| matches!(atom.untag(), Expr::Middle { .. }))
    {
        let mut built: Vec<(Box, usize)> = Vec::with_capacity(atoms.len());
        let mut classes = Vec::with_capacity(atoms.len());
        for atom in atoms {
            let class = if atom.is_space() {
                SPACE_CLASS
            } else {
                class_index(atom.class())
            };
            classes.push(class);
            let boxed = layout.build(atom, &ctx)?;
            built.push((boxed, class));
        }
        if !layout.has_lap {
            let reverse_blocks: BTreeMap<BlockId, NodeId> = block_ids
                .iter()
                .map(|(node, block)| (*block, *node))
                .collect();
            return build_fragments(
                document,
                fonts,
                limits,
                atoms,
                &built,
                &classes,
                &reverse_blocks,
                layout.warnings,
                ctx.scale,
            );
        }
    }
    let raw = layout_scene(&expr, fonts, limits, display, None)?;
    let source_span = root_source_span(root_block_id, document, &block_ids);
    single_fragment(&raw.scene, raw.warnings, fonts, limits, source_span)
}

fn root_row<'a>(
    expr: &'a Expr,
    provider: &mathwright_font::MathFont,
    ctx: &mut BuildCtx,
) -> (Option<BlockId>, Option<&'a [Expr]>) {
    let mut root_block_id = None;
    let mut current = expr;
    loop {
        match current {
            Expr::BlockTag { block_id, body } => {
                root_block_id.get_or_insert(*block_id);
                ctx.block_id = Some(*block_id);
                current = body;
            }
            Expr::FontStyle { body, style } => {
                ctx.style = Some(*style);
                current = body;
            }
            Expr::Color { color, body } => {
                ctx.color = Some(*color);
                current = body;
            }
            Expr::SizeMode {
                body,
                display,
                script_level,
                cramped,
            } => {
                ctx.display = *display;
                ctx.script_level = *script_level;
                ctx.scale = provider.script_scale(*script_level);
                ctx.cramped = *cramped;
                current = body;
            }
            Expr::Cramped { body } => {
                ctx.cramped = true;
                current = body;
            }
            Expr::Scale { body, factor } => {
                ctx.scale *= *factor;
                current = body;
            }
            Expr::Class { body, .. } => {
                current = body;
            }
            Expr::Row { atoms } => {
                if atoms.len() == 1 && is_transparent_root_wrapper(&atoms[0]) {
                    current = &atoms[0];
                    continue;
                }
                return (root_block_id, Some(atoms.as_slice()));
            }
            _ => return (root_block_id, None),
        }
    }
}

fn is_transparent_root_wrapper(expr: &Expr) -> bool {
    matches!(
        expr.untag(),
        Expr::BlockTag { .. }
            | Expr::Row { .. }
            | Expr::FontStyle { .. }
            | Expr::Color { .. }
            | Expr::SizeMode { .. }
            | Expr::Cramped { .. }
            | Expr::Scale { .. }
            | Expr::Class { .. }
    )
}

fn root_source_span(
    root_block_id: Option<BlockId>,
    document: &MathIrDocument,
    block_ids: &BTreeMap<NodeId, BlockId>,
) -> Option<SourceSpan> {
    let block_id = root_block_id?;
    let node_id = block_ids
        .iter()
        .find_map(|(node, block)| (*block == block_id).then_some(*node))?;
    document
        .source_map
        .iter()
        .find(|entry| entry.node_id == node_id)
        .map(|entry| entry.span)
}

fn atom_source_span(
    atom: &Expr,
    document: &MathIrDocument,
    reverse_blocks: &BTreeMap<BlockId, NodeId>,
) -> Option<SourceSpan> {
    let mut current = atom;
    while let Expr::BlockTag { block_id, body } = current {
        if let Some(node_id) = reverse_blocks.get(block_id)
            && let Some(entry) = document
                .source_map
                .iter()
                .find(|entry| entry.node_id == *node_id)
        {
            return Some(entry.span);
        }
        current = body;
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn build_fragments(
    document: &MathIrDocument,
    fonts: &FontSet,
    limits: &Limits,
    atoms: &[Expr],
    built: &[(Box, usize)],
    classes: &[usize],
    reverse_blocks: &BTreeMap<BlockId, NodeId>,
    warnings: Vec<Diagnostic>,
    size: f64,
) -> Result<InlineFragments, MathwrightError> {
    let mut fragments = Vec::with_capacity(built.len());
    let mut total_width = 0.0_f64;
    let mut ascent = 0.0_f64;
    let mut descent = 0.0_f64;
    let mut path_count = 0usize;
    for (index, ((boxed, _), atom)) in built.iter().zip(atoms).enumerate() {
        let fragment_ascent = boxed.ascent.max(0.0);
        let fragment_descent = boxed.descent.max(0.0);
        let paths = fragment_paths(&boxed.items, fragment_ascent, fonts);
        path_count += paths.len();
        if path_count as u64 > limits.max_scene_items {
            return Err(MathwrightError::ResourceLimit {
                kind: mathwright_font::LimitKind::SceneItems,
                limit: limits.max_scene_items,
                actual: path_count as u64,
            });
        }
        total_width += boxed.width;
        ascent = ascent.max(fragment_ascent);
        descent = descent.max(fragment_descent);
        fragments.push(InlineFragment {
            index: u32::try_from(index).unwrap_or(u32::MAX),
            span: atom_source_span(atom, document, reverse_blocks),
            width: boxed.width,
            ascent: fragment_ascent,
            descent: fragment_descent,
            baseline: fragment_ascent,
            paths,
        });
    }
    let mut gaps = Vec::new();
    for index in 0..classes.len().saturating_sub(1) {
        let gap = spacing(classes[index], classes[index + 1], size);
        total_width += gap;
        let right_class = classes[index + 1];
        let priority = if right_class == class_index(AtomClass::Rel) {
            InlineBreakPriority::Priority
        } else if right_class == class_index(AtomClass::Bin) {
            InlineBreakPriority::Good
        } else if atoms[index].is_space() {
            InlineBreakPriority::Allowed
        } else {
            InlineBreakPriority::Forbidden
        };
        gaps.push(InlineGap {
            after: u32::try_from(index).unwrap_or(u32::MAX),
            width: gap,
            break_before: priority,
        });
    }
    Ok(InlineFragments {
        schema_version: INLINE_FRAGMENTS_SCHEMA_VERSION.to_string(),
        units: "em".to_string(),
        paint: "theme".to_string(),
        width: total_width.max(0.0),
        ascent,
        descent,
        fragments,
        gaps,
        warnings,
    })
}

fn spacing(left: usize, right: usize, size: f64) -> f64 {
    let level = SPACING_TABLE[left][right] as usize;
    MU_EM.get(level).copied().unwrap_or(0.0) * size
}

fn single_fragment(
    scene: &Scene,
    warnings: Vec<Diagnostic>,
    fonts: &FontSet,
    limits: &Limits,
    span: Option<SourceSpan>,
) -> Result<InlineFragments, MathwrightError> {
    let paths = fragment_paths(&scene.items, scene.ascent, fonts);
    if paths.len() as u64 > limits.max_scene_items {
        return Err(MathwrightError::ResourceLimit {
            kind: mathwright_font::LimitKind::SceneItems,
            limit: limits.max_scene_items,
            actual: paths.len() as u64,
        });
    }
    let fragment = InlineFragment {
        index: 0,
        span,
        width: scene.width,
        ascent: scene.ascent,
        descent: scene.descent,
        baseline: scene.ascent,
        paths,
    };
    Ok(InlineFragments {
        schema_version: INLINE_FRAGMENTS_SCHEMA_VERSION.to_string(),
        units: "em".to_string(),
        paint: "theme".to_string(),
        width: scene.width,
        ascent: scene.ascent,
        descent: scene.descent,
        fragments: vec![fragment],
        gaps: Vec::new(),
        warnings,
    })
}

fn fragment_paths(items: &[SceneItem], ascent: f64, fonts: &FontSet) -> Vec<InlineFragmentPath> {
    let mut paths = Vec::new();
    for item in items {
        match item {
            SceneItem::Glyph(glyph) => {
                let Some(outline) = fonts.outline(glyph.font, glyph.glyph) else {
                    continue;
                };
                let cmds: Vec<PathCmd> = outline
                    .iter()
                    .map(|cmd| {
                        map_path_cmd(cmd, |x, y| {
                            (
                                glyph.x + x * glyph.size,
                                ascent - (glyph.y + y * glyph.size),
                            )
                        })
                    })
                    .collect();
                let d = path_string(&cmds);
                if d.is_empty() {
                    continue;
                }
                paths.push(InlineFragmentPath {
                    d,
                    fill: Some(color_or_theme(glyph.color)),
                    stroke: None,
                    stroke_width: None,
                });
            }
            SceneItem::Rule(rule) => {
                let x0 = rule.x;
                let x1 = rule.x + rule.width;
                let y0 = ascent - rule.y_top;
                let y1 = ascent - (rule.y_top - rule.thickness);
                let cmds = vec![
                    PathCmd::M(x0, y0),
                    PathCmd::L(x1, y0),
                    PathCmd::L(x1, y1),
                    PathCmd::L(x0, y1),
                    PathCmd::Z,
                ];
                paths.push(InlineFragmentPath {
                    d: path_string(&cmds),
                    fill: Some(color_or_theme(rule.color)),
                    stroke: None,
                    stroke_width: None,
                });
            }
            SceneItem::Path(path) => {
                if path.fill.is_none() && path.stroke.is_none() {
                    continue;
                }
                let cmds: Vec<PathCmd> = path
                    .cmds
                    .iter()
                    .map(|cmd| map_path_cmd(cmd, |x, y| (x, ascent - y)))
                    .collect();
                let d = path_string(&cmds);
                if d.is_empty() {
                    continue;
                }
                let (stroke, stroke_width) = match path.stroke {
                    Some(style) => (Some(color_or_theme(style.color)), Some(style.width)),
                    None => (None, None),
                };
                paths.push(InlineFragmentPath {
                    d,
                    fill: path.fill.map(color_css),
                    stroke,
                    stroke_width,
                });
            }
        }
    }
    paths
}

fn color_css(color: Color) -> String {
    color.to_css_hex()
}

fn color_or_theme(color: Option<Color>) -> String {
    color
        .map(color_css)
        .unwrap_or_else(|| "currentColor".to_string())
}

fn map_path_cmd(cmd: &PathCmd, map: impl Fn(f64, f64) -> (f64, f64)) -> PathCmd {
    match *cmd {
        PathCmd::M(x, y) => {
            let (x, y) = map(x, y);
            PathCmd::M(x, y)
        }
        PathCmd::L(x, y) => {
            let (x, y) = map(x, y);
            PathCmd::L(x, y)
        }
        PathCmd::Q(v) => {
            let (c0, c1) = map(v[0], v[1]);
            let (x, y) = map(v[2], v[3]);
            PathCmd::Q([c0, c1, x, y])
        }
        PathCmd::C(v) => {
            let (c0, c1) = map(v[0], v[1]);
            let (c2, c3) = map(v[2], v[3]);
            let (x, y) = map(v[4], v[5]);
            PathCmd::C([c0, c1, c2, c3, x, y])
        }
        PathCmd::Z => PathCmd::Z,
    }
}

fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let mut text = format!("{value:.6}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text == "-0" || text.is_empty() {
        "0".to_string()
    } else {
        text
    }
}

fn path_string(cmds: &[PathCmd]) -> String {
    let mut out = String::new();
    for cmd in cmds {
        if !out.is_empty() {
            out.push(' ');
        }
        match *cmd {
            PathCmd::M(x, y) => {
                out.push_str(&format!("M{} {}", format_number(x), format_number(y)));
            }
            PathCmd::L(x, y) => {
                out.push_str(&format!("L{} {}", format_number(x), format_number(y)));
            }
            PathCmd::Q(v) => {
                out.push_str(&format!(
                    "Q{} {} {} {}",
                    format_number(v[0]),
                    format_number(v[1]),
                    format_number(v[2]),
                    format_number(v[3])
                ));
            }
            PathCmd::C(v) => {
                out.push_str(&format!(
                    "C{} {} {} {} {} {}",
                    format_number(v[0]),
                    format_number(v[1]),
                    format_number(v[2]),
                    format_number(v[3]),
                    format_number(v[4]),
                    format_number(v[5])
                ));
            }
            PathCmd::Z => out.push('Z'),
        }
    }
    out
}
