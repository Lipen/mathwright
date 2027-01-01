//! Single source of truth for Mathwright contract versions and input identifiers.
//!
//! Public schema identifiers, input versions and internal format versions live here so that capabilities, JSON schemas and tests agree.

#![deny(unsafe_code)]

/// C ABI version exposed by the C header.
pub const C_ABI_VERSION: u32 = 1;

/// Internal Scene wire format version.
pub const SCENE_FORMAT_VERSION: u32 = 1;

/// Internal layout algorithm version.
pub const LAYOUT_VERSION: u32 = 9;

/// Canonical Math IR schema identifier.
pub const MATH_IR_SCHEMA_VERSION: &str = "math-ir/1";

/// Shared diagnostic schema identifier.
pub const DIAGNOSTIC_SCHEMA_VERSION: &str = "diagnostic/1";

/// Public virtual model schema identifier.
pub const MODEL_SCHEMA_VERSION: &str = "math-model/1";

/// Font report schema identifier.
pub const FONTS_SCHEMA_VERSION: &str = "fonts/1";

/// Inline measurement schema identifier.
pub const MEASUREMENTS_SCHEMA_VERSION: &str = "measurements/1";

/// Capabilities document schema identifier.
pub const CAPABILITIES_SCHEMA_VERSION: &str = "capabilities/1";

/// Agent response envelope schema identifier.
pub const AGENT_RESPONSE_SCHEMA_VERSION: &str = "agent-response/1";

/// Draw commands schema identifier.
pub const DRAW_COMMANDS_SCHEMA_VERSION: &str = "draw-commands/1";

/// Inline formula fragments schema identifier.
pub const INLINE_FRAGMENTS_SCHEMA_VERSION: &str = "inline-fragments/1";

/// Parsed input response schema identifier.
pub const PARSED_INPUT_SCHEMA_VERSION: &str = "parsed-input/1";

/// Inspection response schema identifier.
pub const INSPECTION_SCHEMA_VERSION: &str = "inspection/1";

/// Validation report schema identifier.
pub const VALIDATION_SCHEMA_VERSION: &str = "validation/1";

/// Neutral speech plan schema identifier.
pub const SPEECH_SCHEMA_VERSION: &str = "speech/1";

/// Versioned TeX input identifier.
pub const TEX_INPUT_VERSION: &str = "tex/1";

/// Versioned AST JSON envelope identifier.
pub const AST_JSON_INPUT_VERSION: &str = "ast-json/1";

/// Compatibility alias for the AST JSON schema identifier.
pub const AST_JSON_SCHEMA_VERSION: &str = AST_JSON_INPUT_VERSION;

/// Versioned MathML input identifier.
pub const MATHML_INPUT_VERSION: &str = "mathml/1";

/// Versioned UnicodeMath input identifier.
pub const UNICODEMATH_INPUT_VERSION: &str = "unicodemath/1";

/// Versioned Typst math input identifier.
pub const TYPST_MATH_INPUT_VERSION: &str = "typst-math/1";

/// Versioned OMML input identifier.
pub const OMML_INPUT_VERSION: &str = "omml/1";

/// Versioned AsciiMath input identifier.
pub const ASCIIMATH_INPUT_VERSION: &str = "asciimath/1";

/// Published public schema entries as `(wire_id, file_name)` pairs.
pub const PUBLIC_SCHEMAS: &[(&str, &str)] = &[
    (MATH_IR_SCHEMA_VERSION, "math-ir-1.json"),
    (DIAGNOSTIC_SCHEMA_VERSION, "diagnostic-1.json"),
    (MODEL_SCHEMA_VERSION, "math-model-1.json"),
    (FONTS_SCHEMA_VERSION, "fonts-1.json"),
    (MEASUREMENTS_SCHEMA_VERSION, "measurements-1.json"),
    (CAPABILITIES_SCHEMA_VERSION, "capabilities-1.json"),
    (AGENT_RESPONSE_SCHEMA_VERSION, "agent-response-1.json"),
    (DRAW_COMMANDS_SCHEMA_VERSION, "draw-commands-1.json"),
    (INLINE_FRAGMENTS_SCHEMA_VERSION, "inline-fragments-1.json"),
    (AST_JSON_INPUT_VERSION, "ast-json-1.json"),
    (SPEECH_SCHEMA_VERSION, "speech-1.json"),
];

/// Returns the versioned input identifier for a format name.
pub fn input_version(format: &str) -> Option<&'static str> {
    match format {
        "tex" => Some(TEX_INPUT_VERSION),
        "ast-json" => Some(AST_JSON_INPUT_VERSION),
        "mathml" => Some(MATHML_INPUT_VERSION),
        "unicodemath" => Some(UNICODEMATH_INPUT_VERSION),
        "typst-math" => Some(TYPST_MATH_INPUT_VERSION),
        "omml" => Some(OMML_INPUT_VERSION),
        "asciimath" => Some(ASCIIMATH_INPUT_VERSION),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_versions_match_format_names() {
        for (format, version) in [
            ("tex", TEX_INPUT_VERSION),
            ("ast-json", AST_JSON_INPUT_VERSION),
            ("mathml", MATHML_INPUT_VERSION),
            ("unicodemath", UNICODEMATH_INPUT_VERSION),
            ("typst-math", TYPST_MATH_INPUT_VERSION),
            ("omml", OMML_INPUT_VERSION),
            ("asciimath", ASCIIMATH_INPUT_VERSION),
        ] {
            assert_eq!(input_version(format), Some(version));
            assert_eq!(version, format!("{format}/1"));
        }
    }

    #[test]
    fn public_schemas_are_unique() {
        let mut names = std::collections::BTreeSet::new();
        for (wire, file) in PUBLIC_SCHEMAS {
            assert!(names.insert(*wire), "duplicate schema {wire}");
            assert!(names.insert(*file), "duplicate schema file {file}");
        }
    }
}
