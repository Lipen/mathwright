//! Agent-first envelope, artifact, filter and diagnostic contract tests.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright::agent::{
    AGENT_RESPONSE_SCHEMA_VERSION, AgentRenderOptions, ArtifactKind, EngineInfo, InspectionFilter,
    ResponseEnvelope, filter_inspection, render_artifacts, scale_measurements,
};
use mathwright::{Engine, InputFormat, LayoutOptions, Limits, MathwrightError};
use serde_json::Value;

fn engine() -> Engine {
    let path: std::path::PathBuf = [env!("CARGO_MANIFEST_DIR"), "fonts", "latinmodern-math.otf"]
        .iter()
        .collect();
    let data: Arc<[u8]> = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

#[test]
fn version_and_envelope_keep_contract_versions() {
    let info = EngineInfo::current();
    assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    assert!(!info.build_hash.is_empty());
    assert_eq!(info.schemas.math_ir, "math-ir/1");
    assert_eq!(info.schemas.diagnostic, "diagnostic/1");
    assert_eq!(info.schemas.measurements, "measurements/1");

    let envelope =
        ResponseEnvelope::success(serde_json::json!({ "value": 1 }), Vec::new(), Vec::new());
    let json = envelope.to_json_pretty().unwrap();
    let decoded: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded["schema_version"], AGENT_RESPONSE_SCHEMA_VERSION);
    assert_eq!(decoded["ok"], true);
    assert_eq!(decoded["result"]["value"], 1);
    assert!(decoded["artifacts"].as_array().unwrap().is_empty());
    assert_eq!(decoded["engine"]["version"], info.version);
}

#[test]
fn render_artifacts_are_metadata_complete_and_deterministic() {
    let engine = engine();
    let opts = AgentRenderOptions {
        format: InputFormat::Tex,
        display: true,
        px_per_em: 24.0,
        color: None,
    };
    let mut kinds = vec![
        ArtifactKind::Svg,
        ArtifactKind::Pdf,
        ArtifactKind::CanvasCommands,
        ArtifactKind::Mathml,
    ];
    #[cfg(feature = "raster")]
    {
        kinds.push(ArtifactKind::Png);
        kinds.push(ArtifactKind::Rgba);
    }

    let first = render_artifacts(&engine, b"\\frac{a+b}{c}", &opts, &kinds).unwrap();
    let second = render_artifacts(&engine, b"\\frac{a+b}{c}", &opts, &kinds).unwrap();
    assert_eq!(first.artifacts.len(), kinds.len());
    for (left, right) in first.artifacts.iter().zip(&second.artifacts) {
        assert_eq!(left.artifact.sha256, right.artifact.sha256);
        assert_eq!(left.bytes, right.bytes);
        assert_eq!(left.artifact.size, left.bytes.len() as u64);
        assert_eq!(left.artifact.engine_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(left.artifact.sha256.len(), 64);
        assert!(
            left.artifact
                .sha256
                .chars()
                .all(|ch| ch.is_ascii_hexdigit())
        );
    }
    let png = first
        .artifacts
        .iter()
        .find(|item| item.artifact.kind == "png");
    if let Some(png) = png {
        assert!(png.artifact.width.is_some());
        assert!(png.artifact.height.is_some());
    }
}

#[test]
fn inspect_filters_sections_depth_and_lists() {
    let engine = engine();
    let inspection = engine
        .inspect("\\frac{a+b}{c}", LayoutOptions { display: true })
        .unwrap();
    let filter = InspectionFilter {
        sections: vec!["model".to_string(), "diagnostics".to_string()],
        depth: Some(1),
        limit: Some(1),
        offset: 0,
    };
    let value = filter_inspection(&inspection, &filter).unwrap();
    assert!(value.get("document").is_none());
    assert!(value.get("losses").is_none());
    assert!(value.get("model").is_some());
    assert!(value.get("diagnostics").is_some());
    let pagination = value.get("pagination").unwrap();
    assert_eq!(pagination["limit"], 1);
    assert!(pagination["truncated"].as_bool().unwrap());
    let blocks = value["model"]["blocks"].as_array().unwrap();
    assert!(blocks.len() <= 1);
}

#[test]
fn measurements_expose_explicit_units_and_pixels() {
    let engine = engine();
    let measurements = engine
        .measure("\\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    assert_eq!(measurements.units, "em");
    let pixels = scale_measurements(&measurements, 24.0).unwrap();
    assert_eq!(pixels.units, "px");
    assert!((pixels.width - measurements.width * 24.0).abs() < 1e-9);
    assert_eq!(pixels.px_per_em, 24.0);
}

#[test]
fn limit_diagnostics_include_limit_and_actual_values() {
    let mut engine = Engine::new();
    engine.set_limits(Limits {
        max_input_bytes: 4,
        ..Limits::default()
    });
    let error = engine.parse("x+y+z", LayoutOptions::default()).unwrap_err();
    let diagnostic = error.to_diagnostic(Some("tex"));
    assert_eq!(diagnostic.code, "resource_limit");
    let details = diagnostic.details.unwrap();
    assert_eq!(details["limit_name"], "input_bytes");
    assert_eq!(details["limit"], 4);
    assert_eq!(details["actual"], 5);
    assert!(matches!(error, MathwrightError::ResourceLimit { .. }));
}
