//! Draw command conversion tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{Engine, LayoutOptions};
use mathwright_font::FontData;
use mathwright_render::{RenderOptions, scene_to_commands};
use mathwright_scene::Color;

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
    let data: FontData = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

#[test]
fn fraction_produces_glyph_and_rule_commands() {
    let engine = engine();
    let output = engine
        .layout(r"\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    let opts = RenderOptions {
        px_per_em: 24.0,
        default_color: Color::rgb(0x11, 0x22, 0x33),
        viewport: None,
    };
    let commands = scene_to_commands(&output.scene, engine.fonts(), &opts).unwrap();
    assert!((commands.width - output.scene.width * 24.0).abs() < 1e-9);
    assert!(commands.height > 10.0);
    assert_eq!(commands.items.len(), output.scene.items.len());
    assert!(commands.items.iter().all(|item| item.d.starts_with('M')));
    assert!(
        commands
            .items
            .iter()
            .any(|item| item.fill.as_deref() == Some("#112233"))
    );
    let rule = &commands.items[2];
    assert!(rule.d.contains('L'));
    assert!(rule.d.ends_with('Z'));
    assert_eq!(rule.fill.as_deref(), Some("#112233"));
}

#[test]
fn stroke_paths_keep_stroke_width_in_pixels() {
    let engine = engine();
    let output = engine
        .layout(r"\cancel{x} + \sqrt{y}", LayoutOptions::default())
        .unwrap();
    let opts = RenderOptions {
        px_per_em: 10.0,
        default_color: Color::rgb(0x11, 0x22, 0x33),
        viewport: None,
    };
    let commands = scene_to_commands(&output.scene, engine.fonts(), &opts).unwrap();
    assert!(
        commands
            .items
            .iter()
            .any(|item| item.stroke.is_some() && item.fill.is_none())
    );
    let stroke_item = commands
        .items
        .iter()
        .find(|item| item.stroke.is_some())
        .unwrap();
    let width = stroke_item.stroke_width.unwrap();
    assert!(width > 0.2 && width < 2.0, "stroke width = {width}");
    assert_eq!(stroke_item.stroke.as_deref(), Some("#112233"));
}

#[test]
fn new_constructs_emit_expected_fill_stroke_and_rule_commands() {
    let engine = engine();
    let output = engine
        .layout(
            r"\colorbox{#ff0000}{\xcancel{x}} \quad \genfrac{}{}{1pt}{0}{a}{b}",
            LayoutOptions { display: true },
        )
        .unwrap();
    let opts = RenderOptions {
        px_per_em: 20.0,
        default_color: Color::BLACK,
        viewport: None,
    };
    let commands = scene_to_commands(&output.scene, engine.fonts(), &opts).unwrap();
    assert!(
        commands
            .items
            .iter()
            .any(|item| item.fill.as_deref() == Some("#ff0000") && item.stroke.is_none()),
        "colorbox background fill command missing"
    );
    assert_eq!(
        commands
            .items
            .iter()
            .filter(|item| item.stroke.is_some() && item.fill.is_none())
            .count(),
        2,
        "xcancel must emit two stroke commands"
    );
    assert!(
        commands
            .items
            .iter()
            .any(|item| item.fill.as_deref() == Some("#000000") && item.d.matches('L').count() >= 2),
        "genfrac rule command missing"
    );
}

#[test]
fn rejects_invalid_scale_and_missing_glyph() {
    let engine = engine();
    let output = engine
        .layout(r"\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    let bad_opts = RenderOptions {
        px_per_em: 0.0,
        default_color: Color::BLACK,
        viewport: None,
    };
    assert!(scene_to_commands(&output.scene, engine.fonts(), &bad_opts).is_err());

    let mut scene = output.scene.clone();
    scene.items.push(mathwright_scene::SceneItem::Glyph(
        mathwright_scene::GlyphItem {
            font: 9,
            glyph: 1,
            x: 0.0,
            y: 0.0,
            size: 1.0,
            color: None,
        },
    ));
    let opts = RenderOptions::default();
    let error = scene_to_commands(&scene, engine.fonts(), &opts).unwrap_err();
    assert!(error.message().contains("out of range"));
}

#[cfg(feature = "serde")]
#[test]
fn serialized_commands_use_javascript_field_names() {
    let engine = engine();
    let output = engine
        .layout(r"\cancel{x}", LayoutOptions::default())
        .unwrap();
    let opts = RenderOptions {
        px_per_em: 24.0,
        default_color: Color::BLACK,
        viewport: None,
    };
    let commands = scene_to_commands(&output.scene, engine.fonts(), &opts).unwrap();
    let value = serde_json::to_value(&commands).unwrap();
    let items = value["items"].as_array().unwrap();
    let stroke = items
        .iter()
        .find(|item| item.get("stroke").is_some())
        .unwrap();
    assert!(stroke.get("strokeWidth").and_then(|v| v.as_f64()).is_some());
    assert!(stroke.get("stroke_width").is_none());
}
