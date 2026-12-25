//! Compact editor trace `trace/1`, hit-testing and selection rectangles.
//!
//! Trace coordinates are in scene `em` with the y axis pointing up and the root baseline at `y = 0`.
//! Block coordinates are absolute to the scene root, never parent-relative.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use mathwright_font::FontSet;
use mathwright_ir::{NodeId, SourceSpan};
use mathwright_model::{BindingOrigin, BlockId, BlockRole, InkBounds, VirtualModel};
use mathwright_scene::{PathCmd, Scene, SceneItem};
use serde::{Deserialize, Serialize};

use crate::MathwrightError;
use crate::layout::{BlockPlacement, LayoutOutput};

/// Current schema version of the editor trace response.
pub use mathwright_contract::TRACE_SCHEMA_VERSION;

/// Filter controlling optional editor trace sections.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraceFilter {
    /// Include the per-item bounds array. Defaults to `true`.
    pub include_items: bool,
}

impl Default for TraceFilter {
    fn default() -> Self {
        Self {
            include_items: true,
        }
    }
}

/// One block in the editor trace with scene-space placement.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceBlock {
    /// Model block identifier.
    pub id: BlockId,
    /// Parent block identifier, or `None` for the root block.
    pub parent: Option<BlockId>,
    /// Semantic block role.
    pub role: BlockRole,
    /// Math IR node identifier, when known.
    pub ir_node: Option<NodeId>,
    /// Source byte span associated with the block, when known.
    pub source_span: Option<SourceSpan>,
    /// Half-open range of scene items covered by this block and its descendants.
    pub item_range: Range<usize>,
    /// Scene group index bound to this block, when known.
    pub group_index: Option<usize>,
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
    /// Optional ink bounds in scene `em`.
    pub ink_bounds: Option<InkBounds>,
}

/// Bounds of one scene item in scene `em`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceItem {
    /// Index into `Scene.items`.
    pub index: usize,
    /// Block that directly owns this item.
    pub block_id: BlockId,
    /// Item bounds in scene `em`.
    pub bounds: InkBounds,
    /// Whether the item is generated geometry such as a fraction rule or radical.
    pub generated: bool,
}

/// Visible semantic text run with its scene item range and owning block.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceTextRun {
    /// Block that owns the run.
    pub block_id: BlockId,
    /// Half-open range of scene item indices covered by the run.
    pub item_range: Range<usize>,
    /// Unicode text represented by the glyph items.
    pub text: String,
}

/// Compact editor trace `trace/1` built from one laid-out Scene and its virtual model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    /// Schema version, always [`TRACE_SCHEMA_VERSION`].
    pub schema_version: String,
    /// Units of all coordinates and sizes, always `em`.
    pub units: String,
    /// Scene advance width in `em`.
    pub width: f64,
    /// Scene height above the root baseline in `em`.
    pub ascent: f64,
    /// Scene depth below the root baseline in `em`.
    pub descent: f64,
    /// Blocks ordered by ascending block identifier.
    pub blocks: Vec<TraceBlock>,
    /// Optional per-item bounds array, empty when disabled by [`TraceFilter`].
    #[serde(default)]
    pub items: Vec<TraceItem>,
    /// Visible semantic text runs in scene order.
    pub text_runs: Vec<TraceTextRun>,
}

/// Result of hit-testing a scene-space point in `em`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HitTestResult {
    /// Deepest block containing the point, or the root block on a miss.
    pub block_id: BlockId,
    /// Scene item containing the point, when item bounds are present and cover the point.
    pub item_index: Option<usize>,
    /// Source span of the item block or resolved block, when known.
    pub source_span: Option<SourceSpan>,
    /// `true` when the point lies inside at least one block box.
    pub hit: bool,
    /// `true` when the point missed every block and `block_id` fell back to the root.
    pub fallback: bool,
}

/// Highlight rectangle in scene `em` for one selected block.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SelectionRect {
    /// Block producing this rectangle.
    pub block_id: BlockId,
    /// Left edge in scene `em`.
    pub left: f64,
    /// Right edge in scene `em`.
    pub right: f64,
    /// Bottom edge in scene `em`.
    pub bottom: f64,
    /// Top edge in scene `em`.
    pub top: f64,
}

impl Trace {
    /// Validates schema version, block tree links, ranges and geometry invariants.
    pub fn validate(&self) -> Result<(), MathwrightError> {
        if self.schema_version != TRACE_SCHEMA_VERSION {
            return Err(invalid(format!(
                "unsupported trace schema version: {}",
                self.schema_version
            )));
        }
        if self.units != "em" {
            return Err(invalid(format!(
                "trace units must be em, got {}",
                self.units
            )));
        }
        validate_finite_non_negative("width", self.width)?;
        validate_finite_non_negative("ascent", self.ascent)?;
        validate_finite_non_negative("descent", self.descent)?;
        if self.blocks.is_empty() {
            return Err(invalid("trace has no blocks"));
        }
        let mut ids = BTreeSet::new();
        for block in &self.blocks {
            if !ids.insert(block.id) {
                return Err(invalid(format!("duplicate trace block id {}", block.id)));
            }
        }
        let mut roots = Vec::new();
        let mut children: BTreeMap<BlockId, Vec<BlockId>> = BTreeMap::new();
        for block in &self.blocks {
            if !block.x.is_finite()
                || !block.baseline.is_finite()
                || !block.width.is_finite()
                || !block.ascent.is_finite()
                || !block.descent.is_finite()
            {
                return Err(invalid(format!(
                    "trace block {} has non-finite geometry",
                    block.id
                )));
            }
            if block.width < 0.0 || block.ascent < 0.0 || block.descent < 0.0 {
                return Err(invalid(format!(
                    "trace block {} has negative dimensions",
                    block.id
                )));
            }
            if let Some(ink) = block.ink_bounds
                && (!ink.left.is_finite()
                    || !ink.right.is_finite()
                    || !ink.bottom.is_finite()
                    || !ink.top.is_finite())
            {
                return Err(invalid(format!(
                    "trace block {} has non-finite ink bounds",
                    block.id
                )));
            }
            if let Some(span) = block.source_span
                && span.start > span.end
            {
                return Err(invalid(format!(
                    "trace block {} has a reversed source span",
                    block.id
                )));
            }
            match block.parent {
                None => roots.push(block.id),
                Some(parent) => {
                    if parent == block.id {
                        return Err(invalid(format!(
                            "trace block {} is its own parent",
                            block.id
                        )));
                    }
                    if !ids.contains(&parent) {
                        return Err(invalid(format!(
                            "trace block {} references missing parent {}",
                            block.id, parent
                        )));
                    }
                    children.entry(parent).or_default().push(block.id);
                }
            }
        }
        if roots.len() != 1 {
            return Err(invalid(format!(
                "trace must have exactly one root block, found {}",
                roots.len()
            )));
        }
        let root_id = roots[0];
        let mut visited = BTreeSet::new();
        let mut stack = vec![root_id];
        while let Some(id) = stack.pop() {
            if !visited.insert(id) {
                return Err(invalid(format!(
                    "trace contains a cycle or shared block at {id}"
                )));
            }
            if let Some(list) = children.get(&id) {
                stack.extend(list.iter().copied());
            }
        }
        if visited.len() != self.blocks.len() {
            return Err(invalid("trace contains unreachable blocks"));
        }
        let root = self
            .blocks
            .iter()
            .find(|block| block.id == root_id)
            .ok_or_else(|| invalid("trace root is missing"))?;
        let total_items = if self.items.is_empty() {
            root.item_range.end
        } else {
            self.items.len()
        };
        for block in &self.blocks {
            if block.item_range.start > block.item_range.end || block.item_range.end > total_items {
                return Err(invalid(format!(
                    "trace block {} item range {}..{} is out of bounds for {total_items} items",
                    block.id, block.item_range.start, block.item_range.end
                )));
            }
            if let Some(parent_id) = block.parent {
                let parent = self
                    .blocks
                    .iter()
                    .find(|candidate| candidate.id == parent_id)
                    .ok_or_else(|| invalid("trace parent is missing"))?;
                if parent.item_range.start > block.item_range.start
                    || block.item_range.end > parent.item_range.end
                {
                    return Err(invalid(format!(
                        "trace block {} item range {}..{} escapes parent {} range {}..{}",
                        block.id,
                        block.item_range.start,
                        block.item_range.end,
                        parent.id,
                        parent.item_range.start,
                        parent.item_range.end
                    )));
                }
            }
        }
        if root.item_range.start != 0 || root.item_range.end != total_items {
            return Err(invalid(format!(
                "trace root item range {}..{} does not cover 0..{total_items}",
                root.item_range.start, root.item_range.end
            )));
        }
        for (position, item) in self.items.iter().enumerate() {
            if item.index != position {
                return Err(invalid(format!(
                    "trace item at position {position} has index {}",
                    item.index
                )));
            }
            let Some(owner) = self.blocks.iter().find(|block| block.id == item.block_id) else {
                return Err(invalid(format!(
                    "trace item {} references missing block {}",
                    item.index, item.block_id
                )));
            };
            if !owner.item_range.contains(&item.index) {
                return Err(invalid(format!(
                    "trace item {} escapes block {} item range",
                    item.index, item.block_id
                )));
            }
            if !item.bounds.left.is_finite()
                || !item.bounds.right.is_finite()
                || !item.bounds.bottom.is_finite()
                || !item.bounds.top.is_finite()
            {
                return Err(invalid(format!(
                    "trace item {} has non-finite bounds",
                    item.index
                )));
            }
        }
        let mut previous_end = 0usize;
        for run in &self.text_runs {
            if run.text.is_empty() {
                return Err(invalid("trace text run is empty"));
            }
            if run.item_range.start >= run.item_range.end || run.item_range.end > total_items {
                return Err(invalid(format!(
                    "trace text run range {}..{} is out of bounds for {total_items} items",
                    run.item_range.start, run.item_range.end
                )));
            }
            if run.item_range.start < previous_end {
                return Err(invalid("trace text runs overlap or are out of order"));
            }
            if !ids.contains(&run.block_id) {
                return Err(invalid(format!(
                    "trace text run references missing block {}",
                    run.block_id
                )));
            }
            previous_end = run.item_range.end;
        }
        Ok(())
    }

    /// Serializes the trace as compact JSON after validation.
    pub fn to_json(&self) -> Result<String, MathwrightError> {
        self.validate()?;
        serde_json::to_string(self)
            .map_err(|error| MathwrightError::internal(format!("json encode: {error}")))
    }

    /// Serializes the trace as pretty JSON after validation.
    pub fn to_json_pretty(&self) -> Result<String, MathwrightError> {
        self.validate()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| MathwrightError::internal(format!("json encode: {error}")))
    }
}

fn invalid(message: impl Into<String>) -> MathwrightError {
    MathwrightError::invalid_argument(message)
}

fn validate_finite_non_negative(name: &str, value: f64) -> Result<(), MathwrightError> {
    if !value.is_finite() || value < 0.0 {
        return Err(invalid(format!("trace {name} is invalid: {value}")));
    }
    Ok(())
}

/// Builds an editor trace from one laid-out Scene, virtual model and tracked block placements.
pub fn build_trace(
    layout: &LayoutOutput,
    fonts: &FontSet,
    filter: &TraceFilter,
) -> Result<Trace, MathwrightError> {
    build_trace_parts(
        &layout.scene,
        &layout.model,
        &layout.placements,
        fonts,
        filter,
    )
}

impl LayoutOutput {
    /// Builds the editor trace for this layout without re-parsing or re-layout.
    pub fn trace(&self, fonts: &FontSet, filter: &TraceFilter) -> Result<Trace, MathwrightError> {
        build_trace(self, fonts, filter)
    }
}

fn build_trace_parts(
    scene: &Scene,
    model: &VirtualModel,
    placements: &[BlockPlacement],
    fonts: &FontSet,
    filter: &TraceFilter,
) -> Result<Trace, MathwrightError> {
    scene
        .validate()
        .map_err(|error| invalid(format!("invalid scene for trace: {}", error.message())))?;
    model
        .validate()
        .map_err(|error| invalid(format!("invalid model for trace: {}", error.message())))?;
    let block_count = model.blocks.len();
    let index_by_id: BTreeMap<BlockId, usize> = model
        .blocks
        .iter()
        .enumerate()
        .map(|(index, block)| (block.id, index))
        .collect();
    let mut parent_by_id: BTreeMap<BlockId, Option<BlockId>> = BTreeMap::new();
    parent_by_id.insert(model.root, None);
    for block in &model.blocks {
        for child in &block.children {
            parent_by_id.insert(*child, Some(block.id));
        }
    }
    let group_by_id = group_indices(&model.scene_group_bindings);
    let placement_by_id: BTreeMap<BlockId, BlockPlacement> = placements
        .iter()
        .map(|placement| (placement.block_id, *placement))
        .collect();

    let item_count = scene.items.len();
    let mut owners = vec![model.root; item_count];
    let mut generated = vec![false; item_count];
    let mut bound = vec![false; item_count];
    for binding in &model.scene_bindings {
        if binding.item_range.start > binding.item_range.end || binding.item_range.end > item_count
        {
            return Err(invalid(format!(
                "scene binding range {}..{} is out of bounds for {item_count} items",
                binding.item_range.start, binding.item_range.end
            )));
        }
        if !index_by_id.contains_key(&binding.block_id) {
            return Err(invalid(format!(
                "scene binding references missing block {}",
                binding.block_id
            )));
        }
        for index in binding.item_range.clone() {
            owners[index] = binding.block_id;
            generated[index] = matches!(binding.origin, BindingOrigin::Generated);
            bound[index] = true;
        }
    }
    for (index, item) in scene.items.iter().enumerate() {
        if !bound[index] {
            owners[index] = model.root;
            generated[index] = matches!(item, SceneItem::Rule(_) | SceneItem::Path(_));
        }
    }

    let item_inks: Vec<Option<InkBounds>> = scene
        .items
        .iter()
        .map(|item| scene_item_ink_bounds(item, fonts))
        .collect();
    let item_bounds: Vec<InkBounds> = scene
        .items
        .iter()
        .map(|item| scene_item_bounds(item, fonts))
        .collect();

    let mut block_inks: Vec<Option<InkBounds>> = vec![None; block_count];
    let mut item_ranges: Vec<Option<(usize, usize)>> = vec![None; block_count];
    for (item_index, owner) in owners.iter().enumerate() {
        let mut current = Some(*owner);
        while let Some(block_id) = current {
            if let Some(&block_index) = index_by_id.get(&block_id) {
                if let Some(ink) = item_inks[item_index] {
                    block_inks[block_index] = Some(union_ink(block_inks[block_index], ink));
                }
                item_ranges[block_index] = Some(match item_ranges[block_index] {
                    Some((start, end)) => (start.min(item_index), end.max(item_index + 1)),
                    None => (item_index, item_index + 1),
                });
            }
            current = parent_by_id.get(&block_id).copied().flatten();
        }
    }

    if !index_by_id.contains_key(&model.root) {
        return Err(invalid("model root block is missing"));
    }
    let mut pending_ranges = vec![(model.root, 0usize)];
    while let Some((block_id, parent_start)) = pending_ranges.pop() {
        let Some(&index) = index_by_id.get(&block_id) else {
            continue;
        };
        let range = item_ranges[index].unwrap_or((parent_start, parent_start));
        item_ranges[index] = Some(range);
        for child in &model.blocks[index].children {
            pending_ranges.push((*child, range.0));
        }
    }
    let mut blocks = Vec::with_capacity(block_count);
    for (index, block) in model.blocks.iter().enumerate() {
        let parent = parent_by_id.get(&block.id).copied().flatten();
        let item_range = item_ranges[index]
            .map(|(start, end)| start..end)
            .unwrap_or(0..0);
        let (x, baseline, width, ascent, descent) = match placement_by_id.get(&block.id) {
            Some(placement) => (
                placement.x,
                placement.baseline,
                placement.width,
                placement.ascent,
                placement.descent,
            ),
            None if block.id == model.root => (0.0, 0.0, scene.width, scene.ascent, scene.descent),
            None => (
                0.0,
                0.0,
                block.geometry.width,
                block.geometry.ascent,
                block.geometry.descent,
            ),
        };
        blocks.push(TraceBlock {
            id: block.id,
            parent,
            role: block.role,
            ir_node: block.ir_node,
            source_span: block.source_span,
            item_range,
            group_index: group_by_id.get(&block.id).copied(),
            x,
            baseline,
            width,
            ascent,
            descent,
            ink_bounds: block_inks[index],
        });
    }
    blocks.sort_by_key(|block| block.id);

    let items = if filter.include_items {
        scene
            .items
            .iter()
            .enumerate()
            .map(|(index, _)| TraceItem {
                index,
                block_id: owners[index],
                bounds: item_bounds[index],
                generated: generated[index],
            })
            .collect()
    } else {
        Vec::new()
    };

    let mut text_runs: Vec<TraceTextRun> = scene
        .text_runs
        .iter()
        .map(|run| {
            let block_id = run
                .range
                .clone()
                .next()
                .and_then(|index| owners.get(index).copied())
                .unwrap_or(model.root);
            TraceTextRun {
                block_id,
                item_range: run.range.clone(),
                text: run.text.to_string(),
            }
        })
        .collect();
    text_runs.sort_by_key(|run| (run.item_range.start, run.item_range.end));

    let trace = Trace {
        schema_version: TRACE_SCHEMA_VERSION.to_string(),
        units: "em".to_string(),
        width: scene.width,
        ascent: scene.ascent,
        descent: scene.descent,
        blocks,
        items,
        text_runs,
    };
    trace.validate()?;
    Ok(trace)
}

fn group_indices(
    bindings: &[mathwright_model::ModelSceneGroupBinding],
) -> BTreeMap<BlockId, usize> {
    let mut map: BTreeMap<BlockId, usize> = BTreeMap::new();
    for binding in bindings {
        map.entry(binding.block_id)
            .and_modify(|current| *current = (*current).min(binding.group_index))
            .or_insert(binding.group_index);
    }
    map
}

/// Returns the ink bounds of a scene item in scene `em`, when the item actually paints ink.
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

/// Returns finite bounds for any scene item, falling back to its advance or origin when ink is unknown.
pub(crate) fn scene_item_bounds(item: &SceneItem, fonts: &FontSet) -> InkBounds {
    if let Some(ink) = scene_item_ink_bounds(item, fonts) {
        return ink;
    }
    match item {
        SceneItem::Glyph(glyph) => {
            let advance = fonts
                .metrics(glyph.font, glyph.glyph)
                .map(|metrics| metrics.advance * glyph.size)
                .unwrap_or(0.0)
                .max(0.0);
            InkBounds {
                left: glyph.x,
                right: glyph.x + advance,
                bottom: glyph.y,
                top: glyph.y,
            }
        }
        SceneItem::Rule(_) | SceneItem::Path(_) => InkBounds {
            left: 0.0,
            right: 0.0,
            bottom: 0.0,
            top: 0.0,
        },
    }
}

fn path_ink_bounds(path: &mathwright_scene::PathItem) -> Option<InkBounds> {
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

/// Unions an optional ink rectangle with a new rectangle.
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

fn contains_half_open(left: f64, right: f64, bottom: f64, top: f64, x: f64, y: f64) -> bool {
    x >= left && x < right && y >= bottom && y < top
}

fn block_rect(block: &TraceBlock) -> (f64, f64, f64, f64) {
    (
        block.x,
        block.x + block.width,
        block.baseline - block.descent,
        block.baseline + block.ascent,
    )
}

fn block_depths(trace: &Trace) -> BTreeMap<BlockId, usize> {
    let mut children: BTreeMap<BlockId, Vec<BlockId>> = BTreeMap::new();
    let mut root = None;
    for block in &trace.blocks {
        match block.parent {
            Some(parent) => children.entry(parent).or_default().push(block.id),
            None => {
                if root.is_none() {
                    root = Some(block.id);
                }
            }
        }
    }
    let mut depths = BTreeMap::new();
    let Some(root) = root else {
        return depths;
    };
    let mut stack = vec![(root, 0usize)];
    while let Some((id, depth)) = stack.pop() {
        if depths.insert(id, depth).is_none()
            && let Some(list) = children.get(&id)
        {
            for child in list {
                stack.push((*child, depth + 1));
            }
        }
    }
    depths
}

fn block_parents(trace: &Trace) -> BTreeMap<BlockId, Option<BlockId>> {
    trace
        .blocks
        .iter()
        .map(|block| (block.id, block.parent))
        .collect()
}

fn has_ancestor_in(
    id: BlockId,
    parents: &BTreeMap<BlockId, Option<BlockId>>,
    set: &BTreeSet<BlockId>,
) -> bool {
    let mut current = parents.get(&id).copied().flatten();
    while let Some(parent) = current {
        if set.contains(&parent) {
            return true;
        }
        current = parents.get(&parent).copied().flatten();
    }
    false
}

fn ancestor_set(
    id: BlockId,
    parents: &BTreeMap<BlockId, Option<BlockId>>,
    out: &mut BTreeSet<BlockId>,
) {
    let mut current = parents.get(&id).copied().flatten();
    while let Some(parent) = current {
        if !out.insert(parent) {
            break;
        }
        current = parents.get(&parent).copied().flatten();
    }
}

/// Hit-tests a scene-space point in `em` with half-open `[left, right)` and `[bottom, top)` block and item boxes.
///
/// The deepest containing block wins, with ties resolved by the lowest block id.
/// A point outside every block returns the root block with `hit = false` and `fallback = true`.
pub fn hit_test(trace: &Trace, x: f64, y: f64) -> HitTestResult {
    let root = trace
        .blocks
        .iter()
        .find(|block| block.parent.is_none())
        .or_else(|| trace.blocks.first());
    if !x.is_finite() || !y.is_finite() {
        return miss_result(root);
    }
    let depths = block_depths(trace);
    let mut best: Option<(&TraceBlock, usize)> = None;
    for block in &trace.blocks {
        let (left, right, bottom, top) = block_rect(block);
        if contains_half_open(left, right, bottom, top, x, y) {
            let depth = depths.get(&block.id).copied().unwrap_or(0);
            let replace = match best {
                None => true,
                Some((current, current_depth)) => {
                    depth > current_depth || (depth == current_depth && block.id < current.id)
                }
            };
            if replace {
                best = Some((block, depth));
            }
        }
    }
    let Some((block, _)) = best else {
        return miss_result(root);
    };
    let item = choose_item(trace, block, &depths, x, y);
    let source_span = match item {
        Some(item) => trace
            .blocks
            .iter()
            .find(|candidate| candidate.id == item.block_id)
            .and_then(|owner| owner.source_span)
            .or(block.source_span),
        None => block.source_span,
    };
    HitTestResult {
        block_id: block.id,
        item_index: item.map(|item| item.index),
        source_span,
        hit: true,
        fallback: false,
    }
}

fn miss_result(root: Option<&TraceBlock>) -> HitTestResult {
    match root {
        Some(root) => HitTestResult {
            block_id: root.id,
            item_index: None,
            source_span: root.source_span,
            hit: false,
            fallback: true,
        },
        None => HitTestResult {
            block_id: 0,
            item_index: None,
            source_span: None,
            hit: false,
            fallback: true,
        },
    }
}

fn choose_item<'a>(
    trace: &'a Trace,
    block: &TraceBlock,
    depths: &BTreeMap<BlockId, usize>,
    x: f64,
    y: f64,
) -> Option<&'a TraceItem> {
    let mut best: Option<(&TraceItem, usize, f64)> = None;
    for item in &trace.items {
        if !block.item_range.contains(&item.index) {
            continue;
        }
        let bounds = item.bounds;
        if !contains_half_open(bounds.left, bounds.right, bounds.bottom, bounds.top, x, y) {
            continue;
        }
        let depth = depths.get(&item.block_id).copied().unwrap_or(0);
        let area = (bounds.right - bounds.left) * (bounds.top - bounds.bottom);
        let replace = match best {
            None => true,
            Some((current, current_depth, current_area)) => {
                depth > current_depth
                    || (depth == current_depth
                        && (area < current_area
                            || (area == current_area && item.index < current.index)))
            }
        };
        if replace {
            best = Some((item, depth, area));
        }
    }
    best.map(|(item, _, _)| item)
}

/// Returns deterministic highlight rectangles in scene `em` for a source byte span.
///
/// An empty or reversed span (`start >= end`) yields no rectangles.
/// Blocks with a non-empty intersection are selected; when one or more blocks are fully contained in the span, the maximal fully contained blocks win so parent rectangles include generated geometry.
/// When no block is fully contained, the deepest intersecting blocks win.
pub fn selection_rects(trace: &Trace, span: SourceSpan) -> Vec<SelectionRect> {
    if span.start >= span.end {
        return Vec::new();
    }
    let parents = block_parents(trace);
    let mut intersecting = BTreeSet::new();
    let mut contained = BTreeSet::new();
    for block in &trace.blocks {
        let Some(block_span) = block.source_span else {
            continue;
        };
        if block_span.start >= block_span.end {
            continue;
        }
        if block_span.start < span.end && block_span.end > span.start {
            intersecting.insert(block.id);
            if span.start <= block_span.start && block_span.end <= span.end {
                contained.insert(block.id);
            }
        }
    }
    let selected: Vec<BlockId> = if !contained.is_empty() {
        let span_by_id: BTreeMap<BlockId, Option<SourceSpan>> = trace
            .blocks
            .iter()
            .map(|block| (block.id, block.source_span))
            .collect();
        let mut skip_same_span_parent = BTreeSet::new();
        for block in &trace.blocks {
            if contained.contains(&block.id)
                && let Some(parent) = block.parent
                && contained.contains(&parent)
                && span_by_id.get(&parent).copied().flatten() == block.source_span
            {
                skip_same_span_parent.insert(parent);
            }
        }
        let effective: BTreeSet<BlockId> = contained
            .iter()
            .copied()
            .filter(|id| !skip_same_span_parent.contains(id))
            .collect();
        trace
            .blocks
            .iter()
            .filter(|block| {
                effective.contains(&block.id) && !has_ancestor_in(block.id, &parents, &effective)
            })
            .map(|block| block.id)
            .collect()
    } else {
        let mut ancestors = BTreeSet::new();
        for id in &intersecting {
            ancestor_set(*id, &parents, &mut ancestors);
        }
        trace
            .blocks
            .iter()
            .filter(|block| intersecting.contains(&block.id) && !ancestors.contains(&block.id))
            .map(|block| block.id)
            .collect()
    };
    let mut rects = Vec::with_capacity(selected.len());
    for block in &trace.blocks {
        if selected.contains(&block.id) {
            let (left, right, bottom, top) = block_rect(block);
            rects.push(SelectionRect {
                block_id: block.id,
                left,
                right,
                bottom,
                top,
            });
        }
    }
    rects
}
