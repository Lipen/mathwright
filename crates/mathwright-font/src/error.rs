//! Error and diagnostic model shared by all Mathwright crates.
//!
//! The enum lives in `mathwright-font` (the lowest crate that needs it) so that the font layer can return the same error type as layout and FFI.
//! `mathwright-core` re-exports it.

use std::fmt;

pub use mathwright_ir::{Diagnostic, ErrorGlyph, ErrorInfo, ErrorKind, ErrorLimit};
use mathwright_ir::{DiagnosticStage, SourceIndex, SourceSpan};
use mathwright_scene::{FontId, SceneError};

fn source_location(source: &str, offset: usize) -> (u32, u32) {
    let clamped = offset.min(source.len());
    let mut safe = clamped;
    while safe > 0 && !source.is_char_boundary(safe) {
        safe -= 1;
    }
    SourceIndex::new(source)
        .location(safe)
        .map(|location| {
            (
                u32::try_from(location.line).unwrap_or(u32::MAX),
                u32::try_from(location.column).unwrap_or(u32::MAX),
            )
        })
        .unwrap_or((1, 1))
}

/// Reference to a glyph that could not be resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlyphRef {
    /// A character that had no glyph in the font.
    Char(char),
    /// A raw glyph id.
    Glyph(u32),
    /// A named entity (command or font resource).
    Name(String),
}

impl fmt::Display for GlyphRef {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GlyphRef::Char(ch) => write!(formatter, "U+{:04X} '{}'", *ch as u32, ch),
            GlyphRef::Glyph(id) => write!(formatter, "glyph #{id}"),
            GlyphRef::Name(name) => write!(formatter, "{name}"),
        }
    }
}

/// Category of an exceeded resource limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LimitKind {
    /// Input source length in bytes.
    InputBytes,
    /// Total Scene items.
    SceneItems,
    /// Parser recursion depth.
    RecursionDepth,
    /// Glyph assembly extenders.
    AssemblyExtenders,
    /// Raster dimension in pixels.
    Dimension,
    /// Raster pixel count.
    Pixels,
    /// Font size in pixels.
    FontSize,
    /// Total Math IR nodes.
    Nodes,
    /// Maximum IR tree depth.
    Depth,
    /// Maximum source-map entries.
    SourceMapEntries,
    /// Maximum registered fonts.
    Fonts,
    /// Maximum total font bytes.
    FontBytes,
    /// Maximum grid rows.
    GridRows,
    /// Maximum grid columns.
    GridColumns,
    /// Maximum output bytes.
    OutputBytes,
}

impl LimitKind {
    /// Returns the stable machine-readable name used in FFI messages.
    pub fn as_str(self) -> &'static str {
        match self {
            LimitKind::InputBytes => "input_bytes",
            LimitKind::SceneItems => "scene_items",
            LimitKind::RecursionDepth => "recursion_depth",
            LimitKind::AssemblyExtenders => "assembly_extenders",
            LimitKind::Dimension => "dimension",
            LimitKind::Pixels => "pixels",
            LimitKind::FontSize => "font_size",
            LimitKind::Nodes => "nodes",
            LimitKind::Depth => "depth",
            LimitKind::SourceMapEntries => "source_map_entries",
            LimitKind::Fonts => "fonts",
            LimitKind::FontBytes => "font_bytes",
            LimitKind::GridRows => "grid_rows",
            LimitKind::GridColumns => "grid_columns",
            LimitKind::OutputBytes => "output_bytes",
        }
    }
}

/// Unified error type for Mathwright.
#[derive(Clone, Debug, PartialEq)]
pub enum MathwrightError {
    /// Invalid host or API argument.
    InvalidArgument {
        /// Description of the invalid argument.
        message: String,
    },
    /// TeX syntax error at a byte offset.
    Parse {
        /// Human-readable message with a stable prefix.
        message: String,
        /// Byte offset into the original input.
        offset: usize,
        /// 1-based line (lazily computed for display).
        line: u32,
        /// 1-based column in characters (lazily computed for display).
        col: u32,
    },
    /// Syntactically valid TeX that names an unsupported command.
    Unsupported {
        /// Command name without the backslash.
        command: String,
        /// Byte offset of the backslash.
        offset: usize,
        /// One-based source line when available.
        line: Option<u32>,
        /// One-based source column in Unicode scalar values when available.
        column: Option<u32>,
    },
    /// A math-mode glyph is missing from the registered font.
    MissingGlyph {
        /// Font in which the glyph was looked up.
        font: FontId,
        /// What was missing.
        what: GlyphRef,
        /// Layout context (for example `"script base"`).
        context: String,
    },
    /// Font loading or table error.
    Font {
        /// Description of the problem.
        message: String,
    },
    /// A resource limit was exceeded.
    ResourceLimit {
        /// Which limit.
        kind: LimitKind,
        /// Configured limit value.
        limit: u64,
        /// Observed value that exceeded the limit.
        actual: u64,
    },
    /// Input frontend error with a stable format-specific code.
    Frontend {
        /// Stable machine-readable error code.
        code: String,
        /// Human-readable message.
        message: Box<str>,
        /// Source span in bytes, when available.
        span: Option<SourceSpan>,
        /// JSON Pointer or element path, when available.
        path: Option<Box<str>>,
        /// Input format identifier, when available.
        format: Option<Box<str>>,
        /// Structured frontend details such as tokens, constructs or node paths.
        details: Option<Box<serde_json::Value>>,
        /// One-based source line, or zero when unavailable.
        line: u32,
        /// One-based source column in Unicode scalar values, or zero when unavailable.
        column: u32,
    },
    /// Math IR validation or conversion error.
    Ir {
        /// Description of the problem.
        message: String,
    },
    /// Scene serialization or validation error.
    Scene {
        /// Description of the problem.
        message: String,
    },
    /// Backend render error.
    Render {
        /// Description of the problem.
        message: String,
    },
    /// Internal invariant violation or caught panic.
    Internal {
        /// Description of the problem.
        message: String,
    },
}

impl MathwrightError {
    /// Creates an [`MathwrightError::InvalidArgument`] error.
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        MathwrightError::InvalidArgument {
            message: message.into(),
        }
    }

    /// Creates a [`MathwrightError::Font`] error.
    pub fn font(message: impl Into<String>) -> Self {
        MathwrightError::Font {
            message: message.into(),
        }
    }

    /// Creates a [`MathwrightError::Internal`] error.
    pub fn internal(message: impl Into<String>) -> Self {
        MathwrightError::Internal {
            message: message.into(),
        }
    }

    /// Creates a [`MathwrightError::Render`] error.
    pub fn render(message: impl Into<String>) -> Self {
        MathwrightError::Render {
            message: message.into(),
        }
    }

    /// Creates a [`MathwrightError::Ir`] error.
    pub fn ir(message: impl Into<String>) -> Self {
        MathwrightError::Ir {
            message: message.into(),
        }
    }

    /// Creates a [`MathwrightError::Scene`] error.
    pub fn scene(message: impl Into<String>) -> Self {
        MathwrightError::Scene {
            message: message.into(),
        }
    }

    /// Creates a [`MathwrightError::Parse`] error, computing line and column from the input.
    pub fn parse(message: impl Into<String>, offset: usize, source: &str) -> Self {
        let clamped = offset.min(source.len());
        let (line, col) = source_location(source, clamped);
        MathwrightError::Parse {
            message: message.into(),
            offset: clamped,
            line,
            col,
        }
    }

    /// Creates an unsupported-command error with source location fields.
    pub fn unsupported(command: impl Into<String>, offset: usize, source: &str) -> Self {
        let clamped = offset.min(source.len());
        let (line, column) = source_location(source, clamped);
        MathwrightError::Unsupported {
            command: command.into(),
            offset: clamped,
            line: Some(line),
            column: Some(column),
        }
    }

    /// Returns the coarse shared error category.
    pub fn kind(&self) -> ErrorKind {
        match self {
            MathwrightError::InvalidArgument { .. } => ErrorKind::InvalidArgument,
            MathwrightError::Parse { .. } => ErrorKind::Parse,
            MathwrightError::Unsupported { .. } => ErrorKind::Unsupported,
            MathwrightError::MissingGlyph { .. } => ErrorKind::MissingGlyph,
            MathwrightError::Font { .. } => ErrorKind::Font,
            MathwrightError::ResourceLimit { .. } => ErrorKind::ResourceLimit,
            MathwrightError::Frontend { .. } => ErrorKind::Frontend,
            MathwrightError::Ir { .. } => ErrorKind::Ir,
            MathwrightError::Scene { .. } => ErrorKind::Scene,
            MathwrightError::Render { .. } => ErrorKind::Render,
            MathwrightError::Internal { .. } => ErrorKind::Internal,
        }
    }

    /// Returns the stable machine-readable error code.
    pub fn code(&self) -> &str {
        match self {
            MathwrightError::Frontend { code, .. } => code.as_str(),
            _ => self.kind().as_str(),
        }
    }

    /// Returns the numeric status code shared with host adapters.
    pub fn status_code(&self) -> u32 {
        self.kind().status_code()
    }

    /// Returns the processing stage that produced this error.
    pub fn stage(&self) -> DiagnosticStage {
        match self {
            MathwrightError::InvalidArgument { .. } => DiagnosticStage::Host,
            MathwrightError::Parse { .. }
            | MathwrightError::Unsupported { .. }
            | MathwrightError::Frontend { .. } => DiagnosticStage::Input,
            MathwrightError::MissingGlyph { .. } | MathwrightError::Font { .. } => {
                DiagnosticStage::Font
            }
            MathwrightError::ResourceLimit { kind, .. } => match kind {
                LimitKind::InputBytes
                | LimitKind::RecursionDepth
                | LimitKind::Nodes
                | LimitKind::Depth
                | LimitKind::SourceMapEntries
                | LimitKind::GridRows
                | LimitKind::GridColumns => DiagnosticStage::Input,
                LimitKind::Fonts | LimitKind::FontBytes => DiagnosticStage::Font,
                LimitKind::SceneItems => DiagnosticStage::Scene,
                LimitKind::AssemblyExtenders => DiagnosticStage::Layout,
                LimitKind::Dimension
                | LimitKind::Pixels
                | LimitKind::FontSize
                | LimitKind::OutputBytes => DiagnosticStage::Render,
            },
            MathwrightError::Ir { .. } => DiagnosticStage::Ir,
            MathwrightError::Scene { .. } => DiagnosticStage::Scene,
            MathwrightError::Render { .. } => DiagnosticStage::Render,
            MathwrightError::Internal { .. } => DiagnosticStage::Host,
        }
    }

    /// Returns the source span when the error has a precise input position.
    pub fn span(&self) -> Option<SourceSpan> {
        match self {
            MathwrightError::Parse { offset, .. } => Some(SourceSpan {
                start: *offset,
                end: *offset,
            }),
            MathwrightError::Unsupported { offset, .. } => Some(SourceSpan {
                start: *offset,
                end: *offset,
            }),
            MathwrightError::Frontend { span, .. } => *span,
            _ => None,
        }
    }

    /// Returns the byte start of the source span when available.
    pub fn offset(&self) -> Option<usize> {
        self.span().map(|span| span.start)
    }

    /// Converts this error into the canonical structured descriptor.
    pub fn info(&self, input_format: Option<&str>) -> ErrorInfo {
        let format = self
            .format_identifier()
            .or_else(|| input_format.map(str::to_string));
        let details = match self {
            MathwrightError::Unsupported { command, .. } => {
                Some(serde_json::json!({ "command": command }))
            }
            MathwrightError::ResourceLimit {
                kind,
                limit,
                actual,
            } => Some(serde_json::json!({
                "limit_name": kind.as_str(),
                "limit": limit,
                "actual": actual,
            })),
            MathwrightError::MissingGlyph {
                font,
                what,
                context,
            } => {
                let mut map = serde_json::Map::new();
                map.insert("glyph_font".to_string(), serde_json::json!(font));
                map.insert("context".to_string(), serde_json::json!(context));
                match what {
                    GlyphRef::Char(ch) => {
                        map.insert(
                            "glyph_code_point".to_string(),
                            serde_json::json!(*ch as u32),
                        );
                    }
                    GlyphRef::Glyph(id) => {
                        map.insert("glyph_id".to_string(), serde_json::json!(id));
                    }
                    GlyphRef::Name(name) => {
                        map.insert("glyph_name".to_string(), serde_json::json!(name));
                    }
                }
                Some(serde_json::Value::Object(map))
            }
            MathwrightError::Frontend { details, .. } => details.as_deref().cloned(),
            _ => None,
        };
        let path = match self {
            MathwrightError::Frontend { path, .. } => path.as_deref().map(str::to_string),
            _ => None,
        };
        let (line, column) = match self {
            MathwrightError::Parse { line, col, .. } => (Some(*line), Some(*col)),
            MathwrightError::Unsupported { line, column, .. } => (*line, *column),
            MathwrightError::Frontend { line, column, .. } => (
                (*line > 0).then_some(*line),
                (*column > 0).then_some(*column),
            ),
            _ => (None, None),
        };
        let mut info = ErrorInfo::new(self.kind(), self.stage(), self.message());
        info.code = self.code().to_string();
        info.span = self.span();
        info.line = line;
        info.column = column;
        info.format = format;
        info.path = path;
        info.details = details;
        info
    }

    /// Converts this error into the common structured diagnostic contract.
    pub fn to_diagnostic(&self, input_format: Option<&str>) -> Diagnostic {
        self.info(input_format).to_diagnostic()
    }

    /// Returns the input format identifier attached to a frontend error.
    pub fn format_identifier(&self) -> Option<String> {
        match self {
            MathwrightError::Frontend { format, .. } => format.as_deref().map(str::to_string),
            _ => None,
        }
    }

    /// Returns the stable English message with its prefix.
    pub fn message(&self) -> String {
        match self {
            MathwrightError::InvalidArgument { message } => message.clone(),
            MathwrightError::Parse {
                message, line, col, ..
            } => format!("parse error at {line}:{col}: {message}"),
            MathwrightError::Unsupported { command, .. } => {
                format!("unsupported command: \\{command}")
            }
            MathwrightError::MissingGlyph { what, context, .. } => {
                format!("missing glyph: {what} in {context}")
            }
            MathwrightError::Font { message } => format!("font error: {message}"),
            MathwrightError::ResourceLimit {
                kind,
                limit,
                actual,
            } => format!(
                "resource limit exceeded: {} (limit {limit}, actual {actual})",
                kind.as_str()
            ),
            MathwrightError::Frontend { message, .. } => message.to_string(),
            MathwrightError::Ir { message } => format!("ir error: {message}"),
            MathwrightError::Scene { message } => format!("scene error: {message}"),
            MathwrightError::Render { message } => format!("render error: {message}"),
            MathwrightError::Internal { message } => format!("internal error: {message}"),
        }
    }
}

impl fmt::Display for MathwrightError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl std::error::Error for MathwrightError {}

impl From<SceneError> for MathwrightError {
    fn from(error: SceneError) -> Self {
        MathwrightError::Scene {
            message: error.message().to_string(),
        }
    }
}

impl From<mathwright_ir::IrError> for MathwrightError {
    fn from(error: mathwright_ir::IrError) -> Self {
        MathwrightError::Ir {
            message: error.message().to_string(),
        }
    }
}

// Diagnostic is re-exported from mathwright-ir so all layers share one structured contract.
