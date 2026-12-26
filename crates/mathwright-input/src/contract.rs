//! Shared contract for all Mathwright input frontends.

use std::fmt;

use mathwright_ir::{Diagnostic, DiagnosticSeverity, DiagnosticStage, SourceMapEntry, SourceSpan};

pub(crate) fn populate_source_map(
    document: &mut mathwright_ir::MathIrDocument,
    format: InputFormat,
) {
    let mut entries = Vec::new();
    let format_name = format.as_str().to_string();
    document.expression.visit(&mut |node| {
        if let Some(span) = node.span {
            entries.push(SourceMapEntry {
                node_id: node.id,
                span,
                input_format: Some(format_name.clone()),
            });
        }
    });
    document.source_map = entries;
}
use serde::{Deserialize, Serialize};

fn default_parsed_input_schema_version() -> String {
    mathwright_contract::PARSED_INPUT_SCHEMA_VERSION.to_string()
}

use crate::error::InputError;
use crate::limits::InputLimits;
use crate::preamble::Preamble;

/// Stable identifier of an input format.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum InputFormat {
    /// Mathwright TeX math subset.
    #[default]
    #[serde(rename = "tex")]
    Tex,
    /// Programmatic AST JSON envelope.
    #[serde(rename = "ast-json")]
    AstJson,
    /// Presentation MathML Core subset.
    #[serde(rename = "mathml", alias = "math-ml", alias = "mml")]
    MathMl,
    /// UnicodeMath and ASCII-compatible notation subset.
    #[serde(rename = "unicodemath", alias = "unicode-math")]
    UnicodeMath,
    /// Typst math mode subset.
    #[serde(rename = "typst-math", alias = "typst")]
    TypstMath,
    /// Office Math Markup Language subset.
    #[serde(rename = "omml")]
    Omml,
    /// MathJax/ASCIIMathML AsciiMath subset.
    #[serde(rename = "asciimath", alias = "ascii-math", alias = "ascii_math")]
    AsciiMath,
    /// Explicit auto-detection mode.
    #[serde(rename = "auto")]
    Auto,
}

impl InputFormat {
    /// Returns the stable machine-readable format identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            InputFormat::Tex => "tex",
            InputFormat::AstJson => "ast-json",
            InputFormat::MathMl => "mathml",
            InputFormat::UnicodeMath => "unicodemath",
            InputFormat::TypstMath => "typst-math",
            InputFormat::Omml => "omml",
            InputFormat::AsciiMath => "asciimath",
            InputFormat::Auto => "auto",
        }
    }

    /// Returns all explicit frontend formats in support order.
    pub const fn all() -> &'static [InputFormat] {
        &[
            InputFormat::Tex,
            InputFormat::AstJson,
            InputFormat::MathMl,
            InputFormat::UnicodeMath,
            InputFormat::TypstMath,
            InputFormat::Omml,
            InputFormat::AsciiMath,
        ]
    }

    /// Parses a format identifier including `auto`.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "tex" | "latex" => Some(InputFormat::Tex),
            "ast-json" | "ast_json" | "json" => Some(InputFormat::AstJson),
            "mathml" | "mml" => Some(InputFormat::MathMl),
            "unicodemath" | "unicode-math" | "unicode_math" => Some(InputFormat::UnicodeMath),
            "typst-math" | "typst_math" | "typst" => Some(InputFormat::TypstMath),
            "omml" | "omml-xml" | "ooxml-math" => Some(InputFormat::Omml),
            "asciimath" | "ascii-math" | "ascii_math" => Some(InputFormat::AsciiMath),
            "auto" => Some(InputFormat::Auto),
            _ => None,
        }
    }
}

impl fmt::Display for InputFormat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Options shared by frontend parsers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParseOptions {
    /// Root display style hint.
    pub display: bool,
}

/// Classification of an explicit input loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LossKind {
    /// Construct is not supported and cannot be represented.
    UnsupportedConstruct,
    /// Recognized attribute does not affect the target IR.
    DroppedAttribute,
    /// Presentation hint was replaced by a neutral approximation.
    ApproximatedHint,
    /// Style was not specified and a deterministic default was selected.
    DefaultedStyle,
    /// Construct was reduced to text with an explicit warning.
    TextFallback,
    /// Unknown extension was ignored according to format rules.
    ExtensionIgnored,
}

impl LossKind {
    /// Returns the stable machine-readable class name.
    pub const fn as_str(self) -> &'static str {
        match self {
            LossKind::UnsupportedConstruct => "unsupported_construct",
            LossKind::DroppedAttribute => "dropped_attribute",
            LossKind::ApproximatedHint => "approximated_hint",
            LossKind::DefaultedStyle => "defaulted_style",
            LossKind::TextFallback => "text_fallback",
            LossKind::ExtensionIgnored => "extension_ignored",
        }
    }
}

/// One explicit loss reported by a frontend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Loss {
    /// Loss classification.
    pub kind: LossKind,
    /// Stable diagnostic code.
    pub code: String,
    /// Human-readable explanation.
    pub message: String,
    /// Source span in the original input, when available.
    pub span: Option<SourceSpan>,
    /// JSON Pointer or element path for structured inputs, when available.
    pub path: Option<String>,
}

impl Loss {
    /// Creates a loss record.
    pub fn new(kind: LossKind, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            kind,
            code: code.into(),
            message: message.into(),
            span: None,
            path: None,
        }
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

    /// Converts this loss into the shared warning diagnostic contract.
    pub fn to_diagnostic(&self, format: InputFormat) -> Diagnostic {
        let mut diagnostic = Diagnostic::warning(
            self.code.clone(),
            DiagnosticStage::Input,
            self.message.clone(),
        );
        diagnostic.severity = DiagnosticSeverity::Warning;
        diagnostic.span = self.span;
        diagnostic.format = Some(format.as_str().to_string());
        diagnostic.path = self.path.clone();
        diagnostic.details = Some(serde_json::json!({ "loss": self.kind.as_str() }));
        diagnostic
    }
}

/// Result of one frontend parse.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParsedInput {
    /// Parsed input schema version.
    #[serde(default = "default_parsed_input_schema_version")]
    pub schema_version: String,
    /// Selected format.
    pub format: InputFormat,
    /// Canonical Math IR document.
    pub document: mathwright_ir::MathIrDocument,
    /// Structured diagnostics including loss warnings.
    pub diagnostics: Vec<Diagnostic>,
    /// Source-map entries mirrored from the document.
    pub source_map: Vec<SourceMapEntry>,
    /// Explicit loss report.
    #[serde(default, skip_serializing)]
    pub losses: Vec<Loss>,
}

impl ParsedInput {
    /// Builds a parsed input, synchronizing document diagnostics and source map.
    pub fn from_document(
        format: InputFormat,
        mut document: mathwright_ir::MathIrDocument,
        losses: Vec<Loss>,
    ) -> Self {
        let mut diagnostics = document.diagnostics.clone();
        for loss in &losses {
            let diagnostic = loss.to_diagnostic(format);
            if !diagnostics.contains(&diagnostic) {
                diagnostics.push(diagnostic);
            }
        }
        document.diagnostics = diagnostics.clone();
        let source_map = document.source_map.clone();
        Self {
            schema_version: mathwright_contract::PARSED_INPUT_SCHEMA_VERSION.to_string(),
            format,
            document,
            diagnostics,
            source_map,
            losses,
        }
    }

    /// Returns the canonical Math IR document.
    pub fn document(&self) -> &mathwright_ir::MathIrDocument {
        &self.document
    }
}

/// Static description of a frontend's supported surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrontendCapabilities {
    /// Stable format identifier.
    pub format: InputFormat,
    /// Named subset or profile description.
    pub profile: &'static str,
    /// Accepted input schema versions.
    pub versions: &'static [&'static str],
    /// Supported constructs.
    pub supported: &'static [&'static str],
    /// Known unsupported constructs.
    pub unsupported: &'static [&'static str],
    /// Policy for unknown attributes or elements.
    pub unknown_attribute_policy: &'static str,
    /// Loss code vocabulary.
    pub loss_codes: &'static [&'static str],
    /// Maximum input bytes accepted by default.
    pub max_input_bytes: u64,
    /// Maximum parse depth accepted by default.
    pub max_depth: u64,
}

/// Common trait implemented by every input frontend.
pub trait Frontend: Send + Sync {
    /// Returns the stable format identifier.
    fn format(&self) -> InputFormat;

    /// Returns the declared capability matrix.
    fn capabilities(&self) -> FrontendCapabilities;

    /// Parses bytes in this frontend's format into canonical Math IR.
    fn parse(
        &self,
        input: &[u8],
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError>;

    /// Parses bytes using an explicit TeX preamble.
    fn parse_with_preamble(
        &self,
        input: &[u8],
        options: &ParseOptions,
        limits: &InputLimits,
        preamble: &Preamble,
    ) -> Result<ParsedInput, InputError> {
        let _ = preamble;
        self.parse(input, options, limits)
    }
}
