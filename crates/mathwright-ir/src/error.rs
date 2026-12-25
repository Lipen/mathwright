//! Canonical structured error contract shared by every Mathwright layer.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::diagnostic::{Diagnostic, DiagnosticSeverity, DiagnosticStage};
use crate::node::SourceSpan;

/// Stable coarse category of a Mathwright error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// Invalid host argument or boundary value.
    InvalidArgument,
    /// Input syntax error.
    Parse,
    /// Unsupported input command or environment.
    Unsupported,
    /// Missing math glyph in the registered font.
    MissingGlyph,
    /// Font loading or table error.
    Font,
    /// Resource limit exceeded.
    ResourceLimit,
    /// Scene validation or serialization error.
    Scene,
    /// Backend rendering error.
    Render,
    /// Internal invariant violation or panic.
    Internal,
    /// Math IR validation or conversion error.
    Ir,
    /// Input frontend error with a specific machine code.
    Frontend,
    /// Host filesystem or environment error.
    Io,
}

impl ErrorKind {
    /// Returns the stable machine-readable category name.
    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorKind::InvalidArgument => "invalid_argument",
            ErrorKind::Parse => "parse",
            ErrorKind::Unsupported => "unsupported",
            ErrorKind::MissingGlyph => "missing_glyph",
            ErrorKind::Font => "font",
            ErrorKind::ResourceLimit => "resource_limit",
            ErrorKind::Scene => "scene",
            ErrorKind::Render => "render",
            ErrorKind::Internal => "internal",
            ErrorKind::Ir => "ir",
            ErrorKind::Frontend => "frontend",
            ErrorKind::Io => "io",
        }
    }

    /// Returns the stable numeric status code shared with host adapters.
    pub const fn status_code(self) -> u32 {
        match self {
            ErrorKind::InvalidArgument => 1,
            ErrorKind::Parse => 2,
            ErrorKind::Unsupported => 3,
            ErrorKind::MissingGlyph => 4,
            ErrorKind::Font => 5,
            ErrorKind::ResourceLimit => 6,
            ErrorKind::Scene => 7,
            ErrorKind::Render => 8,
            ErrorKind::Internal => 9,
            ErrorKind::Ir => 10,
            ErrorKind::Frontend => 11,
            ErrorKind::Io => 12,
        }
    }

    /// Maps a numeric status code back to the shared error category.
    pub const fn from_status_code(code: u32) -> Option<Self> {
        match code {
            1 => Some(ErrorKind::InvalidArgument),
            2 => Some(ErrorKind::Parse),
            3 => Some(ErrorKind::Unsupported),
            4 => Some(ErrorKind::MissingGlyph),
            5 => Some(ErrorKind::Font),
            6 => Some(ErrorKind::ResourceLimit),
            7 => Some(ErrorKind::Scene),
            8 => Some(ErrorKind::Render),
            9 => Some(ErrorKind::Internal),
            10 => Some(ErrorKind::Ir),
            11 => Some(ErrorKind::Frontend),
            12 => Some(ErrorKind::Io),
            _ => None,
        }
    }
}

/// Resource limit details decoded from an error payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ErrorLimit<'a> {
    /// Limit name such as `input_bytes`.
    pub name: &'a str,
    /// Configured limit value.
    pub limit: Option<u64>,
    /// Observed value that exceeded the limit.
    pub actual: Option<u64>,
}

/// Missing glyph details decoded from an error payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ErrorGlyph<'a> {
    /// Font identifier.
    pub font: Option<u32>,
    /// Unicode code point.
    pub code_point: Option<u32>,
    /// Raw glyph identifier.
    pub glyph_id: Option<u32>,
    /// Named glyph or font resource.
    pub name: Option<&'a str>,
    /// Layout or font context.
    pub context: Option<&'a str>,
}

/// Canonical structured error descriptor across core and host surfaces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ErrorInfo {
    /// Coarse error category.
    pub kind: ErrorKind,
    /// Stable specific machine-readable error code.
    pub code: String,
    /// Processing stage that produced the error.
    pub stage: DiagnosticStage,
    /// Concise human-readable error message.
    pub message: String,
    /// Source span in bytes when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span: Option<SourceSpan>,
    /// One-based source line when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// One-based source column in characters when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
    /// Input format identifier when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Structured path or JSON pointer when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Kind-specific structured details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,
}

impl ErrorInfo {
    /// Creates an error descriptor with its category name as the specific code.
    pub fn new(kind: ErrorKind, stage: DiagnosticStage, message: impl Into<String>) -> Self {
        Self {
            kind,
            code: kind.as_str().to_string(),
            stage,
            message: message.into(),
            span: None,
            line: None,
            column: None,
            format: None,
            path: None,
            details: None,
        }
    }

    /// Creates a host-level invalid argument error.
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::InvalidArgument, DiagnosticStage::Host, message)
    }

    /// Creates a host-level filesystem or environment error.
    pub fn io(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Io, DiagnosticStage::Host, message)
    }

    /// Returns the numeric status code shared with host adapters.
    pub const fn status_code(&self) -> u32 {
        self.kind.status_code()
    }

    /// Returns the byte start of the source span or `-1` when absent.
    pub fn span_start(&self) -> i64 {
        self.span
            .map(|span| i64::try_from(span.start).unwrap_or(i64::MAX))
            .unwrap_or(-1)
    }

    /// Returns the byte end of the source span or `-1` when absent.
    pub fn span_end(&self) -> i64 {
        self.span
            .map(|span| i64::try_from(span.end).unwrap_or(i64::MAX))
            .unwrap_or(-1)
    }

    /// Reads one string field from the details object.
    pub fn detail_str(&self, key: &str) -> Option<&str> {
        self.details
            .as_ref()
            .and_then(|details| details.get(key))
            .and_then(Value::as_str)
    }

    /// Reads one unsigned integer field from the details object.
    pub fn detail_u64(&self, key: &str) -> Option<u64> {
        self.details
            .as_ref()
            .and_then(|details| details.get(key))
            .and_then(Value::as_u64)
    }

    /// Returns the unsupported command name when present in details.
    pub fn command(&self) -> Option<&str> {
        self.detail_str("command")
    }

    /// Returns resource limit details when present.
    pub fn limit(&self) -> Option<ErrorLimit<'_>> {
        let name = self.detail_str("limit_name")?;
        Some(ErrorLimit {
            name,
            limit: self.detail_u64("limit"),
            actual: self.detail_u64("actual"),
        })
    }

    /// Returns missing glyph details when present.
    pub fn glyph(&self) -> Option<ErrorGlyph<'_>> {
        let details = self.details.as_ref()?.as_object()?;
        if !details.contains_key("glyph_font")
            && !details.contains_key("glyph_code_point")
            && !details.contains_key("glyph_id")
            && !details.contains_key("glyph_name")
        {
            return None;
        }
        Some(ErrorGlyph {
            font: self
                .detail_u64("glyph_font")
                .and_then(|value| u32::try_from(value).ok()),
            code_point: self
                .detail_u64("glyph_code_point")
                .and_then(|value| u32::try_from(value).ok()),
            glyph_id: self
                .detail_u64("glyph_id")
                .and_then(|value| u32::try_from(value).ok()),
            name: self.detail_str("glyph_name"),
            context: self.detail_str("context"),
        })
    }

    /// Converts this descriptor into the shared agent diagnostic contract.
    pub fn to_diagnostic(&self) -> Diagnostic {
        Diagnostic {
            code: self.code.clone(),
            stage: self.stage,
            severity: DiagnosticSeverity::Error,
            message: self.message.clone(),
            span: self.span,
            line: self.line,
            column: self.column,
            format: self.format.clone(),
            path: self.path.clone(),
            details: self.details.clone(),
        }
    }
}
