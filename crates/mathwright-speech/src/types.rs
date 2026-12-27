//! Public `speech/1` document types and validation.

use std::collections::BTreeSet;
use std::fmt;

use mathwright_contract::SPEECH_SCHEMA_VERSION;
use mathwright_ir::{NodeId, SourceSpan};
use serde::{Deserialize, Serialize};

/// Error returned when a speech document fails validation or JSON conversion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechError {
    message: String,
}

impl SpeechError {
    /// Creates a validation error with a canonical message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Returns the human-readable error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for SpeechError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for SpeechError {}

/// Neutral speech plan document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechDocument {
    /// Schema identifier, always `speech/1`.
    pub schema_version: String,
    /// Root speech node.
    pub root: SpeechNode,
}

impl SpeechDocument {
    /// Creates a speech document with the current schema version.
    pub fn new(root: SpeechNode) -> Self {
        Self {
            schema_version: SPEECH_SCHEMA_VERSION.to_string(),
            root,
        }
    }

    /// Validates schema version, node identifiers, spans and child arity.
    pub fn validate(&self) -> Result<(), SpeechError> {
        if self.schema_version != SPEECH_SCHEMA_VERSION {
            return Err(SpeechError::new(format!(
                "unsupported speech schema version: expected {SPEECH_SCHEMA_VERSION}, got {}",
                self.schema_version
            )));
        }
        let mut ids = BTreeSet::new();
        validate_node(&self.root, &mut ids)
    }

    /// Serializes the document to compact JSON and validates it first.
    pub fn to_json(&self) -> Result<String, SpeechError> {
        self.validate()?;
        serde_json::to_string(self)
            .map_err(|error| SpeechError::new(format!("json encode: {error}")))
    }

    /// Serializes the document to pretty JSON and validates it first.
    pub fn to_json_pretty(&self) -> Result<String, SpeechError> {
        self.validate()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| SpeechError::new(format!("json encode: {error}")))
    }

    /// Deserializes a document from JSON and validates it.
    pub fn from_json(text: &str) -> Result<Self, SpeechError> {
        let document: Self = serde_json::from_str(text)
            .map_err(|error| SpeechError::new(format!("json decode: {error}")))?;
        document.validate()?;
        Ok(document)
    }
}

/// One node in the neutral speech plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechNode {
    /// Original Math IR node id, when the node comes from IR.
    pub node: Option<NodeId>,
    /// Original input span, when available.
    pub span: Option<SourceSpan>,
    /// Semantic speech node kind.
    pub kind: SpeechKind,
    /// Ordered child nodes.
    pub children: Vec<SpeechNode>,
}

impl SpeechNode {
    /// Visits this node and all descendants in preorder.
    pub fn visit<'a>(&'a self, visitor: &mut impl FnMut(&'a SpeechNode)) {
        visitor(self);
        for child in &self.children {
            child.visit(visitor);
        }
    }
}

/// Semantic kind of one speech node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SpeechKind {
    /// Ordered sequence of expressions.
    Sequence,
    /// One lexical token with a semantic role.
    Token {
        /// Speech role of the token.
        role: SpeechRole,
        /// Token text as it appears in Math IR.
        text: String,
    },
    /// Fraction with numerator and denominator children.
    Fraction,
    /// Binomial coefficient with top and bottom children.
    Binomial,
    /// Radical with radicand and optional degree children.
    Radical {
        /// Whether a degree child is present.
        has_degree: bool,
    },
    /// Base with optional subscript and superscript children.
    Scripts {
        /// Whether a subscript child is present.
        has_subscript: bool,
        /// Whether a superscript child is present.
        has_superscript: bool,
    },
    /// Fenced expression with optional visible delimiters.
    Fenced {
        /// Left delimiter glyph, or `None` for an invisible delimiter.
        left: Option<String>,
        /// Right delimiter glyph, or `None` for an invisible delimiter.
        right: Option<String>,
    },
    /// Explicit middle delimiter between fenced segments.
    Middle {
        /// Delimiter glyph, or `None` for an invisible delimiter.
        glyph: Option<String>,
    },
    /// Absolute value expression with one body child.
    AbsoluteValue,
    /// Set-builder expression with head and predicate children.
    SetBuilder,
    /// Grid or environment with row and cell children.
    Grid {
        /// Grid environment kind.
        kind: SpeechGridKind,
        /// Number of rows.
        rows: usize,
        /// Number of columns.
        columns: usize,
    },
    /// One grid row with grid cell children.
    GridRow,
    /// One grid cell with one expression child.
    GridCell,
    /// Accent applied to one base child.
    Accent {
        /// Stable accent name such as `hat` or `overline`.
        name: String,
    },
    /// Overbrace or underbrace with optional annotation child.
    Brace {
        /// Whether the brace is above the body.
        over: bool,
        /// Whether an annotation child is present.
        has_annotation: bool,
    },
    /// Annotation above a base with base and annotation children.
    Over {
        /// Math role of the annotated expression.
        role: String,
    },
    /// Annotation below a base with base and annotation children.
    Under {
        /// Math role of the annotated expression.
        role: String,
    },
    /// Base with named attachments, children are base plus slot values.
    Attach {
        /// Slot names matching children after the base in order.
        slots: Vec<String>,
    },
    /// Stretchy arrow with label children.
    StretchyArrow {
        /// Arrow glyph.
        symbol: String,
        /// Whether a below-label child is present.
        has_below: bool,
    },
    /// Boxed expression with one body child.
    Boxed,
    /// Cancelled or struck expression with one body child.
    Cancelled {
        /// Cancellation stroke kind.
        kind: SpeechCancellationKind,
    },
    /// Visual wrapper with zero or one child.
    Transparent,
    /// Invisible phantom expression with legal content intentionally omitted.
    Elided,
    /// Forward-compatible placeholder for an unknown future construct.
    Fallback {
        /// Original construct name.
        kind: String,
    },
}

/// Semantic role of a speech token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechRole {
    /// Numeric literal.
    Number,
    /// Variable or symbolic identifier.
    Identifier,
    /// Binary or general operator.
    Operator,
    /// Relation symbol.
    Relation,
    /// Named function or operator name.
    Function,
    /// Text run.
    Text,
    /// Delimiter or punctuation fence.
    Delimiter,
    /// Punctuation mark.
    Punctuation,
    /// Large operator such as sum or integral.
    LargeOperator,
}

/// Grid environment kind preserved for speech normalization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SpeechGridKind {
    /// Matrix with optional delimiters.
    Matrix {
        /// Left delimiter glyph, or `None`.
        left: Option<String>,
        /// Right delimiter glyph, or `None`.
        right: Option<String>,
    },
    /// Array environment.
    Array,
    /// Cases environment.
    Cases {
        /// Whether display style is requested.
        display: bool,
    },
    /// Aligned equations.
    Aligned,
    /// Aligned equations with a fixed column pair count.
    AlignedAt {
        /// Number of column pairs.
        columns: usize,
    },
    /// Gathered equations.
    Gathered,
    /// Substack.
    Substack,
}

/// Cancellation stroke kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechCancellationKind {
    /// Single diagonal strike.
    Single,
    /// Reverse single diagonal strike.
    Reverse,
    /// Crossing double strike.
    Cross,
}

fn validate_node(node: &SpeechNode, ids: &mut BTreeSet<NodeId>) -> Result<(), SpeechError> {
    if let Some(span) = node.span
        && span.start > span.end
    {
        return Err(SpeechError::new(format!(
            "speech node span start {} is greater than end {}",
            span.start, span.end
        )));
    }
    if let Some(id) = node.node
        && !ids.insert(id)
    {
        return Err(SpeechError::new(format!("duplicate speech node id {id}")));
    }
    match &node.kind {
        SpeechKind::Sequence => {}
        SpeechKind::Transparent => {
            if node.children.len() > 1 {
                return Err(SpeechError::new(format!(
                    "transparent speech node has {} children, expected at most 1",
                    node.children.len()
                )));
            }
        }
        SpeechKind::Token { .. }
        | SpeechKind::Middle { .. }
        | SpeechKind::Elided
        | SpeechKind::Fallback { .. } => require_children(node, 0)?,
        SpeechKind::Fraction | SpeechKind::Binomial | SpeechKind::SetBuilder => {
            require_children(node, 2)?;
        }
        SpeechKind::Over { .. } | SpeechKind::Under { .. } => require_children(node, 2)?,
        SpeechKind::AbsoluteValue
        | SpeechKind::Accent { .. }
        | SpeechKind::Boxed
        | SpeechKind::Cancelled { .. } => require_children(node, 1)?,
        SpeechKind::Radical { has_degree } => {
            require_children(node, 1 + usize::from(*has_degree))?;
        }
        SpeechKind::Scripts {
            has_subscript,
            has_superscript,
        } => {
            require_children(
                node,
                1 + usize::from(*has_subscript) + usize::from(*has_superscript),
            )?;
        }
        SpeechKind::Brace { has_annotation, .. } => {
            require_children(node, 1 + usize::from(*has_annotation))?;
        }
        SpeechKind::Attach { slots } => {
            require_children(node, 1 + slots.len())?;
        }
        SpeechKind::StretchyArrow { has_below, .. } => {
            require_children(node, 1 + usize::from(*has_below))?;
        }
        SpeechKind::Fenced { .. } => {
            if node.children.is_empty() || node.children.len().is_multiple_of(2) {
                return Err(SpeechError::new(
                    "fenced speech node must contain an odd number of children",
                ));
            }
            for (index, child) in node.children.iter().enumerate() {
                let expected_middle = !index.is_multiple_of(2);
                let is_middle = matches!(child.kind, SpeechKind::Middle { .. });
                if expected_middle != is_middle {
                    return Err(SpeechError::new(
                        "fenced speech node middle delimiters must sit between body segments",
                    ));
                }
            }
        }
        SpeechKind::Grid { rows, .. } => {
            if node.children.len() != *rows {
                return Err(SpeechError::new(format!(
                    "grid speech node has {} children, expected {} rows",
                    node.children.len(),
                    rows
                )));
            }
            for child in &node.children {
                if !matches!(child.kind, SpeechKind::GridRow) {
                    return Err(SpeechError::new(
                        "grid speech node children must be grid_row nodes",
                    ));
                }
            }
        }
        SpeechKind::GridRow => {
            for child in &node.children {
                if !matches!(child.kind, SpeechKind::GridCell) {
                    return Err(SpeechError::new(
                        "grid_row speech node children must be grid_cell nodes",
                    ));
                }
            }
        }
        SpeechKind::GridCell => {
            require_children(node, 1)?;
        }
    }
    for child in &node.children {
        validate_node(child, ids)?;
    }
    Ok(())
}

fn require_children(node: &SpeechNode, expected: usize) -> Result<(), SpeechError> {
    if node.children.len() != expected {
        return Err(SpeechError::new(format!(
            "speech node has {} children, expected {expected}",
            node.children.len()
        )));
    }
    Ok(())
}
