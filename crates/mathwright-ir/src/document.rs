//! Canonical Math IR document, JSON serialization and validation.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::diagnostic::{Diagnostic, IrError, SourceMapEntry};
use crate::node::{Extensions, GridKind, IrNode, NodeId, NodeKind, SourceSpan};

/// Current schema version of the canonical Math IR.
pub const MATH_IR_SCHEMA_VERSION: &str = "math-ir/1";

/// Neutral document metadata.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    /// Input format identifier, when the document came from a frontend.
    pub input_format: Option<String>,
    /// Whether the document was parsed in display style.
    pub display: bool,
}

/// Canonical Math IR document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MathIrDocument {
    /// Schema version identifier.
    pub schema_version: String,
    /// Root expression node.
    pub expression: IrNode,
    /// Source-map entries.
    pub source_map: Vec<SourceMapEntry>,
    /// Non-fatal or recoverable diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Neutral metadata.
    pub metadata: Metadata,
    /// Document-level extensions.
    pub extensions: Extensions,
}

impl MathIrDocument {
    /// Creates a document with the current schema version.
    pub fn new(expression: IrNode) -> Self {
        Self {
            schema_version: MATH_IR_SCHEMA_VERSION.to_string(),
            expression,
            source_map: Vec::new(),
            diagnostics: Vec::new(),
            metadata: Metadata::default(),
            extensions: Extensions::new(),
        }
    }

    /// Sets the input format metadata.
    pub fn with_input_format(mut self, input_format: impl Into<String>) -> Self {
        let format = input_format.into();
        self.metadata.input_format = Some(format);
        self
    }

    /// Sets the display-style metadata.
    pub fn with_display(mut self, display: bool) -> Self {
        self.metadata.display = display;
        self
    }

    /// Adds a source-map entry.
    pub fn with_source_map_entry(mut self, entry: SourceMapEntry) -> Self {
        self.source_map.push(entry);
        self
    }

    /// Validates schema version, identifiers, spans and numeric invariants.
    pub fn validate(&self) -> Result<(), IrError> {
        if self.schema_version != MATH_IR_SCHEMA_VERSION {
            return Err(IrError::new(format!(
                "unsupported Math IR schema version: expected {MATH_IR_SCHEMA_VERSION}, got {}",
                self.schema_version
            )));
        }
        let mut ids = BTreeSet::new();
        validate_node(&self.expression, &mut ids)?;
        for entry in &self.source_map {
            if !ids.contains(&entry.node_id) {
                return Err(IrError::new(format!(
                    "source map references unknown node {}",
                    entry.node_id
                )));
            }
            validate_span(entry.span)?;
        }
        for diagnostic in &self.diagnostics {
            if let Some(span) = diagnostic.span {
                validate_span(span)?;
            }
        }
        Ok(())
    }

    /// Serializes the document to compact JSON and validates it first.
    pub fn to_json(&self) -> Result<String, IrError> {
        self.validate()?;
        serde_json::to_string(self).map_err(|error| IrError::new(format!("json encode: {error}")))
    }

    /// Serializes the document to pretty JSON and validates it first.
    pub fn to_json_pretty(&self) -> Result<String, IrError> {
        self.validate()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| IrError::new(format!("json encode: {error}")))
    }

    /// Deserializes a document from JSON and validates it.
    pub fn from_json(text: &str) -> Result<Self, IrError> {
        let document: Self = serde_json::from_str(text)
            .map_err(|error| IrError::new(format!("json decode: {error}")))?;
        document.validate()?;
        Ok(document)
    }
}

/// Validates one span.
pub fn validate_span(span: SourceSpan) -> Result<(), IrError> {
    if span.start > span.end {
        return Err(IrError::new(format!(
            "source span start {} is greater than end {}",
            span.start, span.end
        )));
    }
    Ok(())
}

fn validate_node(node: &IrNode, ids: &mut BTreeSet<NodeId>) -> Result<(), IrError> {
    if !ids.insert(node.id) {
        return Err(IrError::new(format!("duplicate node id {}", node.id)));
    }
    if let Some(span) = node.span {
        validate_span(span)?;
    }
    if let Some(size) = node.presentation.size
        && !(size.is_finite() && size > 0.0)
    {
        return Err(IrError::new(
            "presentation size must be finite and positive",
        ));
    }
    validate_kind(&node.kind)?;
    let mut error = None;
    node.visit_children(&mut |child| {
        if error.is_none()
            && let Err(found) = validate_node(child, ids)
        {
            error = Some(found);
        }
    });
    if let Some(error) = error {
        return Err(error);
    }
    Ok(())
}

fn validate_kind(kind: &NodeKind) -> Result<(), IrError> {
    match kind {
        NodeKind::Fraction { thickness, .. } => {
            if let Some(value) = thickness
                && !(value.is_finite() && *value >= 0.0)
            {
                return Err(IrError::new(
                    "fraction thickness must be finite and non-negative",
                ));
            }
        }
        NodeKind::Delimiter { scale, .. } => {
            if !(scale.is_finite() && *scale > 0.0) {
                return Err(IrError::new("delimiter scale must be finite and positive"));
            }
        }
        NodeKind::Space { em } => {
            if !em.is_finite() {
                return Err(IrError::new("space width must be finite"));
            }
        }
        NodeKind::SizeMode { script_level, .. } => {
            if *script_level > 2 {
                return Err(IrError::new("script level must be in 0..=2"));
            }
        }
        NodeKind::Accent {
            accent: crate::node::AccentSpec::Dots { count },
            ..
        } => {
            if !(1..=3).contains(count) {
                return Err(IrError::new("accent dot count must be in 1..=3"));
            }
        }
        NodeKind::Frame { padding, .. } => {
            if let Some(value) = padding
                && !(value.is_finite() && *value >= 0.0)
            {
                return Err(IrError::new(
                    "frame padding must be finite and non-negative",
                ));
            }
        }
        NodeKind::Grid { kind, rows, .. } => {
            if matches!(kind, GridKind::AlignedAt { columns: 0 }) {
                return Err(IrError::new("alignedat columns must be positive"));
            }
            if rows.len() > 4096 {
                return Err(IrError::new("grid has too many rows"));
            }
        }
        _ => {}
    }
    Ok(())
}

impl MathIrDocument {
    /// Returns a minimal JSON Schema description of the document envelope.
    pub fn json_schema() -> serde_json::Value {
        serde_json::json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "title": "Mathwright Math IR",
            "type": "object",
            "required": ["schema_version", "expression"],
            "properties": {
                "schema_version": { "const": MATH_IR_SCHEMA_VERSION },
                "expression": { "type": "object" },
                "source_map": { "type": "array" },
                "diagnostics": { "type": "array" },
                "metadata": { "type": "object" },
                "extensions": { "type": "object" }
            }
        })
    }
}

impl Default for MathIrDocument {
    fn default() -> Self {
        Self::new(IrNode::new(
            0,
            NodeKind::Row {
                children: Vec::new(),
            },
        ))
    }
}
