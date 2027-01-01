//! Layout engine: turns the [`Expr`] IR into an internal Scene v1 display list in `em`.
//!
//! Metrics come from the runtime [`MathFontProvider`] and all coordinates are in `em` with the y axis pointing up.
//! Boxes keep explicit ink bounds, script reach and italic correction metadata.

mod accent;
mod delim;
mod environment;
mod extension;
mod fraction;
mod fragments;
mod misc;
pub(crate) mod model;
mod radical;

use mathwright_font::{
    Diagnostic, FontSet, GlyphChoice, GlyphRef, MathConstant, MathFont, MathFontProvider,
    MathStyle, MathwrightError, ResolvedGlyph, ShapedGlyph, TextStyle,
};
use mathwright_ir::{MathIrDocument, NodeId, SourceSpan};
use mathwright_model::{
    BindingOrigin, BlockId, BlockRole, InkBounds, ModelSceneBinding, ModelSceneGroupBinding,
    VirtualModel,
};
use mathwright_scene::{
    Color, FontId, GlyphItem, PathCmd, PathItem, RuleItem, SCENE_FORMAT_VERSION, Scene, SceneGroup,
    SceneItem, Stroke, TextRun,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::ir::{AtomClass, Expr};
use crate::limits::Limits;
use crate::request::{WrapAlign, WrapOptions};

pub use fragments::{
    InlineBreakPriority, InlineFragment, InlineFragmentPath, InlineFragments, InlineGap,
    layout_inline_fragments,
};
/// Version of the visual layout rules, bumped on any layout output change.
pub use mathwright_contract::LAYOUT_VERSION;

/// Absolute source region for one span-bearing layout block.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SourceRegion {
    /// Owning virtual-model block identifier.
    pub block_id: BlockId,
    /// Corresponding Math IR node when known.
    pub ir_node: Option<NodeId>,
    /// Semantic role of the block.
    pub role: BlockRole,
    /// Nesting depth in the virtual-model tree.
    pub depth: u32,
    /// Source span in input bytes.
    pub span: SourceSpan,
    /// Absolute ink bounds in scene `em` with y pointing up.
    pub bounds: InkBounds,
}

/// Absolute source regions together with scene metrics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SourceRegions {
    /// Scene advance width in `em`.
    pub width: f64,
    /// Scene ascent above the baseline in `em`.
    pub ascent: f64,
    /// Scene descent below the baseline in `em`.
    pub descent: f64,
    /// Deterministic source regions in scene `em`.
    pub regions: Vec<SourceRegion>,
}

/// Computes absolute source regions from one layout output.
///
/// Region bounds are absolute scene coordinates in `em` with y pointing up.
/// Every span-bearing block with visible ink produces one region; wrapping rows and nested atoms are not merged.
pub fn source_regions(
    output: &LayoutOutput,
    fonts: &FontSet,
) -> Result<SourceRegions, MathwrightError> {
    let scene = &output.scene;
    let model = &output.model;
    scene
        .validate()
        .map_err(|error| MathwrightError::scene(error.to_string()))?;
    model
        .validate()
        .map_err(|error| MathwrightError::scene(error.to_string()))?;
    let mut index_by_id = BTreeMap::new();
    let mut parent = BTreeMap::new();
    for (index, block) in model.blocks.iter().enumerate() {
        index_by_id.insert(block.id, index);
        for child in &block.children {
            parent.insert(*child, block.id);
        }
    }
    let mut owners = vec![model.root; scene.items.len()];
    for binding in &model.scene_bindings {
        if binding.item_range.end > scene.items.len() {
            return Err(MathwrightError::scene(
                "scene binding range is out of bounds",
            ));
        }
        for slot in &mut owners[binding.item_range.clone()] {
            *slot = binding.block_id;
        }
    }
    let mut inks: Vec<Option<InkBounds>> = vec![None; model.blocks.len()];
    for (item, owner) in scene.items.iter().zip(&owners) {
        let Some(ink) = model::scene_item_ink_bounds(item, fonts) else {
            continue;
        };
        let mut current = Some(*owner);
        while let Some(block_id) = current {
            if let Some(&index) = index_by_id.get(&block_id) {
                inks[index] = Some(model::union_ink(inks[index], ink));
            }
            current = parent.get(&block_id).copied();
        }
    }
    let depths: Vec<u32> = model
        .blocks
        .iter()
        .map(|block| {
            let mut depth = 0u32;
            let mut current = block.id;
            while let Some(parent_id) = parent.get(&current) {
                depth = depth.saturating_add(1);
                current = *parent_id;
                if depth as usize > model.blocks.len() {
                    break;
                }
            }
            depth
        })
        .collect();
    let mut regions: Vec<SourceRegion> = model
        .blocks
        .iter()
        .enumerate()
        .filter_map(|(index, block)| {
            let span = block.source_span?;
            let bounds = inks[index]?;
            Some(SourceRegion {
                block_id: block.id,
                ir_node: block.ir_node,
                role: block.role,
                depth: depths[index],
                span,
                bounds,
            })
        })
        .collect();
    regions.sort_by(|left, right| {
        left.span
            .start
            .cmp(&right.span.start)
            .then_with(|| left.span.end.cmp(&right.span.end))
            .then_with(|| left.bounds.left.total_cmp(&right.bounds.left))
            .then_with(|| left.bounds.right.total_cmp(&right.bounds.right))
            .then_with(|| left.bounds.top.total_cmp(&right.bounds.top))
            .then_with(|| left.bounds.bottom.total_cmp(&right.bounds.bottom))
            .then_with(|| left.depth.cmp(&right.depth))
            .then_with(|| left.block_id.cmp(&right.block_id))
    });
    Ok(SourceRegions {
        width: scene.width,
        ascent: scene.ascent,
        descent: scene.descent,
        regions,
    })
}

/// Output of a layout pass.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutOutput {
    /// Device-independent display list, kept internal to the engine and backends.
    pub scene: Scene,
    /// Public virtual model and metrics.
    pub model: VirtualModel,
    /// Non-fatal warnings collected during layout.
    pub warnings: Vec<Diagnostic>,
    /// Structured diagnostics collected during layout.
    pub diagnostics: Vec<Diagnostic>,
}

/// Raw scene output used before the virtual model is assembled.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RawLayoutOutput {
    pub scene: Scene,
    pub warnings: Vec<Diagnostic>,
    pub scene_bindings: Vec<ModelSceneBinding>,
    pub scene_group_bindings: Vec<ModelSceneGroupBinding>,
    pub placements: Vec<BlockPlacement>,
}

/// Scene-space placement of one model block relative to the layout root.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BlockPlacement {
    /// Owning model block identifier.
    pub block_id: BlockId,
    /// Left edge in scene `em` from the root left edge.
    pub x: f64,
    /// Block baseline in scene `em` with the root baseline at `y = 0`.
    pub baseline: f64,
    /// Box advance width in `em`.
    pub width: f64,
    /// Box ascent above the block baseline in `em`.
    pub ascent: f64,
    /// Box descent below the block baseline in `em`.
    pub descent: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ItemBinding {
    pub block_id: BlockId,
    pub origin: BindingOrigin,
}

/// Box in `em` relative to its own baseline origin with y pointing up.
#[derive(Clone, Debug)]
pub(crate) struct Box {
    pub width: f64,
    pub advance: Option<f64>,
    pub ascent: f64,
    pub descent: f64,
    pub ink_top: Option<f64>,
    pub ink_bottom: Option<f64>,
    pub ink_left: Option<f64>,
    pub ink_right: Option<f64>,
    pub script_reach: Option<f64>,
    pub italic_correction: Option<f64>,
    pub items: Vec<SceneItem>,
    pub text_runs: Vec<TextRun>,
    pub item_bindings: Vec<Option<ItemBinding>>,
    pub placements: Vec<BlockPlacement>,
}

impl Box {
    pub fn empty() -> Self {
        Self {
            width: 0.0,
            advance: None,
            ascent: 0.0,
            descent: 0.0,
            ink_top: None,
            ink_bottom: None,
            ink_left: None,
            ink_right: None,
            script_reach: None,
            italic_correction: None,
            items: Vec::new(),
            text_runs: Vec::new(),
            item_bindings: Vec::new(),
            placements: Vec::new(),
        }
    }

    pub fn plain(width: f64, ascent: f64, descent: f64, items: Vec<SceneItem>) -> Self {
        Self {
            width,
            advance: None,
            ascent,
            descent,
            ink_top: None,
            ink_bottom: None,
            ink_left: None,
            ink_right: None,
            script_reach: None,
            italic_correction: None,
            items,
            text_runs: Vec::new(),
            item_bindings: Vec::new(),
            placements: Vec::new(),
        }
    }
}

pub(crate) fn set_box_text(boxed: &mut Box, text: &str) {
    if boxed.items.is_empty()
        || !boxed
            .items
            .iter()
            .all(|item| matches!(item, SceneItem::Glyph(_)))
    {
        return;
    }
    boxed.text_runs = vec![TextRun {
        range: 0..boxed.items.len(),
        text: Arc::from(text),
    }];
}

pub(crate) fn append_box(
    items: &mut Vec<SceneItem>,
    text_runs: &mut Vec<TextRun>,
    item_bindings: &mut Vec<Option<ItemBinding>>,
    placements: &mut Vec<BlockPlacement>,
    boxed: &Box,
    dx: f64,
    dy: f64,
) {
    let offset = items.len();
    items.extend(shifted(boxed, dx, dy));
    text_runs.extend(boxed.text_runs.iter().map(|run| TextRun {
        range: offset + run.range.start..offset + run.range.end,
        text: run.text.clone(),
    }));
    item_bindings.extend(boxed.item_bindings.iter().copied());
    placements.extend(boxed.placements.iter().map(|placement| BlockPlacement {
        x: placement.x + dx,
        baseline: placement.baseline + dy,
        ..*placement
    }));
}

pub(crate) fn push_owned_item(
    items: &mut Vec<SceneItem>,
    item_bindings: &mut Vec<Option<ItemBinding>>,
    item: SceneItem,
    ctx: &BuildCtx,
    origin: BindingOrigin,
) {
    items.push(item);
    item_bindings.push(
        ctx.block_id
            .map(|block_id| ItemBinding { block_id, origin }),
    );
}

pub(crate) fn shift_box(boxed: &Box, dx: f64, dy: f64) -> Box {
    let mut copy = boxed.clone();
    copy.items = shifted(boxed, dx, dy);
    copy.placements = boxed
        .placements
        .iter()
        .map(|placement| BlockPlacement {
            x: placement.x + dx,
            baseline: placement.baseline + dy,
            ..*placement
        })
        .collect();
    copy
}

/// Layout context for one subtree.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BuildCtx {
    pub display: bool,
    pub script_level: u8,
    pub scale: f64,
    pub color: Option<Color>,
    pub style: Option<MathStyle>,
    pub cramped: bool,
    pub block_id: Option<BlockId>,
}

impl BuildCtx {
    pub fn script(&self, level: u8, scale: f64) -> BuildCtx {
        BuildCtx {
            display: false,
            script_level: level,
            scale,
            color: self.color,
            style: self.style,
            cramped: self.cramped,
            block_id: self.block_id,
        }
    }
}

/// TeX inter-atom spacing table (matches KaTeX `spacingData`).
/// Row and column indices follow [`AtomClass`] order with index 8 for explicit spaces.
pub(crate) const SPACING_TABLE: [[u8; 9]; 9] = [
    [0, 1, 2, 3, 0, 0, 0, 1, 0],
    [1, 1, 0, 3, 0, 0, 0, 1, 0],
    [2, 2, 0, 0, 2, 0, 0, 2, 0],
    [3, 3, 0, 0, 3, 0, 0, 3, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 2, 3, 0, 0, 0, 1, 0],
    [1, 1, 0, 1, 1, 1, 1, 1, 0],
    [1, 1, 2, 3, 1, 0, 1, 1, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0],
];

/// `em` values for the three spacing levels: none, thin, medium, thick.
pub(crate) const MU_EM: [f64; 4] = [0.0, 3.0 / 18.0, 4.0 / 18.0, 5.0 / 18.0];

pub(crate) fn class_index(class: AtomClass) -> usize {
    match class {
        AtomClass::Ord => 0,
        AtomClass::Op => 1,
        AtomClass::Bin => 2,
        AtomClass::Rel => 3,
        AtomClass::Open => 4,
        AtomClass::Close => 5,
        AtomClass::Punct => 6,
        AtomClass::Inner => 7,
    }
}

pub(crate) const SPACE_CLASS: usize = 8;

/// Applies one transparent formatting wrapper to the build context.
///
/// Returns the wrapped body when `expr` is a wrapper that only changes context.
pub(crate) fn apply_transparent_wrapper<'a>(
    expr: &'a Expr,
    ctx: &mut BuildCtx,
    provider: &MathFont,
) -> Option<&'a Expr> {
    match expr {
        Expr::FontStyle { body, style } => {
            ctx.style = Some(*style);
            Some(body)
        }
        Expr::Color { color, body } => {
            ctx.color = Some(*color);
            Some(body)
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
            Some(body)
        }
        Expr::Cramped { body } => {
            ctx.cramped = true;
            Some(body)
        }
        Expr::Scale { body, factor } => {
            ctx.scale *= *factor;
            Some(body)
        }
        Expr::Class { body, .. } => Some(body),
        Expr::BreakBefore { body, .. } => Some(body),
        _ => None,
    }
}

/// Returns an explicit break hint attached to an atom, if any.
pub(crate) fn break_hint(expr: &Expr) -> Option<mathwright_ir::BreakHint> {
    match expr {
        Expr::BreakBefore { hint, .. } => Some(*hint),
        Expr::BlockTag { body, .. }
        | Expr::Class { body, .. }
        | Expr::FontStyle { body, .. }
        | Expr::Color { body, .. }
        | Expr::SizeMode { body, .. }
        | Expr::Cramped { body }
        | Expr::Scale { body, .. } => break_hint(body),
        _ => None,
    }
}

/// Shared layout state.
pub(crate) struct Layout<'a> {
    pub fonts: &'a FontSet,
    pub provider: &'a MathFont,
    pub limits: &'a Limits,
    pub math_font: FontId,
    pub warnings: Vec<Diagnostic>,
    pub has_lap: bool,
}

impl<'a> Layout<'a> {
    pub(crate) fn warn(&mut self, message: impl Into<String>) {
        self.warnings.push(Diagnostic::warning(
            "layout_warning",
            mathwright_ir::DiagnosticStage::Layout,
            message,
        ));
    }

    pub(crate) fn constant(&self, constant: MathConstant, size: f64, fallback_em: f64) -> f64 {
        let value = self.provider.constant(constant);
        if value > 0.0 {
            value * size
        } else {
            fallback_em * size
        }
    }

    pub(crate) fn root_ctx(&self, display: bool) -> BuildCtx {
        BuildCtx {
            display,
            script_level: 0,
            scale: 1.0,
            color: None,
            style: None,
            cramped: false,
            block_id: None,
        }
    }

    pub(crate) fn script_ctx(&self, ctx: &BuildCtx) -> BuildCtx {
        let level = (ctx.script_level + 1).min(2);
        let scale = self.provider.script_scale(level);
        ctx.script(level, scale)
    }

    pub(crate) fn build(&mut self, expr: &Expr, ctx: &BuildCtx) -> Result<Box, MathwrightError> {
        let mut next = *ctx;
        if let Some(body) = apply_transparent_wrapper(expr, &mut next, self.provider) {
            return self.build(body, &next);
        }
        match expr {
            Expr::BlockTag { block_id, body } => {
                let mut next = *ctx;
                next.block_id = Some(*block_id);
                let mut boxed = self.build(body, &next)?;
                boxed.placements.push(BlockPlacement {
                    block_id: *block_id,
                    x: 0.0,
                    baseline: 0.0,
                    width: boxed.width,
                    ascent: boxed.ascent,
                    descent: boxed.descent,
                });
                Ok(boxed)
            }
            Expr::Symbol { ch, style, .. } => self.build_symbol(*ch, *style, ctx),
            Expr::Row { atoms } => self.build_row(atoms, ctx),
            Expr::Frac {
                num,
                den,
                kind,
                align,
            } => self.build_fraction(num, den, kind, *align, ctx),
            Expr::Radical { degree, body } => self.build_radical(degree.as_deref(), body, ctx),
            Expr::Scripts {
                base,
                sup,
                sub,
                limits,
            } => self.build_scripts(base, sup.as_deref(), sub.as_deref(), *limits, ctx),
            Expr::BigOp {
                op,
                default_limits: _,
            } => self.build_big_op(*op, ctx),
            Expr::OpName { name, .. } => self.build_op_name(name, ctx),
            Expr::Delim {
                left,
                body,
                right,
                middle,
            } => self.build_delimited(left, body, right, middle, ctx),
            Expr::FixedDelim {
                glyph,
                scale,
                class: _,
                horizontal,
            } => self.build_fixed_delim(*glyph, *scale, *horizontal, ctx),
            Expr::Middle { glyph, .. } => {
                let boxed = self.build_middle(*glyph, 1.08 * ctx.scale, 0.0, ctx)?;
                Ok(boxed)
            }
            Expr::Accent { base, kind, scale } => self.build_accent(base, kind, *scale, ctx),
            Expr::Brace {
                body,
                annotation,
                over,
            } => self.build_brace(body, annotation.as_deref(), *over, ctx),
            Expr::Text { value, style } => Ok(self.build_text(value, style, ctx)),
            Expr::Space { em } => Ok(Box::plain(em * ctx.scale, 0.0, 0.0, Vec::new())),
            Expr::Environment {
                kind,
                cols,
                rows,
                augment,
                row_gap,
                column_gap,
            } => self.build_environment(kind, cols, rows, *augment, *row_gap, *column_gap, ctx),
            Expr::Overset { over, body, .. } => self.build_overset(over, body, true, ctx),
            Expr::Underset { under, body, .. } => self.build_overset(under, body, false, ctx),
            Expr::Boxed {
                body,
                background,
                padding,
                border,
            } => self.build_boxed(body, *background, *padding, *border, ctx),
            Expr::Cancel {
                body,
                kind,
                length_percent,
                length_em,
                inverted,
                cross,
                angle,
                stroke_width,
                stroke_color,
            } => self.build_cancel(
                body,
                *kind,
                *length_percent,
                *length_em,
                *inverted,
                *cross,
                *angle,
                *stroke_width,
                *stroke_color,
                ctx,
            ),
            Expr::Attach {
                base,
                top,
                bottom,
                top_left,
                bottom_left,
                top_right,
                bottom_right,
            } => self.build_attach(
                base,
                top.as_deref(),
                bottom.as_deref(),
                top_left.as_deref(),
                bottom_left.as_deref(),
                top_right.as_deref(),
                bottom_right.as_deref(),
                ctx,
            ),
            Expr::Phantom { body, mode } => self.build_phantom(body, *mode, ctx),
            Expr::Smash { body, mode } => self.build_smash(body, *mode, ctx),
            Expr::Lap { body, align } => self.build_lap(body, *align, ctx),
            Expr::StretchyArrow {
                symbol,
                above,
                below,
            } => self.build_stretchy_arrow(*symbol, above, below.as_deref(), ctx),
            Expr::FontStyle { .. }
            | Expr::SizeMode { .. }
            | Expr::Cramped { .. }
            | Expr::Scale { .. }
            | Expr::Color { .. }
            | Expr::Class { .. }
            | Expr::BreakBefore { .. } => {
                unreachable!("transparent wrappers are handled above")
            }
        }
    }

    fn build_symbol(
        &mut self,
        ch: char,
        style: MathStyle,
        ctx: &BuildCtx,
    ) -> Result<Box, MathwrightError> {
        let requested = ctx.style.unwrap_or(style);
        let resolved = if let Some(resolved) = self.provider.glyph(ch, requested) {
            resolved
        } else if let Some(base) = self.provider.glyph(ch, MathStyle::Roman) {
            if requested != MathStyle::Roman && requested != MathStyle::Base && ch.is_alphanumeric()
            {
                self.warn(format!(
                    "style {requested:?} unavailable for '{ch}', using base style"
                ));
            }
            base
        } else {
            return Err(MathwrightError::MissingGlyph {
                font: self.math_font,
                what: GlyphRef::Char(ch),
                context: "math symbol".to_string(),
            });
        };
        let mut buf = [0u8; 4];
        let text = ch.encode_utf8(&mut buf);
        Ok(self.glyph_box(&resolved, self.math_font, ctx, Some(text)))
    }

    pub(crate) fn glyph_box(
        &self,
        glyph: &ResolvedGlyph,
        font: FontId,
        ctx: &BuildCtx,
        text: Option<&str>,
    ) -> Box {
        let scale = ctx.scale;
        let ink = glyph.ink;
        let left_shift = ink.map(|value| (-value.left).max(0.0)).unwrap_or(0.0);
        let mut width = (glyph.advance + left_shift) * scale;
        if let Some(ink) = ink {
            width = width.max((ink.right + left_shift) * scale);
        }
        let ascent = ink.map(|value| value.top * scale).unwrap_or(0.0).max(0.0);
        let descent = ink
            .map(|value| (-value.bottom) * scale)
            .unwrap_or(0.0)
            .max(0.0);
        let ink_left = Some(
            ink.map(|value| (value.left + left_shift) * scale)
                .unwrap_or(left_shift * scale),
        );
        let ink_right = ink.map(|value| (value.right + left_shift) * scale);
        let ink_top = ink.map(|value| value.top * scale);
        let ink_bottom = ink.map(|value| value.bottom * scale);
        let item = SceneItem::Glyph(GlyphItem {
            font,
            glyph: glyph.glyph,
            x: left_shift * scale,
            y: 0.0,
            size: scale,
            color: ctx.color,
        });
        let text_runs = text
            .map(|value| {
                vec![TextRun {
                    range: 0..1,
                    text: Arc::from(value),
                }]
            })
            .unwrap_or_default();
        Box {
            width,
            advance: Some(glyph.advance * scale),
            ascent,
            descent,
            ink_top,
            ink_bottom,
            ink_left,
            ink_right,
            script_reach: None,
            italic_correction: Some(glyph.italic * scale),
            items: vec![item],
            text_runs,
            item_bindings: vec![ctx.block_id.map(|block_id| ItemBinding {
                block_id,
                origin: BindingOrigin::Direct,
            })],
            placements: Vec::new(),
        }
    }

    fn build_row(&mut self, atoms: &[Expr], ctx: &BuildCtx) -> Result<Box, MathwrightError> {
        if atoms.is_empty() {
            return Ok(Box::empty());
        }
        let mut built: Vec<(Box, usize)> = Vec::with_capacity(atoms.len());
        let mut middle_indices: Vec<(usize, char, BuildCtx, Vec<BlockId>)> = Vec::new();
        for atom in atoms {
            let class = if atom.is_space() {
                SPACE_CLASS
            } else {
                class_index(atom.class())
            };
            if let Expr::Middle { glyph, .. } = atom.untag() {
                let mut block_ids = Vec::new();
                let mut inner = atom;
                while let Expr::BlockTag { block_id, body } = inner {
                    block_ids.push(*block_id);
                    inner = body;
                }
                let mut middle_ctx = *ctx;
                if let Some(block_id) = block_ids.last() {
                    middle_ctx.block_id = Some(*block_id);
                }
                built.push((Box::empty(), class));
                middle_indices.push((built.len() - 1, *glyph, middle_ctx, block_ids));
                continue;
            }
            let boxed = self.build(atom, ctx)?;
            built.push((boxed, class));
        }
        if !middle_indices.is_empty() {
            let mut ascent = 0.0_f64;
            let mut descent = 0.0_f64;
            for (index, (boxed, _)) in built.iter().enumerate() {
                if middle_indices.iter().any(|(middle, ..)| *middle == index) {
                    continue;
                }
                ascent = ascent.max(boxed.ascent);
                descent = descent.max(boxed.descent);
            }
            let pad = 0.08 * ctx.scale;
            let height = (ascent + descent + 2.0 * pad).max(ctx.scale * 1.08);
            let center = (ascent - descent) / 2.0;
            for (index, glyph, middle_ctx, block_ids) in &middle_indices {
                let mut middle = self.build_middle(*glyph, height, center, middle_ctx)?;
                for block_id in block_ids {
                    middle.placements.push(BlockPlacement {
                        block_id: *block_id,
                        x: 0.0,
                        baseline: 0.0,
                        width: middle.width,
                        ascent: middle.ascent,
                        descent: middle.descent,
                    });
                }
                built[*index].0 = middle;
            }
        }
        Ok(math_row_box(&built, ctx.scale))
    }

    fn build_root(
        &mut self,
        expr: &Expr,
        ctx: &BuildCtx,
        wrap: WrapOptions,
    ) -> Result<(Box, Vec<std::ops::Range<usize>>), MathwrightError> {
        match expr {
            Expr::BlockTag { block_id, body } => {
                if let Expr::Row { atoms } = body.as_ref() {
                    let mut next = *ctx;
                    next.block_id = Some(*block_id);
                    let (mut boxed, ranges) = self.build_wrapped_row(atoms, &next, wrap)?;
                    boxed.placements.push(BlockPlacement {
                        block_id: *block_id,
                        x: 0.0,
                        baseline: 0.0,
                        width: boxed.width,
                        ascent: boxed.ascent,
                        descent: boxed.descent,
                    });
                    Ok((boxed, ranges))
                } else {
                    Ok((self.build(expr, ctx)?, Vec::new()))
                }
            }
            Expr::Row { atoms } => self.build_wrapped_row(atoms, ctx, wrap),
            _ => Ok((self.build(expr, ctx)?, Vec::new())),
        }
    }

    fn build_wrapped_row(
        &mut self,
        atoms: &[Expr],
        ctx: &BuildCtx,
        wrap: WrapOptions,
    ) -> Result<(Box, Vec<std::ops::Range<usize>>), MathwrightError> {
        let max_width = wrap.max_width_em();
        if atoms.is_empty()
            || atoms
                .iter()
                .any(|atom| matches!(atom.untag(), Expr::Middle { .. }))
        {
            return Ok((self.build_row(atoms, ctx)?, Vec::new()));
        }
        let size = ctx.scale;
        let mut built: Vec<(Box, usize)> = Vec::with_capacity(atoms.len());
        let mut classes = Vec::with_capacity(atoms.len());
        for atom in atoms {
            let class = if atom.is_space() {
                SPACE_CLASS
            } else {
                class_index(atom.class())
            };
            classes.push(class);
            built.push((self.build(atom, ctx)?, class));
        }
        let rel_class = class_index(AtomClass::Rel);
        let bin_class = class_index(AtomClass::Bin);
        let break_before = |index: usize| -> bool {
            if index == 0 || index >= atoms.len() {
                return false;
            }
            match break_hint(&atoms[index]) {
                Some(mathwright_ir::BreakHint::Forbidden) => return false,
                Some(mathwright_ir::BreakHint::Allowed) => return true,
                None => {}
            }
            classes[index] == rel_class
                || classes[index] == bin_class
                || atoms[index - 1].is_space()
        };
        let spacing = |left: usize, right: usize| -> f64 {
            let level = SPACING_TABLE[left][right] as usize;
            MU_EM.get(level).copied().unwrap_or(0.0) * size
        };
        let mut lines: Vec<std::ops::Range<usize>> = Vec::new();
        let mut start = 0usize;
        while start < atoms.len() {
            let mut end = start;
            let mut width = 0.0_f64;
            let mut last_break: Option<usize> = None;
            while end < atoms.len() {
                let gap = if end == start {
                    0.0
                } else {
                    spacing(classes[end - 1], classes[end])
                };
                let candidate = width + gap + built[end].0.width;
                if candidate > max_width
                    && end > start
                    && let Some(break_at) = last_break
                {
                    end = break_at;
                    break;
                }
                width = candidate;
                end += 1;
                if break_before(end) {
                    last_break = Some(end);
                }
                if width > max_width && end < atoms.len() && break_before(end) {
                    break;
                }
            }
            if end == start {
                end = start + 1;
            }
            lines.push(start..end);
            start = end;
        }
        let line_boxes: Vec<Box> = lines
            .iter()
            .map(|range| math_row_box(&built[range.clone()], size))
            .collect();
        if line_boxes.len() <= 1 {
            return Ok((
                line_boxes.into_iter().next().unwrap_or_else(Box::empty),
                Vec::new(),
            ));
        }
        let gap = 0.35 * size;
        let mut ascent = 0.0_f64;
        let mut descent = 0.0_f64;
        for line in &line_boxes {
            ascent = ascent.max(line.ascent);
            descent = descent.max(line.descent);
        }
        let step = ascent + descent + gap;
        let mut ascent_final = 0.0_f64;
        let mut descent_final = 0.0_f64;
        for (index, line) in line_boxes.iter().enumerate() {
            let offset = index as f64 * step;
            ascent_final = ascent_final.max(line.ascent - offset);
            descent_final = descent_final.max(line.descent + offset);
        }
        let mut items = Vec::new();
        let mut text_runs = Vec::new();
        let mut item_bindings = Vec::new();
        let mut placements = Vec::new();
        let mut line_item_ranges = Vec::new();
        let mut ink_left: Option<f64> = None;
        let mut ink_right: Option<f64> = None;
        let mut ink_top: Option<f64> = None;
        let mut ink_bottom: Option<f64> = None;
        let mut ink_complete = true;
        let line_area_width = line_boxes
            .iter()
            .map(|line| line.width)
            .fold(0.0_f64, f64::max);
        let mut width = 0.0_f64;
        for (index, line) in line_boxes.iter().enumerate() {
            let dy = -(index as f64 * step);
            let dx = match wrap.align {
                WrapAlign::Left => 0.0,
                WrapAlign::Center => (line_area_width - line.width).max(0.0) / 2.0,
            };
            let before = items.len();
            append_box(
                &mut items,
                &mut text_runs,
                &mut item_bindings,
                &mut placements,
                line,
                dx,
                dy,
            );
            if items.len() > before {
                line_item_ranges.push(before..items.len());
            }
            width = width.max(line.width);
            if line.ink_left.is_some() || line.ink_right.is_some() {
                let left = line.ink_left.unwrap_or(0.0) + dx;
                let right = line.ink_right.unwrap_or(line.width) + dx;
                ink_left = Some(ink_left.map_or(left, |old| old.min(left)));
                ink_right = Some(ink_right.map_or(right, |old| old.max(right)));
                if let Some(top) = line.ink_top {
                    ink_top = Some(ink_top.map_or(top + dy, |old: f64| old.max(top + dy)));
                }
                if let Some(bottom) = line.ink_bottom {
                    ink_bottom =
                        Some(ink_bottom.map_or(bottom + dy, |old: f64| old.min(bottom + dy)));
                }
            } else if !line.items.is_empty() {
                ink_complete = false;
            }
        }
        let has_ink = ink_complete && ink_left.is_some() && ink_right.is_some();
        Ok((
            Box {
                width,
                advance: None,
                ascent: ascent_final.max(0.0),
                descent: descent_final.max(0.0),
                ink_top: if has_ink { ink_top } else { None },
                ink_bottom: if has_ink { ink_bottom } else { None },
                ink_left: if has_ink { ink_left } else { None },
                ink_right: if has_ink { ink_right } else { None },
                script_reach: None,
                italic_correction: None,
                items,
                text_runs,
                item_bindings,
                placements,
            },
            line_item_ranges,
        ))
    }

    pub(crate) fn build_middle(
        &mut self,
        glyph: char,
        target_height: f64,
        center_y: f64,
        ctx: &BuildCtx,
    ) -> Result<Box, MathwrightError> {
        let content = Box::plain(0.0, 0.0, 0.0, Vec::new());
        self.delimiter_box(
            Some(glyph),
            &content,
            ctx,
            Some(target_height),
            Some(center_y),
        )
        .map(|mut boxed| {
            boxed.ascent = boxed.ascent.max(target_height / 2.0 + center_y);
            boxed.descent = boxed.descent.max(target_height / 2.0 - center_y);
            boxed
        })
    }

    fn build_op_name(&mut self, name: &str, ctx: &BuildCtx) -> Result<Box, MathwrightError> {
        if name.is_empty() {
            return Ok(Box::empty());
        }
        let mut boxes = Vec::new();
        for ch in name.chars() {
            if ch == ' ' {
                boxes.push(Box::plain(0.32 * ctx.scale, 0.0, 0.0, Vec::new()));
                continue;
            }
            let requested = ctx.style.unwrap_or(MathStyle::Roman);
            let Some(resolved) = self
                .provider
                .glyph(ch, requested)
                .or_else(|| self.provider.glyph(ch, MathStyle::Roman))
            else {
                return Err(MathwrightError::MissingGlyph {
                    font: self.math_font,
                    what: GlyphRef::Char(ch),
                    context: format!("operator name {name}"),
                });
            };
            let mut buf = [0u8; 4];
            let text = ch.encode_utf8(&mut buf);
            boxes.push(self.glyph_box(&resolved, self.math_font, ctx, Some(text)));
        }
        Ok(row_box(&boxes, 0.0))
    }

    fn build_big_op(&mut self, op: char, ctx: &BuildCtx) -> Result<Box, MathwrightError> {
        let Some(base_resolved) = self
            .provider
            .glyph(op, MathStyle::Roman)
            .or_else(|| self.provider.glyph(op, MathStyle::Italic))
        else {
            return Err(MathwrightError::MissingGlyph {
                font: self.math_font,
                what: GlyphRef::Char(op),
                context: "large operator".to_string(),
            });
        };
        let mut boxed: Option<Box> = None;
        let mut buf = [0u8; 4];
        let text = op.encode_utf8(&mut buf);
        if ctx.display {
            let min_height = self
                .provider
                .constant(MathConstant::DisplayOperatorMinHeight);
            let target = if min_height > 0.0 { min_height } else { 1.3 };
            if let GlyphChoice::Glyph(resolved) =
                self.provider.delimiter(op, target, MathStyle::Roman)
                && resolved.glyph != 0
            {
                boxed = Some(self.glyph_box(&resolved, self.math_font, ctx, Some(text)));
            }
        }
        let mut base = match boxed {
            Some(boxed) => boxed,
            None => self.glyph_box(&base_resolved, self.math_font, ctx, Some(text)),
        };
        base.script_reach = Some(base.ink_right.unwrap_or(base.width));
        Ok(base)
    }

    fn build_text(&mut self, value: &str, style: &TextStyle, ctx: &BuildCtx) -> Box {
        if value.is_empty() {
            return Box::empty();
        }
        let shaped_result = self.fonts.shape_text_with_fallback(value, style);
        for warning in &shaped_result.warnings {
            let mut diagnostic = Diagnostic::warning(
                "text_missing_glyph",
                mathwright_ir::DiagnosticStage::Layout,
                format!(
                    "missing glyph in \\text{{}}, using .notdef: {}",
                    warning.cluster
                ),
            );
            diagnostic.details = Some(serde_json::json!({
                "glyph_code_point": warning.code_point,
                "context": "\\text{}",
                "cluster": warning.cluster,
                "tried_font_ids": warning.tried_font_ids,
            }));
            self.warnings.push(diagnostic);
        }
        let shaped: Vec<ShapedGlyph> = shaped_result.glyphs;
        if shaped.is_empty() {
            return Box::empty();
        }
        let scale = ctx.scale;
        let mut items = Vec::with_capacity(shaped.len());
        let mut x_font = 0.0_f64;
        let mut ascent = 0.0_f64;
        let mut descent = 0.0_f64;
        let mut ink_top: Option<f64> = None;
        let mut ink_bottom: Option<f64> = None;
        let mut ink_left: Option<f64> = None;
        let mut ink_right: Option<f64> = None;
        let mut ink_complete = true;
        for glyph in &shaped {
            let x = (x_font + glyph.x_offset) * scale;
            let y = glyph.y_offset * scale;
            let metrics = self.fonts.metrics(glyph.font, glyph.glyph);
            if let Some(metrics) = metrics {
                if let Some(ink) = metrics.ink {
                    let left = x + ink.left * scale;
                    let right = x + ink.right * scale;
                    let top = y + ink.top * scale;
                    let bottom = y + ink.bottom * scale;
                    ascent = ascent.max(top.max(0.0));
                    descent = descent.max((-bottom).max(0.0));
                    ink_top = Some(ink_top.map_or(top, |old: f64| old.max(top)));
                    ink_bottom = Some(ink_bottom.map_or(bottom, |old: f64| old.min(bottom)));
                    ink_left = Some(ink_left.map_or(left, |old: f64| old.min(left)));
                    ink_right = Some(ink_right.map_or(right, |old: f64| old.max(right)));
                } else {
                    ink_complete = false;
                }
            } else {
                ink_complete = false;
            }
            items.push(SceneItem::Glyph(GlyphItem {
                font: glyph.font,
                glyph: glyph.glyph,
                x,
                y,
                size: scale,
                color: ctx.color,
            }));
            x_font += glyph.x_advance;
        }
        let width = x_font * scale;
        if !ink_complete {
            ink_left = None;
            ink_right = None;
        }
        let mut text_runs = Vec::new();
        let offsets: Vec<usize> = shaped.iter().map(|glyph| glyph.cluster as usize).collect();
        if offsets.windows(2).all(|pair| pair[0] <= pair[1]) {
            let mut index = 0;
            while index < shaped.len() {
                let start = offsets[index];
                let mut next = index + 1;
                while next < offsets.len() && offsets[next] == start {
                    next += 1;
                }
                let end = offsets.get(next).copied().unwrap_or(value.len());
                if start < end
                    && end <= value.len()
                    && value.is_char_boundary(start)
                    && value.is_char_boundary(end)
                {
                    text_runs.push(TextRun {
                        range: index..next,
                        text: Arc::from(&value[start..end]),
                    });
                }
                index = next;
            }
        }
        let item_bindings = vec![
            ctx.block_id.map(|block_id| ItemBinding {
                block_id,
                origin: BindingOrigin::Direct,
            });
            items.len()
        ];
        Box {
            width,
            advance: None,
            ascent,
            descent,
            ink_top,
            ink_bottom,
            ink_left,
            ink_right,
            script_reach: None,
            italic_correction: None,
            items,
            text_runs,
            item_bindings,
            placements: Vec::new(),
        }
    }

    fn build_scripts(
        &mut self,
        base: &Expr,
        sup: Option<&Expr>,
        sub: Option<&Expr>,
        limits: crate::ir::LimitsMode,
        ctx: &BuildCtx,
    ) -> Result<Box, MathwrightError> {
        let base_box = self.build(base, ctx)?;
        let script_ctx = self.script_ctx(ctx);
        let sup_box = match sup {
            Some(expr) => Some(self.build(expr, &script_ctx)?),
            None => None,
        };
        let sub_box = match sub {
            Some(expr) => Some(self.build(expr, &script_ctx)?),
            None => None,
        };
        let use_limits = match limits {
            crate::ir::LimitsMode::Forced => true,
            crate::ir::LimitsMode::Suppressed => false,
            crate::ir::LimitsMode::Auto => {
                if matches!(base.untag(), Expr::Brace { .. }) {
                    true
                } else {
                    base.default_limits() && ctx.display
                }
            }
        };
        let large_operator = matches!(base.untag(), Expr::BigOp { .. });
        if use_limits {
            let italic_shift = if large_operator {
                base_box.italic_correction.unwrap_or(0.0) / 2.0
            } else {
                0.0
            };
            Ok(limits_box_shifted(
                &base_box,
                sup_box.as_ref(),
                sub_box.as_ref(),
                ctx.scale,
                0.14,
                italic_shift,
            ))
        } else {
            Ok(script_box(
                &base_box,
                sup_box.as_ref(),
                sub_box.as_ref(),
                ctx.scale,
                self,
                ctx.cramped,
                large_operator,
            ))
        }
    }

    fn build_overset(
        &mut self,
        annotation: &Expr,
        body: &Expr,
        over: bool,
        ctx: &BuildCtx,
    ) -> Result<Box, MathwrightError> {
        let base_box = self.build(body, ctx)?;
        let annotation_ctx = self.script_ctx(ctx);
        let annotation_box = self.build(annotation, &annotation_ctx)?;
        if over {
            Ok(limits_box(
                &base_box,
                Some(&annotation_box),
                None,
                ctx.scale,
                0.08,
            ))
        } else {
            Ok(limits_box(
                &base_box,
                None,
                Some(&annotation_box),
                ctx.scale,
                0.08,
            ))
        }
    }
}

/// Builds a raw Scene from an internal expression AST.
pub(crate) fn layout_scene(
    expr: &Expr,
    fonts: &FontSet,
    limits: &Limits,
    display: bool,
    wrap: Option<WrapOptions>,
) -> Result<RawLayoutOutput, MathwrightError> {
    if wrap.is_some() && !display {
        return Err(MathwrightError::invalid_argument(
            "wrap requires display style",
        ));
    }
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
    let ctx = layout.root_ctx(display);
    let (boxed, line_ranges) = if let Some(wrap) = wrap {
        if wrap.max_width_hundredths_em == 0 {
            return Err(MathwrightError::invalid_argument(
                "wrap width must be positive",
            ));
        }
        layout.build_root(expr, &ctx, wrap)?
    } else {
        (layout.build(expr, &ctx)?, Vec::new())
    };
    let (shift_x, width, ascent, descent) = if layout.has_lap {
        let fallback = if boxed.ink_left.is_some()
            && boxed.ink_right.is_some()
            && boxed.ink_top.is_some()
            && boxed.ink_bottom.is_some()
        {
            None
        } else {
            model::scene_ink_bounds(&boxed.items, fonts)
                .map(|ink| (ink.left, ink.right, ink.top, ink.bottom))
        };
        let ink_left = boxed
            .ink_left
            .or_else(|| fallback.map(|ink| ink.0))
            .unwrap_or(0.0)
            .min(0.0);
        let ink_right = boxed
            .ink_right
            .or_else(|| fallback.map(|ink| ink.1))
            .unwrap_or(boxed.width)
            .max(boxed.width);
        let ink_top = boxed
            .ink_top
            .or_else(|| fallback.map(|ink| ink.2))
            .unwrap_or(boxed.ascent)
            .max(boxed.ascent);
        let ink_bottom = boxed
            .ink_bottom
            .or_else(|| fallback.map(|ink| ink.3))
            .unwrap_or(-boxed.descent)
            .min(-boxed.descent);
        (
            -ink_left,
            (ink_right - ink_left).max(0.0),
            ink_top.max(0.0),
            (-ink_bottom).max(0.0),
        )
    } else {
        (
            0.0,
            boxed.width.max(0.0),
            boxed.ascent.max(0.0),
            boxed.descent.max(0.0),
        )
    };
    let mut scene_box = if shift_x != 0.0 {
        shift_box(&boxed, shift_x, 0.0)
    } else {
        boxed
    };
    let items = std::mem::take(&mut scene_box.items);
    let text_runs = std::mem::take(&mut scene_box.text_runs);
    let item_bindings = std::mem::take(&mut scene_box.item_bindings);
    let mut placements = std::mem::take(&mut scene_box.placements);
    if let Some(root) = placements
        .iter_mut()
        .find(|placement| placement.block_id == 0)
    {
        root.x = 0.0;
        root.baseline = 0.0;
        root.width = width;
        root.ascent = ascent;
        root.descent = descent;
    }
    if item_bindings.len() != items.len() {
        return Err(MathwrightError::scene(format!(
            "internal layout binding length {} does not match item count {}",
            item_bindings.len(),
            items.len()
        )));
    }
    let has_bindings = item_bindings.iter().any(Option::is_some);
    if has_bindings && item_bindings.iter().any(Option::is_none) {
        return Err(MathwrightError::scene(
            "internal layout binding coverage has a gap",
        ));
    }
    if items.len() as u64 > limits.max_scene_items {
        return Err(MathwrightError::ResourceLimit {
            kind: mathwright_font::LimitKind::SceneItems,
            limit: limits.max_scene_items,
            actual: items.len() as u64,
        });
    }
    let groups = if items.is_empty() {
        Vec::new()
    } else if line_ranges.len() > 1 {
        line_ranges
            .into_iter()
            .filter(|range| range.start < range.end)
            .map(|range| SceneGroup {
                range,
                kind: mathwright_scene::GroupKind::Row,
                tex: None,
            })
            .collect()
    } else {
        vec![SceneGroup {
            range: 0..items.len(),
            kind: mathwright_scene::GroupKind::Row,
            tex: None,
        }]
    };
    let mut scene_bindings: Vec<ModelSceneBinding> = Vec::new();
    for (index, binding) in item_bindings.iter().enumerate() {
        let Some(binding) = binding else {
            continue;
        };
        if let Some(last) = scene_bindings.last_mut()
            && last.block_id == binding.block_id
            && last.origin == binding.origin
            && last.item_range.end == index
        {
            last.item_range.end = index + 1;
        } else {
            scene_bindings.push(ModelSceneBinding {
                block_id: binding.block_id,
                item_range: index..index + 1,
                origin: binding.origin,
            });
        }
    }
    let scene_group_bindings = if scene_bindings.is_empty() {
        Vec::new()
    } else {
        groups
            .iter()
            .enumerate()
            .map(|(group_index, _)| ModelSceneGroupBinding {
                block_id: 0,
                group_index,
            })
            .collect()
    };
    let scene = Scene {
        version: SCENE_FORMAT_VERSION,
        width,
        ascent,
        descent,
        items,
        groups,
        text_runs,
    };
    scene
        .validate()
        .map_err(|error| MathwrightError::scene(error.message().to_string()))?;
    Ok(RawLayoutOutput {
        scene,
        warnings: layout.warnings,
        scene_bindings,
        scene_group_bindings,
        placements,
    })
}

/// Lays out a canonical Math IR document into a Scene and public virtual model.
pub fn layout_ir(
    document: &MathIrDocument,
    fonts: &FontSet,
    limits: &Limits,
    display: bool,
) -> Result<LayoutOutput, MathwrightError> {
    layout_ir_with_wrap(document, fonts, limits, display, None)
}

/// Lays out canonical Math IR with optional opt-in wrapping of the root display row.
pub fn layout_ir_with_wrap(
    document: &MathIrDocument,
    fonts: &FontSet,
    limits: &Limits,
    display: bool,
    wrap: Option<WrapOptions>,
) -> Result<LayoutOutput, MathwrightError> {
    let block_ids = model::block_ids_by_node(&document.expression);
    let expr = crate::canonical::lower_ir_to_blocked_expr(document, limits, &block_ids)?;
    let raw = layout_scene(&expr, fonts, limits, display, wrap)?;
    let model = model::build_virtual_model(
        document,
        fonts,
        limits,
        display,
        wrap,
        &raw.warnings,
        &raw.scene,
        &raw.scene_bindings,
        &raw.scene_group_bindings,
        &raw.placements,
    )?;
    let diagnostics = raw.warnings.clone();
    Ok(LayoutOutput {
        scene: raw.scene,
        model,
        warnings: raw.warnings,
        diagnostics,
    })
}

pub(crate) fn shifted(boxed: &Box, dx: f64, dy: f64) -> Vec<SceneItem> {
    boxed
        .items
        .iter()
        .map(|item| shift_item(item, dx, dy))
        .collect()
}

pub(crate) fn shift_item(item: &SceneItem, dx: f64, dy: f64) -> SceneItem {
    match item {
        SceneItem::Glyph(glyph) => SceneItem::Glyph(GlyphItem {
            x: glyph.x + dx,
            y: glyph.y + dy,
            ..glyph.clone()
        }),
        SceneItem::Rule(rule) => SceneItem::Rule(RuleItem {
            x: rule.x + dx,
            y_top: rule.y_top + dy,
            ..rule.clone()
        }),
        SceneItem::Path(path) => SceneItem::Path(PathItem {
            cmds: shift_cmds(&path.cmds, dx, dy),
            fill: path.fill,
            stroke: path.stroke,
        }),
    }
}

pub(crate) fn shift_cmds(cmds: &[PathCmd], dx: f64, dy: f64) -> Vec<PathCmd> {
    cmds.iter()
        .map(|cmd| match *cmd {
            PathCmd::M(x, y) => PathCmd::M(x + dx, y + dy),
            PathCmd::L(x, y) => PathCmd::L(x + dx, y + dy),
            PathCmd::Q(v) => PathCmd::Q([v[0] + dx, v[1] + dy, v[2] + dx, v[3] + dy]),
            PathCmd::C(v) => PathCmd::C([
                v[0] + dx,
                v[1] + dy,
                v[2] + dx,
                v[3] + dy,
                v[4] + dx,
                v[5] + dy,
            ]),
            PathCmd::Z => PathCmd::Z,
        })
        .collect()
}

pub(crate) fn stroke_item(cmds: Vec<PathCmd>, width: f64, color: Option<Color>) -> SceneItem {
    SceneItem::Path(PathItem {
        cmds,
        fill: None,
        stroke: Some(Stroke { width, color }),
    })
}

pub(crate) fn line_stroke(x1: f64, x2: f64, y: f64, width: f64, color: Option<Color>) -> SceneItem {
    stroke_item(vec![PathCmd::M(x1, y), PathCmd::L(x2, y)], width, color)
}

/// Horizontal row with uniform gaps.
pub(crate) fn row_box(boxes: &[Box], gap: f64) -> Box {
    if boxes.is_empty() {
        return Box::empty();
    }
    let mut x = 0.0;
    let mut ascent = 0.0_f64;
    let mut descent = 0.0_f64;
    let mut script_reach: Option<f64> = None;
    let mut ink_left: Option<f64> = None;
    let mut ink_right: Option<f64> = None;
    let mut ink_top: Option<f64> = None;
    let mut ink_bottom: Option<f64> = None;
    let mut ink_complete = true;
    let mut items = Vec::new();
    let mut text_runs = Vec::new();
    let mut item_bindings = Vec::new();
    let mut placements = Vec::new();
    for boxed in boxes {
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            boxed,
            x,
            0.0,
        );
        script_reach = boxed.script_reach.map(|value| x + value);
        if boxed.ink_left.is_some() || boxed.ink_right.is_some() {
            let left = x + boxed.ink_left.unwrap_or(0.0);
            let right = x + boxed.ink_right.unwrap_or(boxed.width);
            ink_left = Some(ink_left.map_or(left, |old| old.min(left)));
            ink_right = Some(ink_right.map_or(right, |old| old.max(right)));
            if let Some(top) = boxed.ink_top {
                ink_top = Some(ink_top.map_or(top, |old: f64| old.max(top)));
            }
            if let Some(bottom) = boxed.ink_bottom {
                ink_bottom = Some(ink_bottom.map_or(bottom, |old: f64| old.min(bottom)));
            }
        } else if !boxed.items.is_empty() {
            ink_complete = false;
        }
        x += boxed.width + gap;
        ascent = ascent.max(boxed.ascent);
        descent = descent.max(boxed.descent);
    }
    let has_ink = ink_complete && ink_left.is_some() && ink_right.is_some();
    Box {
        width: (x - gap).max(0.0),
        advance: None,
        ascent,
        descent,
        ink_top: if has_ink { ink_top } else { None },
        ink_bottom: if has_ink { ink_bottom } else { None },
        ink_left: if has_ink { ink_left } else { None },
        ink_right: if has_ink { ink_right } else { None },
        script_reach,
        italic_correction: None,
        items,
        text_runs,
        item_bindings,
        placements,
    }
}

/// Horizontal row with TeX inter-atom spacing.
pub(crate) fn math_row_box(atoms: &[(Box, usize)], size: f64) -> Box {
    if atoms.is_empty() {
        return Box::empty();
    }
    let mut items = Vec::new();
    let mut text_runs = Vec::new();
    let mut item_bindings = Vec::new();
    let mut placements = Vec::new();
    let mut x = 0.0;
    let mut ascent = 0.0_f64;
    let mut descent = 0.0_f64;
    let mut script_reach: Option<f64> = None;
    let mut ink_left: Option<f64> = None;
    let mut ink_right: Option<f64> = None;
    let mut ink_top: Option<f64> = None;
    let mut ink_bottom: Option<f64> = None;
    let mut ink_complete = true;
    for (index, (boxed, class)) in atoms.iter().enumerate() {
        if index > 0 {
            let left_class = atoms[index - 1].1;
            let level = SPACING_TABLE[left_class][*class] as usize;
            x += MU_EM.get(level).copied().unwrap_or(0.0) * size;
        }
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            boxed,
            x,
            0.0,
        );
        script_reach = boxed.script_reach.map(|value| x + value);
        if boxed.ink_left.is_some() || boxed.ink_right.is_some() {
            let left = x + boxed.ink_left.unwrap_or(0.0);
            let right = x + boxed.ink_right.unwrap_or(boxed.width);
            ink_left = Some(ink_left.map_or(left, |old| old.min(left)));
            ink_right = Some(ink_right.map_or(right, |old| old.max(right)));
            if let Some(top) = boxed.ink_top {
                ink_top = Some(ink_top.map_or(top, |old: f64| old.max(top)));
            }
            if let Some(bottom) = boxed.ink_bottom {
                ink_bottom = Some(ink_bottom.map_or(bottom, |old: f64| old.min(bottom)));
            }
        } else if !boxed.items.is_empty() {
            ink_complete = false;
        }
        x += boxed.width;
        ascent = ascent.max(boxed.ascent);
        descent = descent.max(boxed.descent);
    }
    let has_ink = ink_complete && ink_left.is_some() && ink_right.is_some();
    Box {
        width: x.max(0.0),
        advance: None,
        ascent,
        descent,
        ink_top: if has_ink { ink_top } else { None },
        ink_bottom: if has_ink { ink_bottom } else { None },
        ink_left: if has_ink { ink_left } else { None },
        ink_right: if has_ink { ink_right } else { None },
        script_reach,
        italic_correction: None,
        items,
        text_runs,
        item_bindings,
        placements,
    }
}

pub(crate) fn centered_x(width: f64, child: &Box) -> f64 {
    if child.ink_left.is_none() && child.ink_right.is_none() {
        (width - child.width) / 2.0
    } else {
        let ink_center =
            (child.ink_left.unwrap_or(0.0) + child.ink_right.unwrap_or(child.width)) / 2.0;
        width / 2.0 - ink_center
    }
}

/// Places scripts or annotations above and below a base.
pub(crate) fn limits_box(
    base: &Box,
    sup: Option<&Box>,
    sub: Option<&Box>,
    size: f64,
    gap_factor: f64,
) -> Box {
    limits_box_shifted(base, sup, sub, size, gap_factor, 0.0)
}

fn limits_box_shifted(
    base: &Box,
    sup: Option<&Box>,
    sub: Option<&Box>,
    size: f64,
    gap_factor: f64,
    italic_shift: f64,
) -> Box {
    let gap = gap_factor * size;
    let center_width = base
        .width
        .max(sup.map(|value| value.width).unwrap_or(0.0))
        .max(sub.map(|value| value.width).unwrap_or(0.0));
    let (width, base_x, sup_x, sub_x) = if italic_shift == 0.0 {
        (
            center_width,
            (center_width - base.width) / 2.0,
            sup.map(|value| centered_x(center_width, value)),
            sub.map(|value| centered_x(center_width, value)),
        )
    } else {
        let base_x = (center_width - base.width) / 2.0;
        let sup_x = sup.map(|value| centered_x(center_width, value) + italic_shift);
        let sub_x = sub.map(|value| centered_x(center_width, value) - italic_shift);
        let min_x = 0.0_f64
            .min(base_x)
            .min(sup_x.unwrap_or(0.0))
            .min(sub_x.unwrap_or(0.0));
        let max_x = center_width
            .max(base_x + base.width)
            .max(
                sup.map(|value| sup_x.unwrap_or(0.0) + value.width)
                    .unwrap_or(0.0),
            )
            .max(
                sub.map(|value| sub_x.unwrap_or(0.0) + value.width)
                    .unwrap_or(0.0),
            );
        (
            max_x - min_x,
            base_x - min_x,
            sup_x.map(|value| value - min_x),
            sub_x.map(|value| value - min_x),
        )
    };
    let mut items = Vec::new();
    let mut text_runs = Vec::new();
    let mut item_bindings = Vec::new();
    let mut placements = Vec::new();
    append_box(
        &mut items,
        &mut text_runs,
        &mut item_bindings,
        &mut placements,
        base,
        base_x,
        0.0,
    );
    let mut ascent = base.ascent;
    let mut descent = base.descent;
    if let Some(sup) = sup {
        let sup_baseline = base.ascent + gap + sup.descent;
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            sup,
            sup_x.unwrap_or(0.0),
            sup_baseline,
        );
        ascent = ascent.max(sup_baseline + sup.ascent);
    }
    if let Some(sub) = sub {
        let sub_baseline = -(base.descent + gap + sub.ascent);
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            sub,
            sub_x.unwrap_or(0.0),
            sub_baseline,
        );
        descent = descent.max(-sub_baseline + sub.descent);
    }
    let mut boxed = Box::plain(width, ascent, descent, items);
    boxed.text_runs = text_runs;
    boxed.item_bindings = item_bindings;
    boxed.placements = placements;
    boxed
}

fn script_box(
    base: &Box,
    sup: Option<&Box>,
    sub: Option<&Box>,
    size: f64,
    layout: &Layout<'_>,
    cramped: bool,
    large_operator: bool,
) -> Box {
    let gap = layout.constant(MathConstant::SpaceAfterScript, size, 0.06);
    let base_italic = base.italic_correction.unwrap_or(0.0);
    let italic = if large_operator || sup.map(|value| value.width == 0.0).unwrap_or(true) {
        0.0
    } else {
        base_italic
    };
    let advance = base.advance.unwrap_or(base.width);
    let script_x = match base.script_reach {
        Some(reach) if large_operator => reach + gap,
        Some(reach) => reach + italic + gap,
        None => base.width.max(advance + italic) + gap,
    };
    let sub_x = if large_operator {
        script_x - base_italic
    } else {
        script_x
    };
    let mut sup_shift = 0.0;
    if let Some(sup) = sup {
        let min_up = if cramped {
            layout.constant(MathConstant::SuperscriptShiftUpCramped, size, 0.363)
        } else {
            layout.constant(MathConstant::SuperscriptShiftUp, size, 0.363)
        };
        let drop_max = layout.constant(MathConstant::SuperscriptBaselineDropMax, size, 0.25);
        let bottom_min = layout.constant(MathConstant::SuperscriptBottomMin, size, 0.108);
        sup_shift = min_up
            .max(base.ascent - drop_max)
            .max(sup.descent + bottom_min);
    }
    let mut sub_shift = 0.0;
    if let Some(sub) = sub {
        let min_down = layout.constant(MathConstant::SubscriptShiftDown, size, 0.247);
        let drop_min = layout.constant(MathConstant::SubscriptBaselineDropMin, size, 0.2);
        let top_max = layout.constant(MathConstant::SubscriptTopMax, size, 0.344);
        sub_shift = min_down
            .max(base.descent + drop_min)
            .max(sub.ascent - top_max);
    }
    if let (Some(sup), Some(sub)) = (sup, sub) {
        let gap_min = layout.constant(MathConstant::SubSuperscriptGapMin, size, 0.16);
        let gap_here = sup_shift + sub_shift - sup.descent - sub.ascent;
        if gap_here < gap_min {
            sup_shift += gap_min - gap_here;
        }
    }
    let script_right = sup
        .map(|value| script_x + value.width)
        .unwrap_or(0.0)
        .max(sub.map(|value| sub_x + value.width).unwrap_or(0.0));
    let mut items = Vec::new();
    let mut text_runs = Vec::new();
    let mut item_bindings = Vec::new();
    let mut placements = Vec::new();
    append_box(
        &mut items,
        &mut text_runs,
        &mut item_bindings,
        &mut placements,
        base,
        0.0,
        0.0,
    );
    if let Some(sup) = sup {
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            sup,
            script_x,
            sup_shift,
        );
    }
    if let Some(sub) = sub {
        append_box(
            &mut items,
            &mut text_runs,
            &mut item_bindings,
            &mut placements,
            sub,
            sub_x,
            -sub_shift,
        );
    }
    Box {
        text_runs,
        item_bindings,
        placements,
        width: if script_right > 0.0 {
            base.width.max(script_right)
        } else {
            base.width
        },
        advance: Some(advance),
        ascent: base
            .ascent
            .max(sup.map(|value| sup_shift + value.ascent).unwrap_or(0.0)),
        descent: base
            .descent
            .max(sub.map(|value| sub_shift + value.descent).unwrap_or(0.0)),
        ink_top: None,
        ink_bottom: None,
        ink_left: None,
        ink_right: None,
        script_reach: None,
        italic_correction: None,
        items,
    }
}
