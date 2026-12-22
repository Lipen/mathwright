//! Frontend registry and explicit format dispatch.

use crate::ast_json::AstJsonFrontend;
use crate::contract::{Frontend, InputFormat, ParseOptions, ParsedInput};
use crate::error::InputError;
use crate::extension::{ExtensionRegistry, builtin_registry};
use crate::limits::InputLimits;
use crate::mathml::MathMlFrontend;
use crate::omml::{OmmlFrontend, looks_like_omml};
use crate::tex::TexFrontend;
use crate::typst_math::{TypstMathFrontend, is_supported_function_name};
use crate::unicodemath::UnicodeMathFrontend;

static TEX_FRONTEND: TexFrontend = TexFrontend;
static AST_JSON_FRONTEND: AstJsonFrontend = AstJsonFrontend;
static MATHML_FRONTEND: MathMlFrontend = MathMlFrontend;
static UNICODEMATH_FRONTEND: UnicodeMathFrontend = UnicodeMathFrontend;
static TYPST_MATH_FRONTEND: TypstMathFrontend = TypstMathFrontend;
static OMML_FRONTEND: OmmlFrontend = OmmlFrontend;
static FRONTENDS: [&dyn Frontend; 6] = [
    &TEX_FRONTEND,
    &AST_JSON_FRONTEND,
    &MATHML_FRONTEND,
    &UNICODEMATH_FRONTEND,
    &TYPST_MATH_FRONTEND,
    &OMML_FRONTEND,
];

/// Returns the frontend for an explicit non-auto format.
pub fn frontend(format: InputFormat) -> Option<&'static dyn Frontend> {
    match format {
        InputFormat::Tex => Some(&TEX_FRONTEND),
        InputFormat::AstJson => Some(&AST_JSON_FRONTEND),
        InputFormat::MathMl => Some(&MATHML_FRONTEND),
        InputFormat::UnicodeMath => Some(&UNICODEMATH_FRONTEND),
        InputFormat::TypstMath => Some(&TYPST_MATH_FRONTEND),
        InputFormat::Omml => Some(&OMML_FRONTEND),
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
    parse_with_registry(input, format, options, limits, builtin_registry())
}

/// Parses input using an explicit registry snapshot.
pub fn parse_with_registry(
    input: &[u8],
    format: InputFormat,
    options: &ParseOptions,
    limits: &InputLimits,
    registry: &ExtensionRegistry,
) -> Result<ParsedInput, InputError> {
    limits.check_input_bytes(input.len()).map_err(|error| {
        let mut error = if error.format.is_none() {
            error.with_format(format)
        } else {
            error
        };
        if error.span.is_none() {
            error = error.with_span(mathwright_ir::SourceSpan {
                start: 0,
                end: input.len(),
            });
        }
        if let Some(details) = error
            .details
            .as_mut()
            .and_then(serde_json::Value::as_object_mut)
        {
            details.insert("format".to_string(), serde_json::json!(format.as_str()));
            if format != InputFormat::Auto {
                details.insert("context".to_string(), serde_json::json!(format.as_str()));
            }
        }
        error
    })?;
    if format == InputFormat::Auto {
        return parse_auto_with_registry(input, options, limits, registry);
    }
    let frontend = frontend(format).ok_or_else(|| {
        InputError::new(
            "input_format_unsupported",
            format!("unsupported input format {}", format.as_str()),
        )
    })?;
    let mut parsed = frontend
        .parse_with_registry(input, options, limits, registry)
        .map_err(|error| {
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
    parse_auto_with_registry(input, options, limits, builtin_registry())
}

/// Auto-detects an input format using an explicit registry snapshot.
pub fn parse_auto_with_registry(
    input: &[u8],
    options: &ParseOptions,
    limits: &InputLimits,
    registry: &ExtensionRegistry,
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
    let mut parsed = frontend
        .parse_with_registry(input, options, limits, registry)
        .map_err(|error| {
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
    if looks_like_omml(trimmed) {
        return Some(InputFormat::Omml);
    }
    if trimmed.starts_with("<?xml") || trimmed.starts_with("<math") {
        return Some(InputFormat::MathMl);
    }
    if trimmed.starts_with('{') {
        return Some(InputFormat::AstJson);
    }
    if trimmed.starts_with('$') && trimmed.ends_with('$') && trimmed.len() >= 2 {
        return Some(InputFormat::TypstMath);
    }
    if starts_with_typst_call(trimmed) {
        return Some(InputFormat::TypstMath);
    }
    if trimmed.contains('\\') {
        return Some(InputFormat::Tex);
    }
    if trimmed.chars().any(is_unicodemath_marker) {
        return Some(InputFormat::UnicodeMath);
    }
    None
}

fn starts_with_typst_call(text: &str) -> bool {
    let mut end = 0;
    for (index, ch) in text.char_indices() {
        if ch.is_ascii_alphabetic() || (index > 0 && (ch.is_ascii_alphanumeric() || ch == '.')) {
            end = index + ch.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return false;
    }
    let name = &text[..end];
    if !is_supported_function_name(name) {
        return false;
    }
    let rest = text[end..].trim_start();
    rest.starts_with('(')
}

fn is_unicodemath_marker(ch: char) -> bool {
    matches!(ch, '√' | '■' | '∑' | '∏' | '∫' | '²' | '³' | '₁' | '₂')
        || ('\u{0370}'..='\u{03FF}').contains(&ch)
        || ('\u{2070}'..='\u{209F}').contains(&ch)
}
