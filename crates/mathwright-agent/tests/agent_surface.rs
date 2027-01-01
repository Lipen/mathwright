//! Agent-first envelope, artifact, filter and diagnostic contract tests.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

#[cfg(not(any(feature = "svg", feature = "pdf", feature = "raster")))]
use mathwright_agent::capabilities_for_host;
use mathwright_agent::{AGENT_RESPONSE_SCHEMA_VERSION, EngineInfo, ResponseEnvelope};
#[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
use mathwright_agent::{AgentRenderOptions, ArtifactKind, render_artifacts};
#[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
use mathwright_core::InputFormat;
use mathwright_core::{
    Engine, InspectionFilter, LayoutOptions, Limits, MathwrightError, filter_inspection,
    scale_measurements,
};
use serde_json::Value;

fn engine() -> Engine {
    let path: std::path::PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "fonts",
        "latinmodern-math.otf",
    ]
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

#[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
#[test]
fn render_artifacts_are_metadata_complete_and_deterministic() {
    let engine = engine();
    let opts = AgentRenderOptions {
        format: InputFormat::Tex,
        display: true,
        px_per_em: 24.0,
        color: None,
        pdf_text: false,
        preamble: None,
        limits: None,
        wrap: None,
    };
    let mut kinds = Vec::new();
    #[cfg(feature = "svg")]
    kinds.push(ArtifactKind::Svg);
    #[cfg(feature = "pdf")]
    kinds.push(ArtifactKind::Pdf);
    #[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
    {
        kinds.push(ArtifactKind::CanvasCommands);
        kinds.push(ArtifactKind::Mathml);
    }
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

#[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
#[test]
fn render_artifacts_apply_request_options_and_color_modes() {
    use mathwright_agent::render_artifacts;
    use mathwright_scene::Color;

    let engine = engine();
    let defaults = AgentRenderOptions {
        format: InputFormat::Tex,
        display: false,
        px_per_em: 24.0,
        color: None,
        pdf_text: false,
        preamble: Some("\\newcommand{\\R}{\\mathbb{R}}".to_string()),
        limits: None,
        wrap: None,
    };
    let kinds = [ArtifactKind::CanvasCommands];
    let output = render_artifacts(&engine, b"\\R", &defaults, &kinds).unwrap();
    let commands: Value = serde_json::from_slice(&output.artifacts[0].bytes).unwrap();
    assert_eq!(commands["schema_version"], "draw-commands/1");
    assert_eq!(commands["units"], "px");
    assert_eq!(commands["paint"], "theme");
    assert!(commands["px_per_em"].as_f64().is_some());
    assert!(commands.get("pxPerEm").is_none());

    let plain = AgentRenderOptions {
        preamble: None,
        ..defaults.clone()
    };
    assert_eq!(plain.format, InputFormat::Tex);
    assert!(
        render_artifacts(&engine, b"\\R", &plain, &kinds).is_err(),
        "request-scoped preamble must not persist on the engine"
    );

    let limited = AgentRenderOptions {
        limits: Some(Limits {
            max_input_bytes: 2,
            ..Limits::default()
        }),
        ..defaults.clone()
    };
    let error = render_artifacts(&engine, b"\\R", &limited, &kinds).unwrap_err();
    assert!(matches!(error, MathwrightError::ResourceLimit { .. }));
    assert_eq!(
        engine.limits().max_input_bytes,
        Limits::default().max_input_bytes
    );

    let colored = AgentRenderOptions {
        color: Some(Color::rgb(255, 0, 0)),
        ..plain.clone()
    };
    let mut colored_kinds = vec![ArtifactKind::CanvasCommands];
    #[cfg(feature = "svg")]
    colored_kinds.push(ArtifactKind::Svg);
    let colored = render_artifacts(&engine, b"x", &colored, &colored_kinds).unwrap();
    let commands_artifact = colored
        .artifacts
        .iter()
        .find(|artifact| artifact.artifact.kind == "canvas-commands")
        .unwrap();
    let commands: Value = serde_json::from_slice(&commands_artifact.bytes).unwrap();
    assert_eq!(commands["paint"], "resolved");
    assert!(
        commands["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["fill"] == "#ff0000" || item["stroke"] == "#ff0000")
    );
    #[cfg(feature = "svg")]
    {
        let svg = colored
            .artifacts
            .iter()
            .find(|artifact| artifact.artifact.kind == "svg")
            .unwrap();
        assert!(std::str::from_utf8(&svg.bytes).unwrap().contains("#ff0000"));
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

#[cfg(not(any(feature = "svg", feature = "pdf", feature = "raster")))]
#[test]
fn capabilities_omit_render_without_backend_features() {
    let engine = Engine::new();
    let capabilities = capabilities_for_host(&engine, "test");
    assert!(capabilities.outputs.contains(&"mathml".to_string()));
    assert!(capabilities.outputs.contains(&"json".to_string()));
    assert!(!capabilities.outputs.contains(&"svg".to_string()));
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
    let details = diagnostic.details.as_ref().expect("limit details");
    assert_eq!(
        details.get("limit_name").and_then(|value| value.as_str()),
        Some("input_bytes")
    );
    assert_eq!(
        details.get("limit").and_then(|value| value.as_u64()),
        Some(4)
    );
    assert_eq!(
        details.get("actual").and_then(|value| value.as_u64()),
        Some(5)
    );
    assert!(matches!(error, MathwrightError::ResourceLimit { .. }));
}

#[cfg(any(feature = "svg", feature = "pdf", feature = "raster"))]
#[test]
fn render_artifacts_wrap_display_rows_without_request_limits() {
    let engine = engine();
    let formula = br"\sum_{k=1}^{n}\frac{\alpha_k \beta_k}{\gamma_k + \delta_k} = \frac{\sum_{k=1}^{n}\alpha_k \beta_k}{1 + \sum_{k=1}^{n}\gamma_k \delta_k} + \frac{\sum_{j=1}^{m}\lambda_j \mu_j}{\sum_{j=1}^{m}\rho_j \sigma_j}";
    let plain_options = AgentRenderOptions {
        display: true,
        wrap: None,
        ..AgentRenderOptions::default()
    };
    let wrapped_options = AgentRenderOptions {
        wrap: Some(mathwright_core::WrapOptions::from_em(16.0).unwrap()),
        ..plain_options.clone()
    };
    let kinds = [ArtifactKind::CanvasCommands];
    let plain = render_artifacts(&engine, formula, &plain_options, &kinds).unwrap();
    let wrapped = render_artifacts(&engine, formula, &wrapped_options, &kinds).unwrap();
    assert!(wrapped.width < plain.width);
    assert!(wrapped.ascent + wrapped.descent > plain.ascent + plain.descent);
}
