//! Diagnostic and source-map contract for Math IR.

use serde::{Deserialize, Serialize};

use crate::node::{NodeId, SourceSpan};

/// Schema identifier for the shared diagnostic payload.
pub use mathwright_contract::DIAGNOSTIC_SCHEMA_VERSION;

/// Processing stage that produced a diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticStage {
    /// Input format parsing.
    Input,
    /// Math IR validation or conversion.
    Ir,
    /// Font loading and font metrics.
    Font,
    /// Layout computation.
    Layout,
    /// Internal scene assembly or validation.
    Scene,
    /// Output rendering.
    Render,
    /// Host adapter or platform boundary.
    Host,
}

impl DiagnosticStage {
    /// Stable machine-readable stage name.
    pub fn as_str(self) -> &'static str {
        match self {
            DiagnosticStage::Input => "input",
            DiagnosticStage::Ir => "ir",
            DiagnosticStage::Font => "font",
            DiagnosticStage::Layout => "layout",
            DiagnosticStage::Scene => "scene",
            DiagnosticStage::Render => "render",
            DiagnosticStage::Host => "host",
        }
    }
}

/// Severity of a diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    /// Recoverable issue or explicit loss.
    Warning,
    /// Informational note.
    Info,
    /// Operation failure.
    Error,
}

impl DiagnosticSeverity {
    /// Stable machine-readable severity name.
    pub fn as_str(self) -> &'static str {
        match self {
            DiagnosticSeverity::Warning => "warning",
            DiagnosticSeverity::Info => "info",
            DiagnosticSeverity::Error => "error",
        }
    }
}

/// Structured diagnostic shared by all Mathwright layers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diagnostic {
    /// Stable error or warning code.
    pub code: String,
    /// Processing stage that produced the diagnostic.
    pub stage: DiagnosticStage,
    /// Diagnostic severity.
    pub severity: DiagnosticSeverity,
    /// Human-readable message.
    pub message: String,
    /// Source span in UTF-8 bytes, when available.
    pub span: Option<SourceSpan>,
    /// One-based source line when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// One-based source column in Unicode scalar values when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
    /// Input format identifier, when known.
    pub input_format: Option<String>,
    /// Optional structured details.
    pub details: Option<serde_json::Value>,
    /// Unsupported command name when the diagnostic is about a command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Resource limit name when the diagnostic describes a limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_name: Option<String>,
    /// Configured limit value when the diagnostic describes a limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// Observed value when the diagnostic describes a limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actual: Option<u64>,
    /// Font identifier when the diagnostic describes a missing glyph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph_font: Option<u32>,
    /// Unicode code point when the diagnostic describes a missing glyph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph_code_point: Option<u32>,
    /// Glyph identifier when the diagnostic describes a missing glyph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph_id: Option<u32>,
    /// Named glyph or resource when the diagnostic describes a missing glyph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph_name: Option<String>,
    /// Layout or font context when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
}

impl Diagnostic {
    /// Creates a warning with a stable code and message.
    pub fn warning(
        code: impl Into<String>,
        stage: DiagnosticStage,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            stage,
            severity: DiagnosticSeverity::Warning,
            message: message.into(),
            span: None,
            line: None,
            column: None,
            input_format: None,
            details: None,
            command: None,
            limit_name: None,
            limit: None,
            actual: None,
            glyph_font: None,
            glyph_code_point: None,
            glyph_id: None,
            glyph_name: None,
            context: None,
        }
    }

    /// Creates an error with a stable code and message.
    pub fn error(
        code: impl Into<String>,
        stage: DiagnosticStage,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            stage,
            severity: DiagnosticSeverity::Error,
            message: message.into(),
            span: None,
            line: None,
            column: None,
            input_format: None,
            details: None,
            command: None,
            limit_name: None,
            limit: None,
            actual: None,
            glyph_font: None,
            glyph_code_point: None,
            glyph_id: None,
            glyph_name: None,
            context: None,
        }
    }

    /// Sets the source span and optional line and column.
    pub fn with_location(
        mut self,
        span: SourceSpan,
        line: Option<u32>,
        column: Option<u32>,
    ) -> Self {
        self.span = Some(span);
        self.line = line;
        self.column = column;
        self
    }

    /// Sets the source span.
    pub fn with_span(mut self, span: SourceSpan) -> Self {
        self.span = Some(span);
        self
    }

    /// Sets the input format.
    pub fn with_input_format(mut self, input_format: impl Into<String>) -> Self {
        self.input_format = Some(input_format.into());
        self
    }

    /// Sets structured details.
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    /// Returns the byte offset when a span is present.
    pub fn offset(&self) -> Option<usize> {
        self.span.map(|span| span.start)
    }
}

/// Source-map entry linking a node to an input span.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceMapEntry {
    /// Node identifier.
    pub node_id: NodeId,
    /// Range in the original input.
    pub span: SourceSpan,
    /// Input format identifier.
    pub input_format: Option<String>,
}

/// Error returned by Math IR validation or serialization helpers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IrError {
    message: String,
}

impl IrError {
    /// Creates an IR error with the given message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for IrError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for IrError {}
