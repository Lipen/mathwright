//! Structured input errors shared by all frontends.

use std::fmt;

use mathwright_ir::{Diagnostic, DiagnosticStage, ErrorInfo, ErrorKind, SourceSpan};
use serde::{Deserialize, Serialize};

use crate::contract::InputFormat;
use crate::limits::InputLimitKind;

/// Error returned by a frontend parse.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputError {
    /// Stable machine-readable error code.
    pub code: String,
    /// Human-readable message without a duplicated stage prefix.
    pub message: String,
    /// Source span, when available.
    pub span: Option<SourceSpan>,
    /// JSON Pointer or element path for structured inputs, when available.
    pub path: Option<String>,
    /// Input format that produced the error.
    pub format: Option<InputFormat>,
    /// Structured details such as a command name or limit value.
    pub details: Option<serde_json::Value>,
}

impl InputError {
    /// Creates an input error with a stable code.
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            span: None,
            path: None,
            format: None,
            details: None,
        }
    }

    /// Creates an input error at a byte offset.
    pub fn at(
        code: impl Into<String>,
        message: impl Into<String>,
        offset: usize,
        source: &str,
    ) -> Self {
        let clamped = offset.min(source.len());
        Self::new(code, message).with_span(SourceSpan {
            start: clamped,
            end: clamped,
        })
    }

    /// Creates the TeX-compatible parse error.
    pub fn parse(message: impl Into<String>, offset: usize, source: &str) -> Self {
        Self::at("parse", message, offset, source)
    }

    /// Creates an unsupported-command error carrying the command name.
    pub fn unsupported(command: impl Into<String>, offset: usize) -> Self {
        let command = command.into();
        Self::new("unsupported", format!("unsupported command: \\{command}"))
            .with_span(SourceSpan {
                start: offset,
                end: offset,
            })
            .with_details(serde_json::json!({ "command": command }))
    }

    /// Creates a resource-limit error with the default actual value equal to the limit.
    pub fn limit(kind: InputLimitKind, limit: u64) -> Self {
        Self::limit_actual(kind, limit, limit)
    }

    /// Creates a resource-limit error with the observed value.
    pub fn limit_actual(kind: InputLimitKind, limit: u64, actual: u64) -> Self {
        Self::new(
            "resource_limit",
            format!(
                "resource limit exceeded: {} (limit {limit}, actual {actual})",
                kind.as_str()
            ),
        )
        .with_details(serde_json::json!({
            "limit_name": kind.as_str(),
            "limit": limit,
            "actual": actual,
        }))
    }

    /// Attaches a source span.
    pub fn with_span(mut self, span: SourceSpan) -> Self {
        self.span = Some(span);
        self
    }

    /// Attaches a structured path.
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Attaches the source format.
    pub fn with_format(mut self, format: InputFormat) -> Self {
        self.format = Some(format);
        self
    }

    /// Attaches structured details.
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    /// Returns the byte offset of the error start, when a span is present.
    pub fn offset(&self) -> Option<usize> {
        self.span.map(|span| span.start)
    }

    /// Converts this error into the canonical structured descriptor.
    pub fn info(&self) -> ErrorInfo {
        let kind = match self.code.as_str() {
            "parse" => ErrorKind::Parse,
            "unsupported" => ErrorKind::Unsupported,
            "resource_limit" => ErrorKind::ResourceLimit,
            _ => ErrorKind::Frontend,
        };
        let detail_str = |key: &str| {
            self.details
                .as_ref()
                .and_then(|details| details.get(key))
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        };
        let detail_u64 = |key: &str| {
            self.details
                .as_ref()
                .and_then(|details| details.get(key))
                .and_then(serde_json::Value::as_u64)
        };
        let mut info = ErrorInfo::new(kind, DiagnosticStage::Input, self.message.clone());
        info.code = self.code.clone();
        info.span = self.span;
        info.format = self.format.map(|format| format.as_str().to_string());
        info.path = self.path.clone();
        let mut extra = self.details.clone();
        if let Some(serde_json::Value::Object(map)) = &mut extra {
            for key in ["command", "limit_name", "limit", "actual"] {
                map.remove(key);
            }
            if map.is_empty() {
                extra = None;
            }
        }
        info.details = extra;
        if kind == ErrorKind::Unsupported {
            info.command = detail_str("command");
        }
        if kind == ErrorKind::ResourceLimit {
            info.limit_name = detail_str("limit_name");
            info.limit = detail_u64("limit");
            info.actual = detail_u64("actual");
        }
        info
    }

    /// Converts this error into the shared diagnostic contract.
    pub fn to_diagnostic(&self) -> Diagnostic {
        self.info().to_diagnostic()
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InputError {}
