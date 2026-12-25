//! Single source of truth for Mathwright contract versions and host operations.
//!
//! Public schemas, input format identifiers, internal format resets and the canonical host operation matrix live here so that capabilities, JSON schemas, documentation checks and tests agree.

#![deny(unsafe_code)]

/// C ABI version exposed by the C header.
pub const C_ABI_VERSION: u32 = 1;

/// Internal Scene wire format version.
pub const SCENE_FORMAT_VERSION: u32 = 1;

/// Internal layout algorithm version.
pub const LAYOUT_VERSION: u32 = 1;

/// Canonical Math IR schema identifier.
pub const MATH_IR_SCHEMA_VERSION: &str = "math-ir/1";

/// Shared diagnostic schema identifier.
pub const DIAGNOSTIC_SCHEMA_VERSION: &str = "diagnostic/1";

/// Public virtual model schema identifier.
pub const MODEL_SCHEMA_VERSION: &str = "math-model/1";

/// Detailed font metrics report schema identifier.
pub const FONT_METRICS_SCHEMA_VERSION: &str = "font-metrics/1";

/// Compact font introspection report schema identifier.
pub const FONTS_SCHEMA_VERSION: &str = "fonts/1";

/// Inline measurement schema identifier.
pub const MEASUREMENTS_SCHEMA_VERSION: &str = "measurements/1";

/// Capabilities document schema identifier.
pub const CAPABILITIES_SCHEMA_VERSION: &str = "capabilities/1";

/// Agent response envelope schema identifier.
pub const AGENT_RESPONSE_SCHEMA_VERSION: &str = "agent-response/1";

/// Draw commands schema identifier.
pub const DRAW_COMMANDS_SCHEMA_VERSION: &str = "draw-commands/1";

/// Editor trace schema identifier.
pub const TRACE_SCHEMA_VERSION: &str = "trace/1";

/// Parsed input response schema identifier.
pub const PARSED_INPUT_SCHEMA_VERSION: &str = "parsed-input/1";

/// Inspection response schema identifier.
pub const INSPECTION_SCHEMA_VERSION: &str = "inspection/1";

/// Validation report schema identifier.
pub const VALIDATION_SCHEMA_VERSION: &str = "validation/1";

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

/// Published public schema entries as `(wire_id, file_name)` pairs.
pub const PUBLIC_SCHEMAS: &[(&str, &str)] = &[
    (MATH_IR_SCHEMA_VERSION, "math-ir-1.json"),
    (DIAGNOSTIC_SCHEMA_VERSION, "diagnostic-1.json"),
    (MODEL_SCHEMA_VERSION, "math-model-1.json"),
    (FONT_METRICS_SCHEMA_VERSION, "font-metrics-1.json"),
    (FONTS_SCHEMA_VERSION, "fonts-1.json"),
    (MEASUREMENTS_SCHEMA_VERSION, "measurements-1.json"),
    (CAPABILITIES_SCHEMA_VERSION, "capabilities-1.json"),
    (AGENT_RESPONSE_SCHEMA_VERSION, "agent-response-1.json"),
    (DRAW_COMMANDS_SCHEMA_VERSION, "draw-commands-1.json"),
    (TRACE_SCHEMA_VERSION, "trace-1.json"),
    (AST_JSON_INPUT_VERSION, "ast-json-1.json"),
];

/// Published stable error and warning codes surfaced by the shared model.
pub const ERROR_CODE_REGISTRY: &[&str] = &[
    "invalid_argument",
    "parse",
    "unsupported",
    "missing_glyph",
    "font",
    "resource_limit",
    "scene",
    "render",
    "internal",
    "ir",
    "frontend",
    "io",
    "unknown_frontend",
    "duplicate_frontend",
    "ir_invalid",
    "ast_json_syntax",
    "ast_json_schema",
    "ast_json_unknown_field",
    "ast_json_unsupported_version",
    "mathml_invalid_content",
    "mathml_missing_attribute",
    "omml_syntax",
    "omml_unsupported",
    "omml_invalid_structure",
    "omml_invalid_property",
    "unicodemath_ir_invalid",
    "typst_ir_invalid",
    "typst_unexpected_dollar",
];

/// Published stable warning and explicit-loss codes surfaced in diagnostics.
pub const WARNING_CODE_REGISTRY: &[&str] = &[
    "layout_warning",
    "text_missing_glyph",
    "style_fallback",
    "unsupported_construct",
    "dropped_attribute",
    "approximated_hint",
    "defaulted_style",
    "text_fallback",
    "extension_ignored",
];

/// Canonical host operations shared by every adapter.
pub const HOST_OPERATIONS: &[&str] = &[
    "version",
    "abiVersion",
    "capabilities",
    "registerFont",
    "registerTextFont",
    "setDefaultMathFont",
    "setDefaultTextFont",
    "setPreamble",
    "requestPreamble",
    "getLimits",
    "setLimits",
    "defaultLimits",
    "resetLimits",
    "limitsProfiles",
    "parse",
    "validate",
    "inspect",
    "measure",
    "layout",
    "sceneMetrics",
    "sceneWarnings",
    "sceneToCommands",
    "renderSvg",
    "renderRgba",
    "renderMathMl",
    "render",
    "hash",
    "fonts",
    "textFontFallbacks",
    "trace",
    "sceneHitTest",
    "sceneSelectionRects",
    "sceneSerialize",
    "sceneDeserialize",
    "clearCache",
    "dispose",
];

/// Operations provided by the core engine before host adapters add outputs.
pub const ENGINE_CORE_OPERATIONS: &[&str] = &[
    "version",
    "capabilities",
    "registerFont",
    "registerTextFont",
    "setDefaultMathFont",
    "setDefaultTextFont",
    "setPreamble",
    "requestPreamble",
    "getLimits",
    "setLimits",
    "defaultLimits",
    "resetLimits",
    "limitsProfiles",
    "parse",
    "validate",
    "inspect",
    "measure",
    "layout",
    "fonts",
    "textFontFallbacks",
    "trace",
    "clearCache",
];

/// Operations exposed by the C ABI and its direct wrappers.
pub const C_ABI_OPERATIONS: &[&str] = &[
    "version",
    "abiVersion",
    "capabilities",
    "registerFont",
    "registerTextFont",
    "setDefaultMathFont",
    "setDefaultTextFont",
    "setPreamble",
    "requestPreamble",
    "getLimits",
    "setLimits",
    "defaultLimits",
    "resetLimits",
    "limitsProfiles",
    "parse",
    "validate",
    "inspect",
    "measure",
    "layout",
    "sceneMetrics",
    "sceneWarnings",
    "sceneToCommands",
    "renderSvg",
    "renderRgba",
    "renderMathMl",
    "fonts",
    "textFontFallbacks",
    "trace",
    "sceneHitTest",
    "sceneSelectionRects",
    "clearCache",
    "dispose",
    "sceneSerialize",
    "sceneDeserialize",
];

/// Operations exposed by the JavaScript hosts on top of the core operations.
pub const JS_HOST_OPERATIONS: &[&str] = &[
    "abiVersion",
    "sceneToCommands",
    "renderSvg",
    "renderRgba",
    "renderMathMl",
    "trace",
    "sceneHitTest",
    "sceneSelectionRects",
];

/// Extra operations exposed only by the OpenHarmony host.
pub const OHOS_OPERATIONS: &[&str] = &["dispose"];

/// Operations exposed by the agent surface shared by CLI and MCP.
pub const AGENT_OPERATIONS: &[&str] = &[
    "version",
    "capabilities",
    "parse",
    "validate",
    "inspect",
    "measure",
    "verify",
];

/// Agent operations available when an output backend feature is enabled.
pub const AGENT_RENDER_OPERATIONS: &[&str] = &["render", "hash"];

/// Sorts operations into the canonical registry order.
pub fn sort_operations(operations: &mut [String]) {
    operations.sort_by_key(|operation| {
        HOST_OPERATIONS
            .iter()
            .position(|known| *known == operation)
            .unwrap_or(usize::MAX)
    });
}

/// Returns the versioned input identifier for a format name.
pub fn input_version(format: &str) -> Option<&'static str> {
    match format {
        "tex" => Some(TEX_INPUT_VERSION),
        "ast-json" => Some(AST_JSON_INPUT_VERSION),
        "mathml" => Some(MATHML_INPUT_VERSION),
        "unicodemath" => Some(UNICODEMATH_INPUT_VERSION),
        "typst-math" => Some(TYPST_MATH_INPUT_VERSION),
        "omml" => Some(OMML_INPUT_VERSION),
        _ => None,
    }
}

/// Returns the versioned input identifier for a canonical operation or schema key.
pub const fn layout_fingerprint_prefix() -> &'static str {
    "layout/1"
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
