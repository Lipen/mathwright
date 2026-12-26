//! Frontend registry and explicit format dispatch.

use crate::asciimath::AsciiMathFrontend;
use crate::ast_json::AstJsonFrontend;
use crate::contract::{Frontend, InputFormat, ParseOptions, ParsedInput};
use crate::error::InputError;
use crate::limits::InputLimits;
use crate::mathml::MathMlFrontend;
use crate::omml::{OmmlFrontend, looks_like_omml};
use crate::preamble::Preamble;
use crate::tex::TexFrontend;
use crate::typst_math::{TypstMathFrontend, is_supported_function_name};
use crate::unicodemath::UnicodeMathFrontend;

static TEX_FRONTEND: TexFrontend = TexFrontend;
static AST_JSON_FRONTEND: AstJsonFrontend = AstJsonFrontend;
static MATHML_FRONTEND: MathMlFrontend = MathMlFrontend;
static UNICODEMATH_FRONTEND: UnicodeMathFrontend = UnicodeMathFrontend;
static TYPST_MATH_FRONTEND: TypstMathFrontend = TypstMathFrontend;
static OMML_FRONTEND: OmmlFrontend = OmmlFrontend;
static ASCIIMATH_FRONTEND: AsciiMathFrontend = AsciiMathFrontend;
static FRONTENDS: [&dyn Frontend; 7] = [
    &TEX_FRONTEND,
    &AST_JSON_FRONTEND,
    &MATHML_FRONTEND,
    &UNICODEMATH_FRONTEND,
    &TYPST_MATH_FRONTEND,
    &OMML_FRONTEND,
    &ASCIIMATH_FRONTEND,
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
        InputFormat::AsciiMath => Some(&ASCIIMATH_FRONTEND),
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
    parse_with_preamble(input, format, options, limits, &Preamble::empty())
}

/// Parses input using an explicit registry snapshot.
pub fn parse_with_preamble(
    input: &[u8],
    format: InputFormat,
    options: &ParseOptions,
    limits: &InputLimits,
    preamble: &Preamble,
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
        return parse_auto_with_preamble(input, options, limits, preamble);
    }
    let frontend = frontend(format).ok_or_else(|| {
        InputError::new(
            "input_format_unsupported",
            format!("unsupported input format {}", format.as_str()),
        )
    })?;
    let mut parsed = frontend
        .parse_with_preamble(input, options, limits, preamble)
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
    parse_auto_with_preamble(input, options, limits, &Preamble::empty())
}

/// Auto-detects an input format using an explicit registry snapshot.
///
/// Probes run in the fixed contract order: `ast-json`, `mathml`, `omml`,
/// `tex`, `typst-math`, `unicodemath`.
pub fn parse_auto_with_preamble(
    input: &[u8],
    options: &ParseOptions,
    limits: &InputLimits,
    preamble: &Preamble,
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
        let attempts: Vec<serde_json::Value> = AUTO_ORDER
            .iter()
            .map(|format| {
                serde_json::json!({
                    "format": format.as_str(),
                    "probe": auto_probe_description(*format),
                })
            })
            .collect();
        InputError::new(
            "auto_format_ambiguous",
            "auto-detection could not determine an input format, select one explicitly",
        )
        .with_format(InputFormat::Auto)
        .with_details(serde_json::json!({ "attempts": attempts }))
    })?;
    let frontend = frontend(format).ok_or_else(|| {
        InputError::new(
            "input_format_unsupported",
            format!("unsupported input format {}", format.as_str()),
        )
    })?;
    let mut parsed = frontend
        .parse_with_preamble(input, options, limits, preamble)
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

/// Deterministic auto-detection order.
const AUTO_ORDER: [InputFormat; 6] = [
    InputFormat::AstJson,
    InputFormat::MathMl,
    InputFormat::Omml,
    InputFormat::Tex,
    InputFormat::TypstMath,
    InputFormat::UnicodeMath,
];

fn auto_probe_description(format: InputFormat) -> &'static str {
    match format {
        InputFormat::AstJson => "trimmed input starts with '{'",
        InputFormat::MathMl => "XML root element is <math>",
        InputFormat::Omml => "XML root element is OMML oMath/oMathPara in the OMML namespace",
        InputFormat::Tex => "input contains a backslash command",
        InputFormat::TypstMath => "input is '$...$' or starts with a supported Typst call",
        InputFormat::UnicodeMath => {
            "input contains UnicodeMath markers or Greek/superscript characters"
        }
        InputFormat::AsciiMath => "explicit format only; never auto-detected",
        InputFormat::Auto => "auto",
    }
}

fn detect_format(trimmed: &str) -> Option<InputFormat> {
    if trimmed.is_empty() {
        return None;
    }
    AUTO_ORDER
        .into_iter()
        .find(|format| auto_probe(*format, trimmed))
}

fn auto_probe(format: InputFormat, trimmed: &str) -> bool {
    match format {
        InputFormat::AstJson => trimmed.starts_with('{'),
        InputFormat::MathMl => xml_root_name(trimmed) == Some("math"),
        InputFormat::Omml => looks_like_omml(trimmed),
        InputFormat::Tex => trimmed.contains('\\'),
        InputFormat::TypstMath => {
            (trimmed.starts_with('$') && trimmed.ends_with('$') && trimmed.len() >= 2)
                || starts_with_typst_call(trimmed)
        }
        InputFormat::UnicodeMath => trimmed.chars().any(is_unicodemath_marker),
        InputFormat::AsciiMath | InputFormat::Auto => false,
    }
}

fn xml_root_name(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let mut at = 0usize;
    loop {
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if text[at..].starts_with("<?") {
            let end = text[at..].find("?>")?;
            at += end + 2;
            continue;
        }
        if text[at..].starts_with("<!--") {
            let end = text[at..].find("-->")?;
            at += end + 3;
            continue;
        }
        break;
    }
    if !text[at..].starts_with('<') {
        return None;
    }
    at += 1;
    let name_start = at;
    while at < bytes.len()
        && (bytes[at].is_ascii_alphanumeric() || matches!(bytes[at], b':' | b'_' | b'-' | b'.'))
    {
        at += 1;
    }
    (at > name_start).then_some(&text[name_start..at])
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
