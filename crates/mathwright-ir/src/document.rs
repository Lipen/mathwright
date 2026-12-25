//! Canonical Math IR document, JSON serialization and validation.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::diagnostic::{Diagnostic, IrError, SourceMapEntry};
use crate::node::{
    AccentSpec, DelimiterSize, Extensions, GridKind, IrNode, NodeId, NodeKind, SourceSpan,
    StrikeKind,
};

/// Current schema version of the canonical Math IR.
pub use mathwright_contract::MATH_IR_SCHEMA_VERSION;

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
        let mut spans = BTreeMap::new();
        validate_node(&self.expression, &mut ids, &mut spans)?;
        for entry in &self.source_map {
            if !ids.contains(&entry.node_id) {
                return Err(IrError::new(format!(
                    "source map references unknown node {}",
                    entry.node_id
                )));
            }
            validate_span(entry.span)?;
            if let Some(expected) = spans.get(&entry.node_id)
                && *expected != entry.span
            {
                return Err(IrError::new(format!(
                    "source map span for node {} does not match node span",
                    entry.node_id
                )));
            }
        }
        for (node_id, span) in &spans {
            if !self
                .source_map
                .iter()
                .any(|entry| entry.node_id == *node_id && entry.span == *span)
            {
                return Err(IrError::new(format!(
                    "source map is missing an entry for node {node_id}"
                )));
            }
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

/// Returns true when a source span has non-reversed bounds.
pub(crate) fn span_is_valid(span: SourceSpan) -> bool {
    span.start <= span.end
}

/// Validates one span.
pub fn validate_span(span: SourceSpan) -> Result<(), IrError> {
    if !span_is_valid(span) {
        return Err(IrError::new(format!(
            "source span start {} is greater than end {}",
            span.start, span.end
        )));
    }
    Ok(())
}

fn validate_node(
    node: &IrNode,
    ids: &mut BTreeSet<NodeId>,
    spans: &mut BTreeMap<NodeId, SourceSpan>,
) -> Result<(), IrError> {
    if !ids.insert(node.id) {
        return Err(IrError::new(format!("duplicate node id {}", node.id)));
    }
    if let Some(span) = node.span {
        validate_span(span)?;
        spans.insert(node.id, span);
    }
    validate_presentation(node)?;
    validate_kind(&node.kind)?;
    let mut error = None;
    node.visit_children(&mut |child| {
        if error.is_none()
            && let Err(found) = validate_node(child, ids, spans)
        {
            error = Some(found);
        }
    });
    if let Some(error) = error {
        return Err(error);
    }
    Ok(())
}

fn validate_presentation(node: &IrNode) -> Result<(), IrError> {
    let hints = &node.presentation;
    if let Some(size) = hints.size {
        if !(size.is_finite() && size > 0.0) {
            return Err(IrError::new(
                "presentation size must be finite and positive",
            ));
        }
        if hints.horizontal.unwrap_or(false) && size > 8.0 {
            return Err(IrError::new("horizontal stretch scale must be at most 8"));
        }
    }
    if let Some(thickness) = hints.thickness
        && !(thickness.is_finite() && thickness >= 0.0)
    {
        return Err(IrError::new(
            "fraction thickness must be finite and non-negative",
        ));
    }
    if let Some(scale) = hints.delimiter_size {
        match scale {
            DelimiterSize::Auto => {}
            DelimiterSize::Fixed(scale) | DelimiterSize::Relative(scale) => {
                if !(scale.is_finite() && scale > 0.0 && scale <= 8.0) {
                    return Err(IrError::new(
                        "fenced delimiter scale must be finite and in (0, 8]",
                    ));
                }
            }
        }
    }
    if let Some(scale) = hints.accent_scale
        && !(scale.is_finite() && scale > 0.0 && scale <= 8.0)
    {
        return Err(IrError::new("accent scale must be finite and in (0, 8]"));
    }
    for (name, gap) in [("row", hints.row_gap), ("column", hints.column_gap)] {
        if let Some(gap) = gap
            && !(gap.is_finite() && (0.0..=64.0).contains(&gap))
        {
            return Err(IrError::new(format!(
                "{name} gap must be finite and in [0, 64] em"
            )));
        }
    }
    if hints.reverse.unwrap_or(false)
        && !matches!(
            node.kind,
            NodeKind::Grid {
                kind: GridKind::Cases { .. },
                ..
            }
        )
    {
        return Err(IrError::new("grid reverse is only supported for cases"));
    }
    if let NodeKind::Strike { kind, .. } = &node.kind
        && *kind != StrikeKind::Single
        && (hints.inverted.unwrap_or(false) || hints.cross.unwrap_or(false))
    {
        return Err(IrError::new(
            "strike kind conflicts with inverted or cross options",
        ));
    }
    if let Some(percent) = hints.length_percent
        && !(percent.is_finite() && percent >= 0.0)
    {
        return Err(IrError::new(
            "strike length percentage must be finite and non-negative",
        ));
    }
    if let Some(em) = hints.length_em
        && !(em.is_finite() && em >= 0.0)
    {
        return Err(IrError::new(
            "strike length in em must be finite and non-negative",
        ));
    }
    if let Some(angle) = hints.angle
        && !(angle.is_finite() && angle.abs() <= 360.0)
    {
        return Err(IrError::new(
            "strike angle must be finite and within 360 degrees",
        ));
    }
    if let Some(width) = hints.stroke_width
        && !(width.is_finite() && width > 0.0 && width <= 4.0)
    {
        return Err(IrError::new(
            "strike stroke width must be finite and in (0, 4]",
        ));
    }
    Ok(())
}

fn validate_kind(kind: &NodeKind) -> Result<(), IrError> {
    match kind {
        NodeKind::Accent { accent, .. } => {
            if let AccentSpec::Dots { count } = accent
                && !(1..=3).contains(count)
            {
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
        NodeKind::Grid {
            kind,
            rows,
            augment,
            ..
        } => {
            if let Some(boundary) = augment {
                let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
                if *boundary == 0 || *boundary as usize > columns {
                    return Err(IrError::new("augmentation boundary must be in 1..=columns"));
                }
            }
            if matches!(kind, GridKind::AlignedAt { columns: 0 }) {
                return Err(IrError::new("alignedat columns must be positive"));
            }
            if rows.len() > 4096 {
                return Err(IrError::new("grid has too many rows"));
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
        NodeKind::Attach {
            top: None,
            bottom: None,
            top_left: None,
            bottom_left: None,
            top_right: None,
            bottom_right: None,
            ..
        } => {
            return Err(IrError::new("attach requires at least one attachment"));
        }
        NodeKind::Attach { .. } => {}
        _ => {}
    }
    Ok(())
}

impl MathIrDocument {
    /// Returns a JSON Schema description of the document envelope, node
    /// presentation hints and node-kind vocabulary.
    pub fn json_schema() -> serde_json::Value {
        use serde_json::{Map, Value, json};

        let kind_names: Vec<Value> = [
            "row",
            "identifier",
            "number",
            "operator",
            "fraction",
            "radical",
            "scripts",
            "large_operator",
            "operator_name",
            "fenced",
            "delimiter",
            "accent",
            "brace",
            "text",
            "style",
            "size_mode",
            "space",
            "grid",
            "over",
            "under",
            "frame",
            "strike",
            "phantom",
            "smash",
            "lap",
            "stretchy_arrow",
            "color",
            "attach",
            "middle",
            "role_override",
            "group",
        ]
        .into_iter()
        .map(Value::from)
        .collect();

        let nullable_number = json!({ "type": ["number", "null"] });
        let nullable_bool = json!({ "type": ["boolean", "null"] });
        let nullable_string = json!({ "type": ["string", "null"] });

        let mut text_style = Map::new();
        text_style.insert("type".into(), json!("object"));
        text_style.insert("additionalProperties".into(), json!(false));
        let mut text_style_props = Map::new();
        for field in ["bold", "italic", "mono"] {
            text_style_props.insert(field.into(), json!({ "type": "boolean" }));
        }
        text_style.insert("properties".into(), Value::Object(text_style_props));

        let delimiter_size = json!({
            "oneOf": [
                { "const": "auto" },
                {
                    "type": "object",
                    "required": ["fixed"],
                    "additionalProperties": false,
                    "properties": { "fixed": { "type": "number" } }
                },
                {
                    "type": "object",
                    "required": ["relative"],
                    "additionalProperties": false,
                    "properties": { "relative": { "type": "number" } }
                }
            ]
        });

        let mut presentation_props = Map::new();
        presentation_props.insert("display".into(), nullable_bool.clone());
        presentation_props.insert(
            "script_level".into(),
            json!({ "type": ["integer", "null"], "minimum": 0, "maximum": 2 }),
        );
        presentation_props.insert("color".into(), json!({ "type": ["object", "null"] }));
        presentation_props.insert("size".into(), nullable_number.clone());
        presentation_props.insert("stretch".into(), nullable_bool.clone());
        presentation_props.insert(
            "limits".into(),
            json!({ "type": ["string", "null"], "enum": ["auto", "forced", "suppressed", null] }),
        );
        presentation_props.insert("bar".into(), nullable_bool.clone());
        presentation_props.insert(
            "align".into(),
            json!({ "type": ["string", "null"], "enum": ["left", "center", "right", null] }),
        );
        presentation_props.insert("variant".into(), nullable_string);
        presentation_props.insert("cramped".into(), nullable_bool.clone());
        presentation_props.insert("thickness".into(), nullable_number.clone());
        presentation_props.insert(
            "delimiter_size".into(),
            json!({ "anyOf": [{ "$ref": "#/$defs/delimiter_size" }, { "type": "null" }] }),
        );
        presentation_props.insert("horizontal".into(), nullable_bool.clone());
        presentation_props.insert("accent_scale".into(), nullable_number.clone());
        presentation_props.insert(
            "text_style".into(),
            json!({ "anyOf": [{ "$ref": "#/$defs/text_style" }, { "type": "null" }] }),
        );
        presentation_props.insert("row_gap".into(), nullable_number.clone());
        presentation_props.insert("column_gap".into(), nullable_number.clone());
        presentation_props.insert("reverse".into(), nullable_bool.clone());
        presentation_props.insert("length_percent".into(), nullable_number.clone());
        presentation_props.insert("length_em".into(), nullable_number.clone());
        presentation_props.insert("inverted".into(), nullable_bool.clone());
        presentation_props.insert("cross".into(), nullable_bool.clone());
        presentation_props.insert("angle".into(), nullable_number.clone());
        presentation_props.insert("stroke_width".into(), nullable_number);
        presentation_props.insert("stroke_color".into(), json!({ "type": ["object", "null"] }));
        let presentation = json!({
            "type": "object",
            "additionalProperties": false,
            "properties": Value::Object(presentation_props)
        });

        let node = json!({
            "type": "object",
            "required": ["id", "kind"],
            "additionalProperties": false,
            "properties": {
                "id": { "type": "integer", "minimum": 0 },
                "kind": {
                    "type": "object",
                    "required": ["type"],
                    "properties": { "type": { "enum": kind_names } }
                },
                "presentation": { "$ref": "#/$defs/presentation" },
                "span": {
                    "type": ["object", "null"],
                    "required": ["start", "end"],
                    "additionalProperties": false,
                    "properties": {
                        "start": { "type": "integer", "minimum": 0 },
                        "end": { "type": "integer", "minimum": 0 }
                    }
                },
                "extensions": { "type": "object" }
            }
        });

        let mut defs = Map::new();
        defs.insert("node".into(), node);
        defs.insert("presentation".into(), presentation);
        defs.insert("text_style".into(), Value::Object(text_style));
        defs.insert("delimiter_size".into(), delimiter_size);

        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "title": "Mathwright Math IR",
            "type": "object",
            "required": ["schema_version", "expression"],
            "properties": {
                "schema_version": { "const": MATH_IR_SCHEMA_VERSION },
                "expression": { "type": "object", "$ref": "#/$defs/node" },
                "source_map": { "type": "array" },
                "diagnostics": { "type": "array" },
                "metadata": { "type": "object" },
                "extensions": { "type": "object" }
            },
            "$defs": Value::Object(defs)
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
