//! Public inspection and measurement results over canonical Math IR.

use std::collections::BTreeMap;

use mathwright_font::{FontSet, MathStyle};
use mathwright_input::Loss;
use mathwright_ir::{Diagnostic, IrNode, MathIrDocument, MathVariant, NodeKind};
use mathwright_model::{
    CoverageEntry, CoverageRequest, FONT_METRICS_SCHEMA_VERSION, FontMetricsEntry,
    FontMetricsReport, InkBounds, VirtualModel,
};
use serde::{Deserialize, Serialize};

/// Schema identifier for em and pixel measurements.
pub const MEASUREMENTS_SCHEMA_VERSION: &str = "measurements/1";

/// Combined inspection result for one expression.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Inspection {
    /// Canonical Math IR document.
    pub document: MathIrDocument,
    /// Public virtual model with block geometry.
    pub model: VirtualModel,
    /// Font metrics and requested coverage.
    pub font_metrics: FontMetricsReport,
    /// Diagnostics produced by parsing, IR, font and layout stages.
    pub diagnostics: Vec<Diagnostic>,
    /// Explicit frontend loss report.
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
    /// Layout version.
    pub layout_version: u32,
    /// Deterministic layout and font fingerprint.
    pub layout_fingerprint: String,
}

impl Measurements {
    /// Serializes the measurements as pretty JSON.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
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
        let mut math_constants = BTreeMap::new();
        if let Some(constants) = fonts.math_constants(id) {
            for (constant, value) in constants {
                math_constants.insert(format!("{constant:?}"), value);
            }
        }
        let (variant_count, assembly_count) = fonts.variant_counts(id);
        let coverage = requests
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
            .collect();
        entries.push(FontMetricsEntry {
            name: name.to_string(),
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
