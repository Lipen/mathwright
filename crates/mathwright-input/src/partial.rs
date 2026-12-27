//! Opt-in partial parsing for incomplete TeX and Typst math input.
//!
//! The strict frontends stay the source of truth. Partial parsing is only attempted after
//! strict parsing fails, and only incomplete end-of-input constructs are recovered.

use mathwright_ir::SourceSpan;

use crate::contract::{Frontend, InputFormat, ParseOptions, ParsedInput};
use crate::error::InputError;
use crate::limits::InputLimits;
use crate::preamble::Preamble;
use crate::tex::{self, TexFrontend};
use crate::typst_math::{self, TypstMathFrontend};

/// One incomplete construct reported by partial parsing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncompletePart {
    /// Stable machine-readable incomplete code.
    pub code: String,
    /// Human-readable explanation.
    pub message: String,
    /// Byte span in the original input, when available.
    pub span: Option<SourceSpan>,
}

impl IncompletePart {
    /// Creates an incomplete marker.
    pub fn new(
        code: impl Into<String>,
        message: impl Into<String>,
        span: Option<SourceSpan>,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            span,
        }
    }
}

/// Result of opt-in partial parsing.
#[derive(Clone, Debug, PartialEq)]
pub struct PartialParsedInput {
    /// Canonical parse result used for layout.
    pub parsed: ParsedInput,
    /// Whether the input was complete and valid under the strict parser.
    pub complete: bool,
    /// Incomplete constructs recovered at the end of the input.
    pub incomplete: Vec<IncompletePart>,
}

impl PartialParsedInput {
    /// Creates a complete partial-parse result.
    pub fn complete(parsed: ParsedInput) -> Self {
        Self {
            parsed,
            complete: true,
            incomplete: Vec::new(),
        }
    }

    /// Creates an incomplete partial-parse result.
    pub fn incomplete(parsed: ParsedInput, incomplete: Vec<IncompletePart>) -> Self {
        Self {
            parsed,
            complete: false,
            incomplete,
        }
    }
}

/// Parses an explicit input format with opt-in end-of-input recovery.
///
/// Only `tex` and `typst-math` are supported.
/// Complete input takes the strict parser path, and incomplete input reports explicit markers.
pub fn parse_partial_with_format(
    input: &[u8],
    format: InputFormat,
    options: &ParseOptions,
    limits: &InputLimits,
) -> Result<PartialParsedInput, InputError> {
    parse_partial_inner(input, format, options, limits, &Preamble::empty())
}

/// Parses an explicit input format with opt-in end-of-input recovery and a TeX preamble.
///
/// Only `tex` and `typst-math` are supported.
pub fn parse_partial_with_preamble(
    input: &[u8],
    format: InputFormat,
    options: &ParseOptions,
    limits: &InputLimits,
    preamble: &Preamble,
) -> Result<PartialParsedInput, InputError> {
    parse_partial_inner(input, format, options, limits, preamble)
}

fn partial_recovery_allowed(error: &InputError) -> bool {
    match error.code.as_str() {
        "parse" | "unsupported" => true,
        code if code.starts_with("typst_") => code != "typst_ir_invalid",
        _ => false,
    }
}

fn parse_partial_inner(
    input: &[u8],
    format: InputFormat,
    options: &ParseOptions,
    limits: &InputLimits,
    preamble: &Preamble,
) -> Result<PartialParsedInput, InputError> {
    if !matches!(format, InputFormat::Tex | InputFormat::TypstMath) {
        return Err(InputError::new(
            "partial_unsupported",
            format!(
                "partial rendering is only available for tex and typst-math, got {}",
                format.as_str()
            ),
        )
        .with_format(format));
    }
    if let Err(error) = std::str::from_utf8(input) {
        return Err(InputError::new(
            "invalid_utf8",
            format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
        )
        .with_format(format));
    }
    let strict = match format {
        InputFormat::Tex => TexFrontend.parse_with_preamble(input, options, limits, preamble),
        InputFormat::TypstMath => TypstMathFrontend.parse(input, options, limits),
        _ => {
            return Err(InputError::new(
                "partial_unsupported",
                format!(
                    "partial rendering is only available for tex and typst-math, got {}",
                    format.as_str()
                ),
            )
            .with_format(format));
        }
    };
    match strict {
        Ok(parsed) => Ok(PartialParsedInput::complete(parsed)),
        Err(strict_error) => {
            if !partial_recovery_allowed(&strict_error) {
                return Err(strict_error);
            }
            let recovered = match format {
                InputFormat::Tex => {
                    tex::parse_partial_text_with_preamble(input, options, limits, preamble)
                }
                InputFormat::TypstMath => typst_math::parse_partial_text(input, options, limits),
                _ => {
                    return Err(InputError::new(
                        "partial_unsupported",
                        format!(
                            "partial rendering is only available for tex and typst-math, got {}",
                            format.as_str()
                        ),
                    )
                    .with_format(format));
                }
            };
            match recovered {
                Ok((parsed, incomplete)) if !incomplete.is_empty() => {
                    Ok(PartialParsedInput::incomplete(parsed, incomplete))
                }
                Ok(_) | Err(_) => Err(strict_error),
            }
        }
    }
}
