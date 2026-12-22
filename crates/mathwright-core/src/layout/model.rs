//! Virtual model construction from canonical Math IR and layout geometry.

use std::collections::BTreeMap;

use mathwright_font::{Diagnostic, FontSet, MathwrightError};
use mathwright_ir::{IrNode, MathIrDocument, NodeId, NodeKind, SourceSpan};
use mathwright_model::{
    BlockId, BlockRole, Geometry, MODEL_SCHEMA_VERSION, ModelBlock, ModelBounds, ModelSceneBinding,
    ModelSceneGroupBinding, ModelSourceSpan, VirtualModel,
};

use super::{LAYOUT_VERSION, layout_scene};
use crate::canonical::lower_ir_to_expr;
use crate::limits::Limits;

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
pub(crate) fn build_virtual_model(
    document: &MathIrDocument,
    fonts: &FontSet,
    limits: &Limits,
    display: bool,
    diagnostics: &[Diagnostic],
    scene_bindings: &[ModelSceneBinding],
    scene_group_bindings: &[ModelSceneGroupBinding],
) -> Result<VirtualModel, MathwrightError> {
    let pending = build_pending(&document.expression, fonts, limits, display)?;
    let bounds = ModelBounds {
        width: pending.geometry.width,
        ascent: pending.geometry.ascent,
        descent: pending.geometry.descent,
        height: pending.geometry.height,
    };
    let mut blocks = Vec::new();
    let mut source_spans = Vec::new();
    let root = flatten(pending, &mut blocks, &mut source_spans);
    let model = VirtualModel {
        schema_version: MODEL_SCHEMA_VERSION.to_string(),
        root,
        bounds,
        baseline: 0.0,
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

fn build_pending(
    node: &IrNode,
    fonts: &FontSet,
    limits: &Limits,
    display: bool,
) -> Result<PendingBlock, MathwrightError> {
    let single = MathIrDocument::new(node.clone());
    let expr = lower_ir_to_expr(&single, limits)?;
    let raw = layout_scene(&expr, fonts, limits, display)?;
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
        .map(|child| build_pending(child, fonts, limits, display))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PendingBlock {
        ir_node: node.id,
        role: block_role(&node.kind),
        geometry,
        span: node.span,
        children,
    })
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
        baseline: 0.0,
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
