//! Virtual model construction from canonical Math IR and layout geometry.

use std::collections::BTreeMap;

use mathwright_font::{Diagnostic, FontSet, MathwrightError};
use mathwright_ir::{IrNode, MathIrDocument, NodeId, NodeKind, SourceMapEntry, SourceSpan};
use mathwright_model::{
    BlockId, BlockRole, Geometry, InkBounds, MODEL_SCHEMA_VERSION, ModelBlock, ModelBounds,
    ModelSceneBinding, ModelSceneGroupBinding, ModelSourceSpan, VirtualModel,
};
use mathwright_scene::{PathCmd, PathItem, Scene, SceneItem};

use super::{BlockPlacement, LAYOUT_VERSION, layout_scene};
use crate::canonical::lower_ir_to_expr;
use crate::limits::Limits;
use crate::request::WrapOptions;

pub(crate) fn scene_item_ink_bounds(item: &SceneItem, fonts: &FontSet) -> Option<InkBounds> {
    match item {
        SceneItem::Glyph(glyph) => {
            let metrics = fonts.metrics(glyph.font, glyph.glyph)?;
            let ink = metrics.ink?;
            Some(InkBounds {
                left: glyph.x + ink.left * glyph.size,
                right: glyph.x + ink.right * glyph.size,
                bottom: glyph.y + ink.bottom * glyph.size,
                top: glyph.y + ink.top * glyph.size,
            })
        }
        SceneItem::Rule(rule) => Some(InkBounds {
            left: rule.x,
            right: rule.x + rule.width,
            bottom: rule.y_top - rule.thickness,
            top: rule.y_top,
        }),
        SceneItem::Path(path) => path_ink_bounds(path),
    }
}

fn path_ink_bounds(path: &PathItem) -> Option<InkBounds> {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut any = false;
    let mut include = |x: f64, y: f64| {
        any = true;
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    };
    for cmd in &path.cmds {
        match *cmd {
            PathCmd::M(x, y) | PathCmd::L(x, y) => include(x, y),
            PathCmd::Q(values) => {
                include(values[0], values[1]);
                include(values[2], values[3]);
            }
            PathCmd::C(values) => {
                include(values[0], values[1]);
                include(values[2], values[3]);
                include(values[4], values[5]);
            }
            PathCmd::Z => {}
        }
    }
    if !any {
        return None;
    }
    if let Some(stroke) = &path.stroke {
        let half = stroke.width.max(0.0) / 2.0;
        min_x -= half;
        max_x += half;
        min_y -= half;
        max_y += half;
    }
    Some(InkBounds {
        left: min_x,
        right: max_x,
        bottom: min_y,
        top: max_y,
    })
}

pub(crate) fn union_ink(existing: Option<InkBounds>, other: InkBounds) -> InkBounds {
    match existing {
        Some(ink) => InkBounds {
            left: ink.left.min(other.left),
            right: ink.right.max(other.right),
            bottom: ink.bottom.min(other.bottom),
            top: ink.top.max(other.top),
        },
        None => other,
    }
}

pub(crate) fn scene_ink_bounds(items: &[SceneItem], fonts: &FontSet) -> Option<InkBounds> {
    let mut bounds = None;
    for item in items {
        if let Some(ink) = scene_item_ink_bounds(item, fonts) {
            bounds = Some(union_ink(bounds, ink));
        }
    }
    bounds
}

pub(crate) fn block_ids_by_node(root: &IrNode) -> BTreeMap<NodeId, BlockId> {
    let mut map = BTreeMap::new();
    let mut next = 0;
    assign_block_ids(root, &mut next, &mut map);
    map
}

fn assign_block_ids(node: &IrNode, next: &mut BlockId, map: &mut BTreeMap<NodeId, BlockId>) {
    let id = *next;
    *next += 1;
    map.insert(node.id, id);
    let mut children = Vec::new();
    node.visit_children(&mut |child| children.push(child));
    for child in children {
        assign_block_ids(child, next, map);
    }
}

struct PendingBlock {
    ir_node: NodeId,
    role: BlockRole,
    geometry: Geometry,
    span: Option<SourceSpan>,
    children: Vec<PendingBlock>,
}

/// Builds a validated virtual model for a canonical IR document.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_virtual_model(
    document: &MathIrDocument,
    fonts: &FontSet,
    limits: &Limits,
    display: bool,
    wrap: Option<WrapOptions>,
    diagnostics: &[Diagnostic],
    scene: &Scene,
    scene_bindings: &[ModelSceneBinding],
    scene_group_bindings: &[ModelSceneGroupBinding],
    placements: &[BlockPlacement],
) -> Result<VirtualModel, MathwrightError> {
    let pending = build_pending(&document.expression, fonts, limits, display, wrap)?;
    let bounds = ModelBounds {
        width: pending.geometry.width,
        ascent: pending.geometry.ascent,
        descent: pending.geometry.descent,
        height: pending.geometry.height,
    };
    let mut blocks = Vec::new();
    let mut source_spans = Vec::new();
    let root = flatten(pending, &mut blocks, &mut source_spans);
    apply_scene_ink_bounds(&mut blocks, root, scene, fonts, scene_bindings, placements)?;
    let model = VirtualModel {
        schema_version: MODEL_SCHEMA_VERSION.to_string(),
        root,
        bounds,
        blocks,
        source_spans,
        diagnostics: diagnostics.to_vec(),
        layout_fingerprint: format!("layout/{LAYOUT_VERSION}/fonts/{:016x}", fonts.fingerprint()),
        scene_bindings: scene_bindings.to_vec(),
        scene_group_bindings: scene_group_bindings.to_vec(),
    };
    model.validate()?;
    Ok(model)
}

fn apply_scene_ink_bounds(
    blocks: &mut [ModelBlock],
    root: BlockId,
    scene: &Scene,
    fonts: &FontSet,
    scene_bindings: &[ModelSceneBinding],
    placements: &[BlockPlacement],
) -> Result<(), MathwrightError> {
    let index_by_id: BTreeMap<BlockId, usize> = blocks
        .iter()
        .enumerate()
        .map(|(index, block)| (block.id, index))
        .collect();
    let mut parent: BTreeMap<BlockId, BlockId> = BTreeMap::new();
    for block in blocks.iter() {
        for child in &block.children {
            parent.insert(*child, block.id);
        }
    }
    let mut owners = vec![root; scene.items.len()];
    for binding in scene_bindings {
        if binding.item_range.start > binding.item_range.end
            || binding.item_range.end > scene.items.len()
        {
            return Err(MathwrightError::scene(
                "scene binding range is out of bounds",
            ));
        }
        if !index_by_id.contains_key(&binding.block_id) {
            return Err(MathwrightError::scene(format!(
                "scene binding references missing block {}",
                binding.block_id
            )));
        }
        for slot in &mut owners[binding.item_range.clone()] {
            *slot = binding.block_id;
        }
    }
    let mut scene_inks: Vec<Option<InkBounds>> = vec![None; blocks.len()];
    for (item, owner) in scene.items.iter().zip(&owners) {
        let Some(ink) = scene_item_ink_bounds(item, fonts) else {
            continue;
        };
        let mut current = Some(*owner);
        while let Some(block_id) = current {
            if let Some(&index) = index_by_id.get(&block_id) {
                scene_inks[index] = Some(union_ink(scene_inks[index], ink));
            }
            current = parent.get(&block_id).copied();
        }
    }
    let placement_by_id: BTreeMap<BlockId, BlockPlacement> = placements
        .iter()
        .map(|placement| (placement.block_id, *placement))
        .collect();
    for (index, block) in blocks.iter_mut().enumerate() {
        let Some(scene_ink) = scene_inks[index] else {
            block.geometry.ink_bounds = None;
            continue;
        };
        let (origin_x, origin_y) = placement_by_id
            .get(&block.id)
            .map(|placement| (placement.x, placement.baseline))
            .unwrap_or((0.0, 0.0));
        block.geometry.ink_bounds = Some(InkBounds {
            left: scene_ink.left - origin_x,
            right: scene_ink.right - origin_x,
            bottom: scene_ink.bottom - origin_y,
            top: scene_ink.top - origin_y,
        });
    }
    Ok(())
}

fn build_pending(
    node: &IrNode,
    fonts: &FontSet,
    limits: &Limits,
    display: bool,
    wrap: Option<WrapOptions>,
) -> Result<PendingBlock, MathwrightError> {
    let mut single = MathIrDocument::new(node.clone());
    collect_subtree_source_map(node, &mut single.source_map);
    let expr = lower_ir_to_expr(&single, limits)?;
    let raw = layout_scene(&expr, fonts, limits, display, wrap)?;
    let geometry = Geometry {
        width: raw.scene.width,
        ascent: raw.scene.ascent,
        descent: raw.scene.descent,
        height: raw.scene.ascent + raw.scene.descent,
        ink_bounds: None,
    };
    let mut child_refs = Vec::new();
    node.visit_children(&mut |child| child_refs.push(child));
    let children = child_refs
        .into_iter()
        .map(|child| build_pending(child, fonts, limits, display, None))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PendingBlock {
        ir_node: node.id,
        role: block_role(&node.kind),
        geometry,
        span: node.span,
        children,
    })
}

fn collect_subtree_source_map(node: &IrNode, entries: &mut Vec<SourceMapEntry>) {
    if let Some(span) = node.span {
        entries.push(SourceMapEntry {
            node_id: node.id,
            span,
            input_format: None,
        });
    }
    let mut children = Vec::new();
    node.visit_children(&mut |child| children.push(child));
    for child in children {
        collect_subtree_source_map(child, entries);
    }
}

fn flatten(
    pending: PendingBlock,
    blocks: &mut Vec<ModelBlock>,
    source_spans: &mut Vec<ModelSourceSpan>,
) -> BlockId {
    let id = blocks.len() as BlockId;
    let span = pending.span;
    blocks.push(ModelBlock {
        id,
        ir_node: Some(pending.ir_node),
        role: pending.role,
        geometry: pending.geometry,
        children: Vec::new(),
        source_span: span,
    });
    let mut child_ids = Vec::with_capacity(pending.children.len());
    for child in pending.children {
        child_ids.push(flatten(child, blocks, source_spans));
    }
    if let Some(block) = blocks.get_mut(id as usize) {
        block.children = child_ids;
    }
    if let Some(span) = span {
        source_spans.push(ModelSourceSpan {
            block_id: id,
            ir_node: Some(pending.ir_node),
            span,
        });
    }
    id
}

fn block_role(kind: &NodeKind) -> BlockRole {
    match kind {
        NodeKind::Row { .. } => BlockRole::Row,
        NodeKind::Identifier { .. }
        | NodeKind::Number { .. }
        | NodeKind::Operator { .. }
        | NodeKind::LargeOperator { .. }
        | NodeKind::OperatorName { .. }
        | NodeKind::Delimiter { .. } => BlockRole::Atom,
        NodeKind::Fraction { .. } => BlockRole::Fraction,
        NodeKind::Scripts { .. } => BlockRole::Script,
        NodeKind::Radical { .. } => BlockRole::Radical,
        NodeKind::Fenced { .. } => BlockRole::Delimiter,
        NodeKind::Accent { .. }
        | NodeKind::Brace { .. }
        | NodeKind::Over { .. }
        | NodeKind::Under { .. }
        | NodeKind::StretchyArrow { .. } => BlockRole::Accent,
        NodeKind::Grid { .. } => BlockRole::Grid,
        NodeKind::Text { .. } => BlockRole::Text,
        NodeKind::Space { .. } => BlockRole::Space,
        _ => BlockRole::Container,
    }
}
