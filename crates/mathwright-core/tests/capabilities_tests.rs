//! Capabilities and validation contract tests.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use mathwright_core::{
    CAPABILITIES_SCHEMA_VERSION, Engine, InputFormat, Limits, parse_input_format, validate_input,
};

#[test]
fn engine_capabilities_describe_contract_and_limits() {
    let mut engine = Engine::new();
    engine.set_limits(Limits {
        max_input_bytes: 128,
        max_nodes: 64,
        ..Limits::default()
    });
    let capabilities = engine.capabilities();
    assert_eq!(capabilities.schema_version, CAPABILITIES_SCHEMA_VERSION);
    assert_eq!(capabilities.host, "rust");
    assert_eq!(capabilities.inputs.len(), 6);
    let formats: Vec<&str> = capabilities
        .inputs
        .iter()
        .map(|input| input.format.as_str())
        .collect();
    assert_eq!(
        formats,
        [
            "tex",
            "ast-json",
            "mathml",
            "unicodemath",
            "typst-math",
            "omml"
        ]
    );
    assert_eq!(capabilities.schemas.tex, "tex/1");
    assert_eq!(capabilities.schemas.unicode_math, "unicodemath/1");
    assert_eq!(capabilities.schemas.typst_math, "typst-math/1");
    assert_eq!(capabilities.schemas.omml, "omml/1");
    assert_eq!(capabilities.schemas.mathml, "mathml/1");
    assert_eq!(capabilities.internal.scene, 1);
    assert_eq!(capabilities.internal.layout, 1);
    assert_eq!(capabilities.limits.max_input_bytes, 128);
    assert_eq!(capabilities.limits.max_nodes, 64);
    assert_eq!(capabilities.limits.max_pixels, Limits::default().max_pixels);
    assert!(capabilities.deterministic);
    assert!(capabilities.outputs.contains(&"mathml".to_string()));
    for code in ["parse", "resource_limit", "io"] {
        assert!(capabilities.error_codes.iter().any(|item| item == code));
    }
    assert!(
        capabilities
            .warning_codes
            .iter()
            .any(|item| item == "text_missing_glyph")
    );

    let host = engine
        .host_capabilities("wasm-browser")
        .with_output("svg")
        .with_operation("render")
        .with_feature("wasm")
        .with_deviation(
            "wasm-browser",
            "threads",
            "single JS thread",
            "no parallel layout",
        );
    assert_eq!(host.host, "wasm-browser");
    assert_eq!(host.outputs, ["mathml", "svg"]);
    assert_eq!(host.features, ["wasm"]);
    assert_eq!(host.deviations.len(), 1);
    assert_eq!(host.deviations[0].capability, "threads");

    let json = host.to_json().unwrap();
    let decoded: mathwright_core::Capabilities = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, host);
}

#[test]
fn validation_reports_parse_errors_and_warnings() {
    let engine = Engine::new();
    assert_eq!(parse_input_format("auto").unwrap(), InputFormat::Auto);
    assert!(parse_input_format("unknown").is_err());

    let valid = validate_input(&engine, b"x+1", InputFormat::Tex);
    assert!(valid.valid);
    assert_eq!(valid.format.as_deref(), Some("tex"));
    assert!(valid.diagnostics.is_empty());

    let invalid = validate_input(&engine, b"\\frac{", InputFormat::Tex);
    assert!(!invalid.valid);
    assert_eq!(invalid.format.as_deref(), Some("tex"));
    assert_eq!(invalid.diagnostics.len(), 1);
    assert_eq!(invalid.diagnostics[0].code, "parse");
    assert_eq!(invalid.diagnostics[0].stage.as_str(), "input");

    let invalid_json = validate_input(&engine, b"{\"bad\":true}", InputFormat::AstJson);
    assert!(!invalid_json.valid);
    assert_eq!(invalid_json.format.as_deref(), Some("ast-json"));
    assert_eq!(invalid_json.diagnostics[0].stage.as_str(), "input");

    let lossy = validate_input(&engine, "a <= b".as_bytes(), InputFormat::UnicodeMath);
    assert!(lossy.valid);
    assert!(!lossy.diagnostics.is_empty());

    let omml = validate_input(
        &engine,
        br#"<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>"#,
        InputFormat::Omml,
    );
    assert!(omml.valid);
    assert_eq!(omml.format.as_deref(), Some("omml"));
    assert_eq!(parse_input_format("omml-xml").unwrap(), InputFormat::Omml);
}
