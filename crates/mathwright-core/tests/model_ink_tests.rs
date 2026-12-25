//! Virtual model baseline and ink bounds contract tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{BlockRole, Engine, LayoutOptions};
use mathwright_font::FontData;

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
    let data: FontData = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

fn layout(engine: &Engine, tex: &str, display: bool) -> mathwright_core::LayoutOutput {
    engine
        .layout(tex, LayoutOptions { display })
        .unwrap_or_else(|error| panic!("layout failed for {tex:?}: {error}"))
}

#[test]
fn virtual_model_has_no_baseline_field_in_json() {
    let engine = engine_with_lm();
    let output = layout(&engine, r"\frac{a}{b}", true);
    let json = output.model.to_json_pretty().unwrap();
    assert!(!json.contains("\"baseline\""));
    let decoded = mathwright_model::VirtualModel::from_json(&json).unwrap();
    assert_eq!(decoded, output.model);
}

#[test]
fn model_ink_bounds_match_scene_ink_for_common_constructs() {
    let engine = engine_with_lm();
    for (tex, role) in [
        (r"\frac{a}{b}", BlockRole::Fraction),
        (r"x^2", BlockRole::Script),
        (r"\sqrt{x}", BlockRole::Radical),
        (r"\begin{pmatrix}a&b\\c&d\end{pmatrix}", BlockRole::Grid),
        (r"\text{office}", BlockRole::Text),
        (r"\hat{x}", BlockRole::Accent),
        (r"\left(x\right)", BlockRole::Delimiter),
    ] {
        let output = layout(&engine, tex, true);
        let root = output.model.root_block().unwrap();
        assert!(
            root.geometry.ink_bounds.is_some(),
            "root ink missing for {tex}"
        );
        let target = output
            .model
            .blocks
            .iter()
            .find(|block| block.role == role)
            .unwrap_or_else(|| panic!("missing {role:?} block for {tex}"));
        assert!(
            target.geometry.ink_bounds.is_some(),
            "{role:?} ink missing for {tex}"
        );
        for block in &output.model.blocks {
            if let Some(ink) = block.geometry.ink_bounds {
                assert!(ink.left.is_finite() && ink.right.is_finite());
                assert!(ink.bottom.is_finite() && ink.top.is_finite());
                assert!(ink.left <= ink.right && ink.bottom <= ink.top);
            }
        }
    }

    for tex in ["", r"\,"] {
        let output = layout(&engine, tex, false);
        for block in &output.model.blocks {
            assert!(
                block.geometry.ink_bounds.is_none(),
                "inkless formula {tex:?} produced ink for block {}",
                block.id
            );
        }
    }

    let phantom = layout(&engine, r"\phantom{x}", false);
    assert!(
        phantom
            .model
            .blocks
            .iter()
            .all(|block| block.geometry.ink_bounds.is_none())
    );
}

#[test]
fn measurements_use_ascent_baseline_and_scene_ink() {
    let engine = engine_with_lm();
    let measurements = engine
        .measure(r"\frac{a}{b}", LayoutOptions { display: true })
        .unwrap();
    assert_eq!(measurements.schema_version, "measurements/1");
    assert_eq!(measurements.units, "em");
    assert_eq!(measurements.baseline, measurements.ascent);
    let ink = measurements.ink_bounds.expect("fraction ink bounds");
    assert!(ink.left <= ink.right && ink.bottom <= ink.top);
    assert!(ink.top > 0.0 && ink.bottom < 0.0);

    let output = layout(&engine, r"\frac{a}{b}", true);
    assert_eq!(
        ink,
        output
            .model
            .root_block()
            .unwrap()
            .geometry
            .ink_bounds
            .unwrap()
    );

    let empty = engine.measure("", LayoutOptions::default()).unwrap();
    assert_eq!(empty.baseline, empty.ascent);
    assert!(empty.ink_bounds.is_none());
}
