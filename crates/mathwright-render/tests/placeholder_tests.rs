//! Host-controlled placeholder composition tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{
    Engine, ErrorKind, InputFormat, LayoutOptions, MEASUREMENTS_SCHEMA_VERSION, RequestOptions,
};
use mathwright_font::FontData;
use mathwright_render::{DrawOptions, DrawPaint, DrawUnits, scene_to_commands_with_options};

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

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-12
}

#[test]
fn host_placeholder_composes_measurements_and_draw_commands() {
    let engine = engine();
    let tex = r"\frac{a+b}{c}^2";
    let layout_options = LayoutOptions { display: true };

    let measurements = engine.measure(tex, layout_options).unwrap();
    let output = engine.layout(tex, layout_options).unwrap();
    let commands = scene_to_commands_with_options(
        &output.scene,
        engine.fonts(),
        &DrawOptions {
            units: DrawUnits::Em,
            paint: DrawPaint::Theme,
            ..DrawOptions::default()
        },
    )
    .unwrap();

    assert_eq!(measurements.schema_version, MEASUREMENTS_SCHEMA_VERSION);
    assert_eq!(measurements.units, "em");
    assert!(close(measurements.baseline, measurements.ascent));
    assert!(close(
        measurements.height,
        measurements.ascent + measurements.descent
    ));

    assert!(close(output.scene.width, measurements.width));
    assert!(close(output.scene.ascent, measurements.ascent));
    assert!(close(output.scene.descent, measurements.descent));

    assert_eq!(commands.schema_version, "draw-commands/1");
    assert_eq!(commands.units, DrawUnits::Em);
    assert_eq!(commands.paint, DrawPaint::Theme);
    assert!(commands.px_per_em.is_none());
    assert!(close(commands.width, measurements.width));
    assert!(close(commands.ascent, measurements.ascent));
    assert!(close(commands.descent, measurements.descent));
    assert!(close(
        commands.height,
        measurements.ascent + measurements.descent
    ));

    assert!(!commands.items.is_empty());
    for item in &commands.items {
        assert!(item.d.starts_with('M'));
        assert!(
            item.fill.as_deref() == Some("currentColor")
                || item.stroke.as_deref() == Some("currentColor"),
            "default paint must stay theme-controlled"
        );
    }

    let px = scene_to_commands_with_options(
        &output.scene,
        engine.fonts(),
        &DrawOptions {
            px_per_em: 32.0,
            units: DrawUnits::Px,
            paint: DrawPaint::Theme,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    assert!(close(px.width, commands.width * 32.0));
    assert!(close(px.ascent, commands.ascent * 32.0));
    assert!(close(px.descent, commands.descent * 32.0));
    assert_eq!(px.px_per_em, Some(32.0));

    // Draw commands own all geometry and do not borrow fonts or engine state.
    drop(output);
    drop(engine);
    assert!(!commands.items.is_empty());
}

#[test]
fn host_placeholder_reuses_cache_and_propagates_errors() {
    let mut engine = engine();
    let tex = r"\frac{a+b}{c}";
    engine.clear_cache();
    assert_eq!(engine.cache_len(), 0);

    let measured = engine.measure(tex, LayoutOptions::default()).unwrap();
    assert_eq!(engine.cache_len(), 1);
    let laid_out = engine.layout(tex, LayoutOptions::default()).unwrap();
    assert_eq!(engine.cache_len(), 1);
    assert_eq!(measured.width, laid_out.scene.width);

    let parsed = engine
        .parse_request(tex.as_bytes(), &RequestOptions::new())
        .unwrap();
    let inspected = engine.inspect(tex, LayoutOptions::default()).unwrap();
    let validated = engine.validate_request(tex.as_bytes(), &RequestOptions::new());
    assert_eq!(parsed.format, InputFormat::Tex);
    assert!(!inspected.model.blocks.is_empty());
    assert!(validated.valid);
    assert_eq!(
        engine.measure(tex, LayoutOptions::default()).unwrap(),
        measured
    );

    let parse_error = engine
        .measure(r"\frac{", LayoutOptions::default())
        .unwrap_err();
    assert_eq!(parse_error.kind(), ErrorKind::Parse);
    assert_eq!(parse_error.code(), "parse");

    engine.set_limits(mathwright_core::Limits {
        max_input_bytes: 1,
        ..mathwright_core::Limits::default()
    });
    let limit_error = engine.measure("x+1", LayoutOptions::default()).unwrap_err();
    assert_eq!(limit_error.kind(), ErrorKind::ResourceLimit);
    assert_eq!(limit_error.code(), "resource_limit");
}

#[cfg(feature = "serde")]
#[test]
fn host_placeholder_json_contains_only_path_and_paint_fields() {
    let engine = engine();
    let output = engine
        .layout(r"\frac{a+b}{c}", LayoutOptions::default())
        .unwrap();
    let commands = scene_to_commands_with_options(
        &output.scene,
        engine.fonts(),
        &DrawOptions {
            units: DrawUnits::Em,
            paint: DrawPaint::Theme,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    let value = serde_json::to_value(&commands).unwrap();
    assert_eq!(value["schema_version"], "draw-commands/1");
    assert_eq!(value["units"], "em");
    assert_eq!(value["paint"], "theme");
    assert!(value["px_per_em"].is_null());
    for item in value["items"].as_array().unwrap() {
        let fields = item.as_object().unwrap();
        assert!(fields.contains_key("d"));
        assert!(fields.get("glyph").is_none());
        assert!(fields.get("font").is_none());
        assert!(fields.get("glyph_id").is_none());
        assert!(fields.get("FontSet").is_none());
        assert!(
            fields
                .keys()
                .all(|key| ["d", "fill", "stroke", "stroke_width"].contains(&key.as_str()))
        );
    }
}
