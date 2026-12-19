//! Non-agent facade capabilities remain available without render backends.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright::{
    Engine, InputFormat, InspectionFilter, LayoutOptions, filter_inspection, scale_measurements,
    verify_bytes,
};

#[test]
fn facade_exposes_backend_independent_helpers() {
    let path: std::path::PathBuf = [env!("CARGO_MANIFEST_DIR"), "fonts", "latinmodern-math.otf"]
        .iter()
        .collect();
    let data: Arc<[u8]> = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();

    let measurements = engine
        .measure("\\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    assert_eq!(measurements.units, "em");
    let pixels = scale_measurements(&measurements, 24.0).unwrap();
    assert_eq!(pixels.units, "px");

    let inspection = engine
        .inspect("\\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    let filtered = filter_inspection(
        &inspection,
        &InspectionFilter {
            sections: vec!["model".to_string()],
            depth: Some(1),
            limit: Some(2),
            offset: 0,
        },
    )
    .unwrap();
    assert!(filtered.get("model").is_some());
    assert!(filtered.get("document").is_none());

    let report = verify_bytes(&engine, b"\\frac{a}{b}", InputFormat::Tex, false, false);
    assert!(report.ok());
    assert_eq!(report.deterministic, Some(true));
}
