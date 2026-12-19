//! Frontend registry and explicit format dispatch.

use crate::ast_json::AstJsonFrontend;
use crate::contract::{Frontend, InputFormat, ParseOptions, ParsedInput};
use crate::error::InputError;
use crate::limits::InputLimits;
use crate::mathml::MathMlFrontend;
use crate::tex::TexFrontend;
use crate::unicodemath::UnicodeMathFrontend;

static TEX_FRONTEND: TexFrontend = TexFrontend;
static AST_JSON_FRONTEND: AstJsonFrontend = AstJsonFrontend;
static MATHML_FRONTEND: MathMlFrontend = MathMlFrontend;
static UNICODEMATH_FRONTEND: UnicodeMathFrontend = UnicodeMathFrontend;
static FRONTENDS: [&dyn Frontend; 4] = [
    &TEX_FRONTEND,
    &AST_JSON_FRONTEND,
    &MATHML_FRONTEND,
    &UNICODEMATH_FRONTEND,
];

/// Returns the frontend for an explicit non-auto format.
pub fn frontend(format: InputFormat) -> Option<&'static dyn Frontend> {
    match format {
        InputFormat::Tex => Some(&TEX_FRONTEND),
        InputFormat::AstJson => Some(&AST_JSON_FRONTEND),
        InputFormat::MathMl => Some(&MATHML_FRONTEND),
        InputFormat::UnicodeMath => Some(&UNICODEMATH_FRONTEND),
        InputFormat::Auto => None,
    }
}

/// Returns all explicit frontends in support order.
pub fn frontends() -> &'static [&'static dyn Frontend] {
    &FRONTENDS
}

/// Parses input using an explicit format or explicit auto-detection.
pub fn parse_with_format(
    input: &[u8],
    format: InputFormat,
    options: &ParseOptions,
    limits: &InputLimits,
) -> Result<ParsedInput, InputError> {
    limits.check_input_bytes(input.len())?;
    if format == InputFormat::Auto {
        return parse_auto(input, options, limits);
    }
    let frontend = frontend(format).ok_or_else(|| {
        InputError::new(
            "input_format_unsupported",
            format!("unsupported input format {}", format.as_str()),
        )
    })?;
    let mut parsed = frontend.parse(input, options, limits).map_err(|error| {
        if error.format.is_none() {
            error.with_format(format)
        } else {
            error
        }
    })?;
    parsed.format = format;
    parsed.document.metadata.input_format = Some(format.as_str().to_string());
    Ok(parsed)
}

/// Auto-detects an input format and reports the selected format in the result.
pub fn parse_auto(
    input: &[u8],
    options: &ParseOptions,
    limits: &InputLimits,
) -> Result<ParsedInput, InputError> {
    limits.check_input_bytes(input.len())?;
    let text = std::str::from_utf8(input).map_err(|error| {
        InputError::new(
            "invalid_utf8",
            format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
        )
    })?;
    let trimmed = text.trim_start();
    let format = detect_format(trimmed).ok_or_else(|| {
        InputError::new(
            "auto_format_ambiguous",
            "auto-detection could not determine an input format, select one explicitly",
        )
        .with_format(InputFormat::Auto)
    })?;
    let frontend = frontend(format).ok_or_else(|| {
        InputError::new(
            "input_format_unsupported",
            format!("unsupported input format {}", format.as_str()),
        )
    })?;
    let mut parsed = frontend.parse(input, options, limits).map_err(|error| {
        if error.format.is_none() {
            error.with_format(format)
        } else {
            error
        }
    })?;
    parsed.format = format;
    parsed.document.metadata.input_format = Some(format.as_str().to_string());
    Ok(parsed)
}

fn detect_format(trimmed: &str) -> Option<InputFormat> {
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("<?xml") || trimmed.starts_with("<math") {
        return Some(InputFormat::MathMl);
    }
    if trimmed.starts_with('{') {
        return Some(InputFormat::AstJson);
    }
    if trimmed.contains('\\') {
        return Some(InputFormat::Tex);
    }
    if trimmed.chars().any(is_unicodemath_marker) {
        return Some(InputFormat::UnicodeMath);
    }
    None
}

fn is_unicodemath_marker(ch: char) -> bool {
    matches!(ch, '√' | '■' | '∑' | '∏' | '∫' | '²' | '³' | '₁' | '₂')
        || ('\u{0370}'..='\u{03FF}').contains(&ch)
        || ('\u{2070}'..='\u{209F}').contains(&ch)
}
