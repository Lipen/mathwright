//! Request-scoped limits, preamble and profile contract tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{
    Engine, InputFormat, LayoutOptions, LayoutRequestOptions, Limits, LimitsProfile,
    MathwrightError, RequestOptions,
};

fn engine_with_lm() -> Engine {
    let path: std::path::PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "fonts",
        "latinmodern-math.otf",
    ]
    .iter()
    .collect();
    let data: mathwright_font::FontData = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

#[test]
fn named_profiles_are_distinct_and_available_in_capabilities() {
    let defaults = Limits::for_profile(LimitsProfile::Default);
    let untrusted = Limits::for_profile(LimitsProfile::Untrusted);
    assert_eq!(defaults, Limits::default());
    assert!(untrusted.max_scene_items < defaults.max_scene_items);
    assert!(untrusted.max_nodes < defaults.max_nodes);
    assert!(untrusted.max_output_bytes < defaults.max_output_bytes);
    assert!(untrusted.max_pixels < defaults.max_pixels);

    let mut engine = Engine::new();
    engine.set_limits_profile(LimitsProfile::Untrusted);
    assert_eq!(engine.limits(), &untrusted);
    engine.reset_limits();
    assert_eq!(engine.limits(), &defaults);

    let capabilities = engine.capabilities();
    assert_eq!(capabilities.schema_version, "capabilities/1");
    let names: Vec<&str> = capabilities
        .limits_profiles
        .iter()
        .map(|profile| profile.name.as_str())
        .collect();
    assert_eq!(names, ["default", "untrusted"]);
    assert_eq!(
        capabilities.schemas.tex,
        mathwright_contract::TEX_INPUT_VERSION
    );
    assert_eq!(
        capabilities.schemas.draw_commands,
        mathwright_contract::DRAW_COMMANDS_SCHEMA_VERSION
    );
}

#[test]
fn request_limits_override_is_scoped_and_reports_typed_limit_fields() {
    let engine = engine_with_lm();
    let original = engine.limits().clone();
    let strict = RequestOptions::new().with_limits(Limits {
        max_input_bytes: 2,
        ..Limits::default()
    });
    let error = engine
        .layout_request(
            "x+y".as_bytes(),
            &LayoutRequestOptions::from_request(strict.clone()),
        )
        .unwrap_err();
    let info = error.info(Some("tex"));
    assert_eq!(info.kind, mathwright_core::ErrorKind::ResourceLimit);
    let limit = info.limit().expect("limit details");
    assert_eq!(limit.name, "input_bytes");
    assert_eq!(limit.limit, Some(2));
    assert_eq!(limit.actual, Some(3));
    assert_eq!(engine.limits(), &original);

    let report = engine.validate_request("x+y".as_bytes(), &strict);
    assert!(!report.valid);
    assert_eq!(report.schema_version, "validation/1");
    let diagnostic = &report.diagnostics[0];
    let details = diagnostic.details.as_ref().expect("limit details");
    assert_eq!(
        details.get("limit_name").and_then(|value| value.as_str()),
        Some("input_bytes")
    );
    assert_eq!(
        details.get("limit").and_then(|value| value.as_u64()),
        Some(2)
    );
    assert_eq!(
        details.get("actual").and_then(|value| value.as_u64()),
        Some(3)
    );

    let ok = engine
        .layout_request("x+y".as_bytes(), &LayoutRequestOptions::new())
        .unwrap();
    assert_eq!(
        ok.scene.width,
        engine
            .layout("x+y", LayoutOptions::default())
            .unwrap()
            .scene
            .width
    );
}

#[test]
fn request_preamble_is_compiled_per_call_and_tagged_as_preamble_source() {
    let engine = engine_with_lm();
    let with_macro = RequestOptions::new().with_preamble(r"\newcommand{\vx}{x}");
    let output = engine
        .layout_request(
            r"\vx + 1".as_bytes(),
            &LayoutRequestOptions::from_request(with_macro.clone()),
        )
        .unwrap();
    assert!(!output.scene.items.is_empty());
    assert!(engine.preamble().is_empty());
    assert!(engine.layout(r"\vx + 1", LayoutOptions::default()).is_err());

    let broken = RequestOptions::new().with_preamble(r"\newcommand{\vx}");
    let error = engine.parse_request(b"x", &broken).unwrap_err();
    match error {
        MathwrightError::Frontend {
            format, details, ..
        } => {
            assert_eq!(format.as_deref(), Some("tex"));
            let details = details.expect("preamble details");
            assert_eq!(
                details.get("source").and_then(|v| v.as_str()),
                Some("preamble")
            );
        }
        other => panic!("expected preamble frontend error, got {other:?}"),
    }
}

#[test]
fn strict_request_limits_do_not_reuse_a_looser_cached_layout() {
    let engine = engine_with_lm();
    let expression = (0..20)
        .map(|index| format!("x_{index}"))
        .collect::<Vec<_>>()
        .join("+");
    let loose = RequestOptions::new().with_limits(Limits {
        max_nodes: 10_000,
        ..Limits::default()
    });
    engine
        .layout_request(
            expression.as_bytes(),
            &LayoutRequestOptions::from_request(loose.clone()),
        )
        .unwrap();
    assert_eq!(engine.cache_len(), 1);
    let strict = RequestOptions::new().with_limits(Limits {
        max_nodes: 5,
        ..Limits::default()
    });
    let error = engine
        .layout_request(
            expression.as_bytes(),
            &LayoutRequestOptions::from_request(strict.clone()),
        )
        .unwrap_err();
    assert!(matches!(error, MathwrightError::ResourceLimit { .. }));
    assert_eq!(engine.cache_len(), 1);
}

#[test]
fn zero_cache_entries_is_a_literal_limit() {
    let engine = engine_with_lm();
    let no_cache = RequestOptions::new().with_limits(Limits {
        max_cache_entries: 0,
        ..Limits::default()
    });
    engine
        .layout_request(b"x", &LayoutRequestOptions::from_request(no_cache.clone()))
        .unwrap();
    assert_eq!(engine.cache_len(), 0);
    engine
        .layout_request(b"x", &LayoutRequestOptions::new())
        .unwrap();
    assert_eq!(engine.cache_len(), 1);
}

#[test]
fn validate_first_repair_cycle_reports_code_stage_and_position() {
    let engine = engine_with_lm();
    let request = RequestOptions::new().with_format(InputFormat::Tex);
    let report = engine.validate_request(br"a + \unknowncommand", &request);
    assert!(!report.valid);
    let diagnostic = &report.diagnostics[0];
    assert_eq!(diagnostic.code, "unsupported");
    assert_eq!(
        diagnostic
            .details
            .as_ref()
            .and_then(|details| details.get("command"))
            .and_then(|value| value.as_str()),
        Some("unknowncommand")
    );
    assert_eq!(diagnostic.stage, mathwright_core::DiagnosticStage::Input);
    assert_eq!(diagnostic.span.map(|span| span.start), Some(4));
    assert_eq!(diagnostic.line, Some(1));
    assert_eq!(diagnostic.column, Some(5));

    let fixed = engine.validate_request(b"a + b", &request);
    assert!(fixed.valid);
    assert_eq!(fixed.format.as_deref(), Some("tex"));
}
