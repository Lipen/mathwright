//! Public inspection and measurement results over canonical Math IR.

use std::collections::{BTreeMap, VecDeque};

use mathwright_font::{FontRole, FontSet, MathStyle, MathwrightError};
use mathwright_input::Loss;
use mathwright_ir::{Diagnostic, IrNode, MathIrDocument, MathVariant, NodeKind};
use mathwright_model::{
    CoverageEntry, CoverageRequest, FONT_METRICS_SCHEMA_VERSION, FONTS_SCHEMA_VERSION,
    FontDescription, FontMetricsEntry, FontMetricsReport, FontReportRole, FontsReport, InkBounds,
    VirtualModel,
};
use serde::{Deserialize, Serialize};

/// Schema identifier for em and pixel measurements.
pub use mathwright_contract::MEASUREMENTS_SCHEMA_VERSION;

/// Schema identifier for inspection responses.
pub use mathwright_contract::INSPECTION_SCHEMA_VERSION;

/// Combined inspection result for one expression.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Inspection {
    /// Inspection schema version.
    pub schema_version: String,
    /// Canonical Math IR document.
    pub document: MathIrDocument,
    /// Public virtual model with block geometry.
    pub model: VirtualModel,
    /// Font metrics and requested coverage.
    pub font_metrics: FontMetricsReport,
    /// Diagnostics produced by parsing, IR, font and layout stages.
    pub diagnostics: Vec<Diagnostic>,
    /// Explicit frontend loss report.
    #[serde(skip_serializing)]
    pub losses: Vec<Loss>,
}

impl Inspection {
    /// Serializes the inspection result as pretty JSON.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Inline layout measurements for an expression.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measurements {
    /// Measurements schema version.
    pub schema_version: String,
    /// Unit of all measurement fields in this payload.
    pub units: String,
    /// Advance width in `em`.
    pub width: f64,
    /// Height above baseline in `em`.
    pub ascent: f64,
    /// Depth below baseline in `em`.
    pub descent: f64,
    /// Total height in `em`.
    pub height: f64,
    /// Baseline offset in `em`.
    pub baseline: f64,
    /// Optional ink bounds.
    pub ink_bounds: Option<InkBounds>,
    /// Deterministic layout and font fingerprint.
    pub layout_fingerprint: String,
}

impl Measurements {
    /// Serializes the measurements as pretty JSON.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Pixel-scaled measurements with explicit `px` units.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PixelMeasurements {
    /// Measurements schema version.
    pub schema_version: String,
    /// Unit of this payload, always `px`.
    pub units: String,
    /// Pixel scale used for conversion.
    pub px_per_em: f64,
    /// Advance width in pixels.
    pub width: f64,
    /// Height above baseline in pixels.
    pub ascent: f64,
    /// Depth below baseline in pixels.
    pub descent: f64,
    /// Total height in pixels.
    pub height: f64,
    /// Baseline offset in pixels.
    pub baseline: f64,
    /// Optional ink bounds in pixels.
    pub ink_bounds: Option<InkBounds>,
    /// Deterministic layout and font fingerprint.
    pub layout_fingerprint: String,
}

/// Scales em measurements into explicit pixel measurements.
pub fn scale_measurements(
    measurements: &Measurements,
    px_per_em: f64,
) -> Result<PixelMeasurements, MathwrightError> {
    if !(px_per_em.is_finite() && px_per_em > 0.0) {
        return Err(MathwrightError::render(format!(
            "px_per_em must be finite and positive, got {px_per_em}"
        )));
    }
    let scale = |value: f64| value * px_per_em;
    let ink_bounds = measurements.ink_bounds.map(|ink| InkBounds {
        left: scale(ink.left),
        right: scale(ink.right),
        bottom: scale(ink.bottom),
        top: scale(ink.top),
    });
    Ok(PixelMeasurements {
        schema_version: MEASUREMENTS_SCHEMA_VERSION.to_string(),
        units: "px".to_string(),
        px_per_em,
        width: scale(measurements.width),
        ascent: scale(measurements.ascent),
        descent: scale(measurements.descent),
        height: scale(measurements.height),
        baseline: scale(measurements.baseline),
        ink_bounds,
        layout_fingerprint: measurements.layout_fingerprint.clone(),
    })
}

/// Filtering and pagination options for inspection output without an agent envelope.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InspectionFilter {
    /// Selected sections; empty means all sections.
    pub sections: Vec<String>,
    /// Maximum virtual-model tree depth from the root.
    pub depth: Option<usize>,
    /// Maximum number of entries retained in each list.
    pub limit: Option<usize>,
    /// Number of entries skipped from the start of each list.
    pub offset: usize,
}

/// Valid inspection section names in stable output order.
pub const INSPECTION_SECTIONS: [&str; 4] = ["document", "model", "font_metrics", "diagnostics"];

/// Applies section, depth and list pagination filters to one inspection result.
pub fn filter_inspection(
    inspection: &Inspection,
    filter: &InspectionFilter,
) -> Result<serde_json::Value, String> {
    for section in &filter.sections {
        if !INSPECTION_SECTIONS.contains(&section.as_str()) {
            return Err(format!(
                "unknown inspection section {section:?}, expected one of {}",
                INSPECTION_SECTIONS.join(", ")
            ));
        }
    }
    let mut full = serde_json::to_value(inspection)
        .map_err(|error| format!("inspection serialization failed: {error}"))?;
    let object = full
        .as_object_mut()
        .ok_or_else(|| "inspection serialization is not an object".to_string())?;
    if !filter.sections.is_empty() {
        let mut filtered = serde_json::Map::new();
        for section in INSPECTION_SECTIONS {
            if filter.sections.iter().any(|item| item == section)
                && let Some(value) = object.get(section).cloned()
            {
                filtered.insert(section.to_string(), value);
            }
        }
        full = serde_json::Value::Object(filtered);
    }
    let mut truncated = false;
    if let Some(depth) = filter.depth {
        truncated |= prune_model_depth(&mut full, depth);
    }
    if filter.limit.is_some() || filter.offset > 0 {
        truncated |= paginate_lists(&mut full, filter.offset, filter.limit);
    }
    if let Some(object) = full.as_object_mut()
        && (filter.depth.is_some() || filter.limit.is_some() || filter.offset > 0)
    {
        object.insert(
            "pagination".to_string(),
            serde_json::json!({
                "offset": filter.offset,
                "limit": filter.limit,
                "depth": filter.depth,
                "truncated": truncated,
            }),
        );
    }
    Ok(full)
}

fn prune_model_depth(value: &mut serde_json::Value, max_depth: usize) -> bool {
    let Some(blocks) = value
        .get("model")
        .and_then(|model| model.get("blocks"))
        .and_then(serde_json::Value::as_array)
    else {
        return false;
    };
    let mut children: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    let mut root = None;
    for block in blocks {
        let Some(id) = block.get("id").and_then(serde_json::Value::as_u64) else {
            continue;
        };
        let kids = block
            .get("children")
            .and_then(serde_json::Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(serde_json::Value::as_u64)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        children.insert(id, kids);
    }
    if let Some(id) = value
        .get("model")
        .and_then(|model| model.get("root"))
        .and_then(serde_json::Value::as_u64)
    {
        root = Some(id);
    }
    let Some(root) = root else {
        return false;
    };
    let mut queue = VecDeque::from([(root, 0usize)]);
    let mut kept = BTreeMap::new();
    while let Some((id, depth)) = queue.pop_front() {
        if depth > max_depth || kept.contains_key(&id) {
            continue;
        }
        kept.insert(id, depth);
        if depth < max_depth {
            for child in children.get(&id).into_iter().flatten() {
                queue.push_back((*child, depth + 1));
            }
        }
    }
    let mut truncated = kept.len() < blocks.len();
    if let Some(model) = value
        .get_mut("model")
        .and_then(serde_json::Value::as_object_mut)
    {
        if let Some(array) = model
            .get_mut("blocks")
            .and_then(serde_json::Value::as_array_mut)
        {
            let before = array.len();
            array.retain(|block| {
                block
                    .get("id")
                    .and_then(serde_json::Value::as_u64)
                    .is_some_and(|id| kept.contains_key(&id))
            });
            truncated |= before != array.len();
            for block in array {
                if let Some(kids) = block
                    .get_mut("children")
                    .and_then(serde_json::Value::as_array_mut)
                {
                    kids.retain(|child| child.as_u64().is_some_and(|id| kept.contains_key(&id)));
                }
            }
        }
        if let Some(spans) = model
            .get_mut("source_spans")
            .and_then(serde_json::Value::as_array_mut)
        {
            let before = spans.len();
            spans.retain(|entry| {
                entry
                    .get("block_id")
                    .and_then(serde_json::Value::as_u64)
                    .is_some_and(|id| kept.contains_key(&id))
            });
            truncated |= before != spans.len();
        }
        for key in ["scene_bindings", "scene_group_bindings"] {
            if let Some(array) = model.get_mut(key).and_then(serde_json::Value::as_array_mut) {
                let before = array.len();
                array.retain(|entry| {
                    entry
                        .get("block_id")
                        .and_then(serde_json::Value::as_u64)
                        .is_some_and(|id| kept.contains_key(&id))
                });
                truncated |= before != array.len();
            }
        }
    }
    truncated
}

fn paginate_lists(value: &mut serde_json::Value, offset: usize, limit: Option<usize>) -> bool {
    let mut truncated = false;
    let Some(object) = value.as_object_mut() else {
        return false;
    };
    if let Some(array) = object
        .get_mut("diagnostics")
        .and_then(serde_json::Value::as_array_mut)
    {
        truncated |= slice_array(array, offset, limit);
    }
    if let Some(document) = object
        .get_mut("document")
        .and_then(serde_json::Value::as_object_mut)
    {
        for key in ["source_map", "diagnostics"] {
            if let Some(array) = document
                .get_mut(key)
                .and_then(serde_json::Value::as_array_mut)
            {
                truncated |= slice_array(array, offset, limit);
            }
        }
    }
    if let Some(model) = object
        .get_mut("model")
        .and_then(serde_json::Value::as_object_mut)
    {
        for key in [
            "blocks",
            "source_spans",
            "scene_bindings",
            "scene_group_bindings",
            "diagnostics",
        ] {
            if let Some(array) = model.get_mut(key).and_then(serde_json::Value::as_array_mut) {
                truncated |= slice_array(array, offset, limit);
            }
        }
    }
    if let Some(fonts) = object
        .get_mut("font_metrics")
        .and_then(|report| report.get_mut("fonts"))
        .and_then(serde_json::Value::as_array_mut)
    {
        truncated |= slice_array(fonts, offset, limit);
        for font in fonts {
            if let Some(coverage) = font
                .get_mut("coverage")
                .and_then(serde_json::Value::as_array_mut)
            {
                truncated |= slice_array(coverage, offset, limit);
            }
        }
    }
    truncated
}

fn slice_array(array: &mut Vec<serde_json::Value>, offset: usize, limit: Option<usize>) -> bool {
    let total = array.len();
    let start = offset.min(total);
    let end = limit
        .map(|limit| start.saturating_add(limit).min(total))
        .unwrap_or(total);
    if start != 0 || end != total {
        *array = array[start..end].to_vec();
        true
    } else {
        false
    }
}

/// Builds a public font metrics report from font-layer primitives.
pub fn build_font_metrics_report(
    fonts: &FontSet,
    requests: &[CoverageRequest],
) -> FontMetricsReport {
    let mut entries = Vec::with_capacity(fonts.len());
    for id in 0..fonts.len() as u32 {
        let Some(name) = fonts.name(id) else {
            continue;
        };
        let Some(units_per_em) = fonts.units_per_em(id) else {
            continue;
        };
        let Some(glyph_count) = fonts.glyph_count(id) else {
            continue;
        };
        let role = match fonts.font_role(id) {
            Some(FontRole::Math) => FontReportRole::Math,
            Some(FontRole::Text) => FontReportRole::Text,
            None => continue,
        };
        let is_math = role == FontReportRole::Math;
        let math_constants = if is_math {
            let mut constants = BTreeMap::new();
            if let Some(values) = fonts.math_constants(id) {
                for (constant, value) in values {
                    constants.insert(format!("{constant:?}"), value);
                }
            }
            Some(constants)
        } else {
            None
        };
        let (variant_count, assembly_count) = if is_math {
            let (variants, assemblies) = fonts.variant_counts(id);
            (Some(variants), Some(assemblies))
        } else {
            (None, None)
        };
        let coverage = if is_math {
            requests
                .iter()
                .map(|request| {
                    let glyph = fonts
                        .glyph_in_font(id, request.ch, MathStyle::from_variant(request.variant))
                        .map(|resolved| resolved.glyph);
                    CoverageEntry {
                        ch: request.ch,
                        variant: request.variant,
                        covered: glyph.is_some(),
                        glyph,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        entries.push(FontMetricsEntry {
            name: name.to_string(),
            role,
            has_math_table: fonts.has_math_table(id).unwrap_or(false),
            fingerprint: format!("{:016x}", fonts.font_fingerprint(id).unwrap_or(0)),
            units_per_em,
            glyph_count,
            code_point_count: fonts.code_point_count(id),
            variant_count,
            assembly_count,
            math_constants,
            coverage,
        });
    }
    FontMetricsReport {
        schema_version: FONT_METRICS_SCHEMA_VERSION.to_string(),
        default_math_font: fonts
            .default_math_id()
            .and_then(|id| fonts.name(id))
            .map(str::to_string),
        default_text_font: fonts
            .default_text_font_id()
            .and_then(|id| fonts.name(id))
            .map(str::to_string),
        fonts: entries,
    }
}

/// Builds the compact `fonts/1` introspection report for a font set.
pub fn build_fonts_report(fonts: &FontSet) -> FontsReport {
    let chain = fonts.text_font_chain();
    let fallbacks = fonts.text_font_fallbacks().to_vec();
    let mut entries = Vec::with_capacity(fonts.len());
    for id in 0..fonts.len() as u32 {
        let Some(name) = fonts.name(id) else {
            continue;
        };
        let Some(role) = fonts.font_role(id).map(|role| match role {
            FontRole::Math => FontReportRole::Math,
            FontRole::Text => FontReportRole::Text,
        }) else {
            continue;
        };
        let position = if role == FontReportRole::Text {
            chain.iter().position(|candidate| *candidate == id)
        } else {
            None
        };
        entries.push(FontDescription {
            id,
            name: name.to_string(),
            role,
            fingerprint: format!("{:016x}", fonts.font_fingerprint(id).unwrap_or(0)),
            units_per_em: fonts.units_per_em(id).unwrap_or(0.0).round() as u64,
            glyph_count: fonts.glyph_count(id).unwrap_or(0),
            has_math_table: fonts.has_math_table(id).unwrap_or(false),
            code_point_count: fonts.code_point_count(id) as u64,
            in_text_fallback_chain: position.is_some(),
            fallback_position: position.and_then(|position| u32::try_from(position).ok()),
        });
    }
    FontsReport {
        schema_version: FONTS_SCHEMA_VERSION.to_string(),
        default_math_font_id: fonts.default_math_id(),
        default_text_font_id: fonts.default_text_font_id(),
        text_font_fallbacks: fallbacks,
        fonts: entries,
    }
}

/// Collects font coverage requests from characters and variants used by an IR document.
pub fn collect_coverage_requests(document: &MathIrDocument) -> Vec<CoverageRequest> {
    let mut requests = Vec::new();
    document.expression.visit(&mut |node| match &node.kind {
        NodeKind::Identifier { text, variant, .. } | NodeKind::Number { text, variant, .. } => {
            for ch in text.chars() {
                requests.push(CoverageRequest {
                    ch,
                    variant: *variant,
                });
            }
        }
        NodeKind::Operator {
            symbol, variant, ..
        } => {
            for ch in symbol.chars() {
                requests.push(CoverageRequest {
                    ch,
                    variant: *variant,
                });
            }
        }
        NodeKind::LargeOperator { symbol, .. } => {
            requests.push(CoverageRequest {
                ch: *symbol,
                variant: MathVariant::Normal,
            });
        }
        NodeKind::OperatorName { name, .. } => {
            for ch in name.chars() {
                requests.push(CoverageRequest {
                    ch,
                    variant: MathVariant::Normal,
                });
            }
        }
        _ => {}
    });
    requests.sort_by(|left, right| {
        left.ch
            .cmp(&right.ch)
            .then_with(|| format!("{:?}", left.variant).cmp(&format!("{:?}", right.variant)))
    });
    requests.dedup();
    requests
}

/// Returns the first coverage request for an IR node, used by internal diagnostics.
pub fn first_request(node: &IrNode) -> Option<CoverageRequest> {
    let mut found = None;
    node.visit(&mut |candidate| {
        if found.is_some() {
            return;
        }
        found = match &candidate.kind {
            NodeKind::Identifier { text, variant, .. } | NodeKind::Number { text, variant, .. } => {
                text.chars().next().map(|ch| CoverageRequest {
                    ch,
                    variant: *variant,
                })
            }
            NodeKind::Operator {
                symbol, variant, ..
            } => symbol.chars().next().map(|ch| CoverageRequest {
                ch,
                variant: *variant,
            }),
            _ => None,
        };
    });
    found
}
