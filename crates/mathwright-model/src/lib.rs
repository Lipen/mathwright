//! Public virtual model and font metrics contracts for Mathwright.
//!
//! The virtual model describes layout blocks and their geometry in `em` without exposing
//! glyph ids, pixels or the internal Scene. Font metrics report public font capabilities and
//! coverage independently of rendering backends.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::collections::BTreeMap;

use mathwright_ir::{Diagnostic, IrError, MathVariant, NodeId, SourceSpan};
use serde::{Deserialize, Serialize};

/// Current schema version of the virtual model.
pub const MODEL_SCHEMA_VERSION: &str = "math-model/1";

/// Current schema version of the font metrics report.
pub const FONT_METRICS_SCHEMA_VERSION: &str = "font-metrics/1";

/// Stable identifier of a block inside one virtual model.
pub type BlockId = u32;

/// Ink bounds relative to a block origin in `em`, y axis pointing up.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct InkBounds {
    /// Left edge.
    pub left: f64,
    /// Right edge.
    pub right: f64,
    /// Bottom edge.
    pub bottom: f64,
    /// Top edge.
    pub top: f64,
}

impl InkBounds {
    /// Returns the ink width.
    pub fn width(self) -> f64 {
        self.right - self.left
    }

    /// Returns the ink height.
    pub fn height(self) -> f64 {
        self.top - self.bottom
    }
}

/// Geometry of a layout block in `em`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    /// Advance width.
    pub width: f64,
    /// Height above baseline.
    pub ascent: f64,
    /// Depth below baseline.
    pub descent: f64,
    /// Total height (`ascent + descent`).
    pub height: f64,
    /// Optional ink bounds.
    pub ink_bounds: Option<InkBounds>,
}

/// Overall bounds of a virtual model.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelBounds {
    /// Total width.
    pub width: f64,
    /// Height above baseline.
    pub ascent: f64,
    /// Depth below baseline.
    pub descent: f64,
    /// Total height.
    pub height: f64,
}

/// Semantic role of a virtual-model block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockRole {
    /// Root expression row.
    Row,
    /// Atomic symbol, number, operator or text.
    Atom,
    /// Fraction block.
    Fraction,
    /// Script block.
    Script,
    /// Radical block.
    Radical,
    /// Delimiter or fence.
    Delimiter,
    /// Accent or decoration.
    Accent,
    /// Grid, matrix or environment.
    Grid,
    /// Text run.
    Text,
    /// Explicit space.
    Space,
    /// Geometric container such as frame or phantom.
    Container,
}

/// One block in the virtual model tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelBlock {
    /// Block identifier.
    pub id: BlockId,
    /// Corresponding Math IR node, when known.
    pub ir_node: Option<NodeId>,
    /// Semantic role.
    pub role: BlockRole,
    /// Block geometry in `em`.
    pub geometry: Geometry,
    /// Baseline offset relative to the block origin.
    pub baseline: f64,
    /// Direct children identifiers.
    pub children: Vec<BlockId>,
    /// Source span associated with this block.
    pub source_span: Option<SourceSpan>,
}

/// Source-map entry in the virtual model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSourceSpan {
    /// Block identifier.
    pub block_id: BlockId,
    /// Math IR node identifier.
    pub ir_node: Option<NodeId>,
    /// Source range in the original input.
    pub span: SourceSpan,
}

/// Public virtual model of a laid-out expression.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VirtualModel {
    /// Schema version.
    pub schema_version: String,
    /// Root block identifier.
    pub root: BlockId,
    /// Overall bounds.
    pub bounds: ModelBounds,
    /// Baseline offset.
    pub baseline: f64,
    /// Flat block arena with tree links.
    pub blocks: Vec<ModelBlock>,
    /// Source-map entries for blocks.
    pub source_spans: Vec<ModelSourceSpan>,
    /// Layout diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Deterministic layout and font fingerprint.
    pub layout_fingerprint: String,
}

impl VirtualModel {
    /// Returns the root block.
    pub fn root_block(&self) -> Option<&ModelBlock> {
        self.blocks.iter().find(|block| block.id == self.root)
    }

    /// Validates schema version, block links and geometry invariants.
    pub fn validate(&self) -> Result<(), IrError> {
        if self.schema_version != MODEL_SCHEMA_VERSION {
            return Err(IrError::new(format!(
                "unsupported virtual model schema version: {}",
                self.schema_version
            )));
        }
        if self.blocks.is_empty() {
            return Err(IrError::new("virtual model has no blocks"));
        }
        let mut ids = std::collections::BTreeSet::new();
        for block in &self.blocks {
            if !ids.insert(block.id) {
                return Err(IrError::new(format!("duplicate block id {}", block.id)));
            }
            validate_geometry(block)?;
        }
        if !ids.contains(&self.root) {
            return Err(IrError::new(format!(
                "root block {} does not exist",
                self.root
            )));
        }
        for block in &self.blocks {
            for child in &block.children {
                if !ids.contains(child) {
                    return Err(IrError::new(format!(
                        "block {} references missing child {}",
                        block.id, child
                    )));
                }
            }
            if let Some(span) = block.source_span
                && span.start > span.end
            {
                return Err(IrError::new("block source span is reversed"));
            }
        }
        let mut visited = std::collections::BTreeSet::new();
        let mut stack = vec![self.root];
        while let Some(id) = stack.pop() {
            if !visited.insert(id) {
                return Err(IrError::new(format!(
                    "virtual model contains a cycle or shared child at block {id}"
                )));
            }
            if let Some(block) = self.blocks.iter().find(|block| block.id == id) {
                stack.extend(block.children.iter().copied());
            }
        }
        if visited.len() != self.blocks.len() {
            return Err(IrError::new("virtual model contains unreachable blocks"));
        }
        for entry in &self.source_spans {
            if !ids.contains(&entry.block_id) {
                return Err(IrError::new(format!(
                    "source map references missing block {}",
                    entry.block_id
                )));
            }
            if entry.span.start > entry.span.end {
                return Err(IrError::new("model source span is reversed"));
            }
        }
        validate_bounds(self.bounds)?;
        if !(self.baseline.is_finite()) {
            return Err(IrError::new("model baseline is not finite"));
        }
        Ok(())
    }

    /// Serializes the model as pretty JSON after validation.
    pub fn to_json_pretty(&self) -> Result<String, IrError> {
        self.validate()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| IrError::new(format!("json encode: {error}")))
    }

    /// Deserializes and validates a model from JSON.
    pub fn from_json(text: &str) -> Result<Self, IrError> {
        let model: Self = serde_json::from_str(text)
            .map_err(|error| IrError::new(format!("json decode: {error}")))?;
        model.validate()?;
        Ok(model)
    }
}

fn validate_geometry(block: &ModelBlock) -> Result<(), IrError> {
    let geometry = block.geometry;
    for (name, value) in [
        ("width", geometry.width),
        ("ascent", geometry.ascent),
        ("descent", geometry.descent),
        ("height", geometry.height),
        ("baseline", block.baseline),
    ] {
        if !value.is_finite() {
            return Err(IrError::new(format!(
                "block {} {name} is not finite",
                block.id
            )));
        }
    }
    if geometry.width < 0.0
        || geometry.ascent < 0.0
        || geometry.descent < 0.0
        || geometry.height < 0.0
    {
        return Err(IrError::new(format!(
            "block {} has negative dimensions",
            block.id
        )));
    }
    if let Some(ink) = geometry.ink_bounds {
        for value in [ink.left, ink.right, ink.bottom, ink.top] {
            if !value.is_finite() {
                return Err(IrError::new(format!(
                    "block {} ink bounds are not finite",
                    block.id
                )));
            }
        }
    }
    Ok(())
}

fn validate_bounds(bounds: ModelBounds) -> Result<(), IrError> {
    if [bounds.width, bounds.ascent, bounds.descent, bounds.height]
        .iter()
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(IrError::new("model bounds are invalid"));
    }
    Ok(())
}

/// Coverage request for one character and alphabet variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CoverageRequest {
    /// Requested character.
    pub ch: char,
    /// Requested alphabet variant.
    pub variant: MathVariant,
}

/// Coverage result for one requested character and variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageEntry {
    /// Requested character.
    pub ch: char,
    /// Requested alphabet variant.
    pub variant: MathVariant,
    /// Whether the font covers the request.
    pub covered: bool,
    /// Resolved glyph id, when covered.
    pub glyph: Option<u32>,
}

/// Public metrics report for one registered font.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FontMetricsEntry {
    /// Registered font name.
    pub name: String,
    /// Deterministic font fingerprint as lowercase hex.
    pub fingerprint: String,
    /// Units per em.
    pub units_per_em: f64,
    /// Font glyph count.
    pub glyph_count: u32,
    /// Number of Unicode code points in the font cmap.
    pub code_point_count: usize,
    /// Number of `MATH` glyph size variants known to the font.
    pub variant_count: u64,
    /// Number of `MATH` glyph assemblies known to the font.
    pub assembly_count: u64,
    /// Public `MATH` constants keyed by stable constant name, in `em` or percent.
    pub math_constants: BTreeMap<String, f64>,
    /// Coverage results for requested symbols.
    pub coverage: Vec<CoverageEntry>,
}

/// Public metrics report for the registered font set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FontMetricsReport {
    /// Schema version.
    pub schema_version: String,
    /// Default math font name.
    pub default_math_font: Option<String>,
    /// Default text font name.
    pub default_text_font: Option<String>,
    /// Registered fonts in registration order.
    pub fonts: Vec<FontMetricsEntry>,
}

impl FontMetricsReport {
    /// Returns the font entry by registered name.
    pub fn font(&self, name: &str) -> Option<&FontMetricsEntry> {
        self.fonts.iter().find(|font| font.name == name)
    }

    /// Validates report schema and finite values.
    pub fn validate(&self) -> Result<(), IrError> {
        if self.schema_version != FONT_METRICS_SCHEMA_VERSION {
            return Err(IrError::new(format!(
                "unsupported font metrics schema version: {}",
                self.schema_version
            )));
        }
        for font in &self.fonts {
            if font.name.is_empty() {
                return Err(IrError::new("font metrics entry has an empty name"));
            }
            if !(font.units_per_em.is_finite() && font.units_per_em > 0.0) {
                return Err(IrError::new(format!(
                    "font {} has invalid units per em",
                    font.name
                )));
            }
            if font.math_constants.values().any(|value| !value.is_finite()) {
                return Err(IrError::new(format!(
                    "font {} has non-finite math constants",
                    font.name
                )));
            }
        }
        Ok(())
    }

    /// Serializes the report as pretty JSON after validation.
    pub fn to_json_pretty(&self) -> Result<String, IrError> {
        self.validate()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| IrError::new(format!("json encode: {error}")))
    }
}
