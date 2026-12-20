//! TeX math subset frontend.

mod convert;
mod ir;
mod parser;
mod vocabulary;

use mathwright_ir::{MathIrDocument, NodeId, SourceMapEntry, SourceSpan};

use crate::contract::{
    Frontend, FrontendCapabilities, InputFormat, Loss, ParseOptions, ParsedInput,
};
use crate::error::InputError;
use crate::limits::{InputLimits, validate_ir_limits};

/// Stable format identifier for TeX.
pub const TEX_INPUT_FORMAT: &str = "tex";
/// Input schema version reported by the TeX frontend.
pub const TEX_INPUT_VERSION: &str = "tex-math-subset/1";

const SUPPORTED: &[&str] = &[
    "math atoms and operators",
    "fractions and binom",
    "\\cfrac[l|c|r]{num}{den}",
    "\\genfrac{left}{right}{thickness}{style}{num}{den}",
    "scripts and limits",
    "radicals and roots",
    "stretchy delimiters and accents",
    "\\middle inside \\left...\\right",
    "\\lang and \\rang angle delimiters",
    "\\fbox{body} and \\colorbox{color}{body}",
    "\\bcancel{body} and \\xcancel{body}",
    "\\boldsymbol{body} bold italic math style",
    "matrices, arrays, cases and aligned environments",
    "text runs and common font styles",
    "colors, spacing and common TeX commands",
];

const UNSUPPORTED: &[&str] = &[
    "user macros",
    "TeX packages",
    "file input and code execution",
    "full TeX programming primitives",
    "arbitrary Unicode input outside text runs",
];

const LOSS_CODES: &[&str] = &["unsupported", "parse"];

/// TeX subset frontend.
#[derive(Clone, Copy, Debug, Default)]
pub struct TexFrontend;

impl TexFrontend {
    /// Parses TeX source bytes into canonical Math IR.
    pub fn parse_text(
        tex: &str,
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        limits.check_input_bytes(tex.len())?;
        let expr = parser::parse_tex_with_display(tex, limits, options.display)
            .map_err(|error| error.with_format(InputFormat::Tex))?;
        let mut next_id: NodeId = 0;
        let root = convert::expr_to_node(&expr, &mut next_id);
        let mut document = MathIrDocument::new(root)
            .with_input_format(TEX_INPUT_FORMAT)
            .with_display(options.display);
        if let Some(span) = SourceSpan::new(0, tex.len()) {
            document.expression.span = Some(span);
        }
        document.expression.visit(&mut |node| {
            if let Some(span) = node.span {
                document.source_map.push(SourceMapEntry {
                    node_id: node.id,
                    span,
                    input_format: Some(TEX_INPUT_FORMAT.to_string()),
                });
            }
        });
        validate_ir_limits(&document, limits)
            .map_err(|error| error.with_format(InputFormat::Tex))?;
        document.validate().map_err(|error| {
            InputError::new("ir_invalid", error.message()).with_format(InputFormat::Tex)
        })?;
        Ok(ParsedInput::from_document(
            InputFormat::Tex,
            document,
            Vec::<Loss>::new(),
        ))
    }
}

impl Frontend for TexFrontend {
    fn format(&self) -> InputFormat {
        InputFormat::Tex
    }

    fn capabilities(&self) -> FrontendCapabilities {
        FrontendCapabilities {
            format: InputFormat::Tex,
            versions: &[TEX_INPUT_VERSION],
            supported: SUPPORTED,
            unsupported: UNSUPPORTED,
            unknown_attribute_policy: "unsupported commands and environments are errors",
            loss_codes: LOSS_CODES,
            max_input_bytes: InputLimits::default().max_input_bytes,
            max_depth: InputLimits::default().max_depth,
        }
    }

    fn parse(
        &self,
        input: &[u8],
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<ParsedInput, InputError> {
        let text = std::str::from_utf8(input).map_err(|error| {
            InputError::new(
                "invalid_utf8",
                format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
            )
            .with_span(SourceSpan {
                start: error.valid_up_to(),
                end: error.valid_up_to(),
            })
            .with_format(InputFormat::Tex)
        })?;
        Self::parse_text(text, options, limits)
    }
}
