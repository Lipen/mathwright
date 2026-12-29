//! Absolute source-region tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{BlockRole, Engine, LayoutOptions, source_regions};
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

#[test]
fn source_regions_use_absolute_scene_geometry_and_keep_nested_blocks() {
    let engine = engine_with_lm();
    let tex = r"\frac{a}{b}^2 + \sqrt{x}";
    let output = engine.layout(tex, LayoutOptions::default()).unwrap();
    let regions = source_regions(&output, engine.fonts()).unwrap();
    assert_eq!(regions.width, output.scene.width);
    assert_eq!(regions.ascent, output.scene.ascent);
    assert_eq!(regions.descent, output.scene.descent);

    let root = output.model.root_block().unwrap();
    let root_ink = root.geometry.ink_bounds.expect("root ink");
    let root_region = regions
        .regions
        .iter()
        .find(|region| region.block_id == root.id)
        .expect("root region");
    assert!((root_region.bounds.left - root_ink.left).abs() < 1e-9);
    assert!((root_region.bounds.right - root_ink.right).abs() < 1e-9);
    assert!((root_region.bounds.bottom - root_ink.bottom).abs() < 1e-9);
    assert!((root_region.bounds.top - root_ink.top).abs() < 1e-9);

    for region in &regions.regions {
        assert!(region.bounds.left <= region.bounds.right);
        assert!(region.bounds.bottom <= region.bounds.top);
        assert!(region.bounds.left >= root_region.bounds.left - 1e-6);
        assert!(region.bounds.right <= root_region.bounds.right + 1e-6);
        assert!(region.bounds.bottom >= root_region.bounds.bottom - 1e-6);
        assert!(region.bounds.top <= root_region.bounds.top + 1e-6);
    }

    let a_start = tex.rfind('a').unwrap();
    let a_span = (a_start, a_start + 1);
    let a_regions: Vec<_> = regions
        .regions
        .iter()
        .filter(|region| (region.span.start, region.span.end) == a_span)
        .collect();
    assert_eq!(a_regions.len(), 2, "row wrapper and atom stay separate");
    assert!(
        a_regions
            .iter()
            .any(|region| region.role == BlockRole::Atom)
    );
    assert!(a_regions.iter().any(|region| region.role == BlockRole::Row));

    let relative_differs_from_absolute = regions.regions.iter().any(|region| {
        let block = output
            .model
            .blocks
            .iter()
            .find(|block| block.id == region.block_id)
            .unwrap();
        block.geometry.ink_bounds.is_some_and(|ink| {
            (ink.left - region.bounds.left).abs() > 1e-6
                || (ink.right - region.bounds.right).abs() > 1e-6
                || (ink.bottom - region.bounds.bottom).abs() > 1e-6
                || (ink.top - region.bounds.top).abs() > 1e-6
        })
    });
    assert!(
        relative_differs_from_absolute,
        "child region bounds must be absolute scene coordinates"
    );

    let x_start = tex.rfind('x').unwrap();
    let x_span = (x_start, x_start + 1);
    let x_region = regions
        .regions
        .iter()
        .find(|region| {
            (region.span.start, region.span.end) == x_span && region.role == BlockRole::Atom
        })
        .expect("x atom region");
    let radical_region = regions
        .regions
        .iter()
        .find(|region| region.role == BlockRole::Radical)
        .expect("radical region");
    assert!(x_region.bounds.left >= radical_region.bounds.left - 1e-6);
    assert!(x_region.bounds.right <= radical_region.bounds.right + 1e-6);
    assert!(x_region.bounds.bottom >= radical_region.bounds.bottom - 1e-6);
    assert!(x_region.bounds.top <= radical_region.bounds.top + 1e-6);
}

#[test]
fn source_regions_reject_invalid_scene_payloads() {
    let engine = engine_with_lm();
    let mut output = engine
        .layout(r"\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    output.scene.version = 0;
    let error = source_regions(&output, engine.fonts()).unwrap_err();
    assert!(
        error.to_string().contains("scene version"),
        "unexpected error: {error}"
    );
}
