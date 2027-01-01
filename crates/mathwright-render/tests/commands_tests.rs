//! Draw command conversion tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{Engine, InputFormat, LayoutOptions, LayoutRequestOptions, RequestOptions};
use mathwright_font::FontData;
use mathwright_render::{
    ColorMode, DrawOptions, DrawPaint, DrawUnits, Rect, RenderOptions, scene_to_commands,
    scene_to_commands_with_options,
};
use mathwright_scene::{
    Color, GroupKind, PathCmd, PathItem, RuleItem, SCENE_FORMAT_VERSION, Scene, SceneGroup,
    SceneItem, Stroke,
};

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

fn make_scene(width: f64, ascent: f64, descent: f64, items: Vec<SceneItem>) -> Scene {
    let len = items.len();
    Scene {
        version: SCENE_FORMAT_VERSION,
        width,
        ascent,
        descent,
        items,
        groups: vec![SceneGroup {
            range: 0..len,
            kind: GroupKind::Row,
            tex: None,
        }],
        text_runs: Vec::new(),
    }
}

fn path_numbers(d: &str) -> Vec<f64> {
    d.split(|character: char| !(character.is_ascii_digit() || character == '.' || character == '-'))
        .filter(|token| !token.is_empty())
        .map(|token| token.parse().unwrap())
        .collect()
}

fn path_origin(d: &str) -> (f64, f64) {
    let numbers = path_numbers(d);
    (numbers[0], numbers[1])
}

fn resolved_render_options(px_per_em: f64, default_color: Color) -> RenderOptions {
    RenderOptions {
        px_per_em,
        default_color,
        viewport: None,
        color_mode: ColorMode::Resolved,
    }
}

#[test]
fn fraction_produces_glyph_and_rule_commands() {
    let engine = engine();
    let output = engine
        .layout(r"\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    let opts = resolved_render_options(24.0, Color::rgb(0x11, 0x22, 0x33));
    let commands = scene_to_commands(&output.scene, engine.fonts(), &opts).unwrap();
    assert_eq!(commands.schema_version, "draw-commands/1");
    assert_eq!(commands.units, DrawUnits::Px);
    assert_eq!(commands.paint, DrawPaint::Resolved);
    assert_eq!(commands.px_per_em, Some(24.0));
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
    let opts = resolved_render_options(10.0, Color::rgb(0x11, 0x22, 0x33));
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
    let opts = resolved_render_options(20.0, Color::BLACK);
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
    let bad_opts = resolved_render_options(0.0, Color::BLACK);
    assert!(scene_to_commands(&output.scene, engine.fonts(), &bad_opts).is_err());

    let bad_draw = DrawOptions {
        px_per_em: 0.0,
        ..DrawOptions::default()
    };
    assert!(scene_to_commands_with_options(&output.scene, engine.fonts(), &bad_draw).is_err());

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

#[test]
fn em_geometry_is_scale_independent_and_px_matches_scaled_em() {
    let engine = engine();
    let output = engine
        .layout(r"\frac{a}{b} + x^2", LayoutOptions::default())
        .unwrap();
    let em_base = scene_to_commands_with_options(
        &output.scene,
        engine.fonts(),
        &DrawOptions {
            units: DrawUnits::Em,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    for scale in [16.0, 1000.0] {
        let scaled = scene_to_commands_with_options(
            &output.scene,
            engine.fonts(),
            &DrawOptions {
                px_per_em: scale,
                units: DrawUnits::Em,
                ..DrawOptions::default()
            },
        )
        .unwrap();
        assert_eq!(em_base, scaled, "em paths must not depend on px_per_em");
    }
    assert_eq!(em_base.units, DrawUnits::Em);
    assert_eq!(em_base.paint, DrawPaint::Resolved);
    assert!(em_base.px_per_em.is_none());
    assert!((em_base.width - output.scene.width).abs() < 1e-9);
    assert!((em_base.height - (output.scene.ascent + output.scene.descent)).abs() < 1e-9);
    assert!((em_base.ascent - output.scene.ascent).abs() < 1e-9);
    assert!((em_base.descent - output.scene.descent).abs() < 1e-9);

    for scale in [1.0, 16.0, 1000.0] {
        let px = scene_to_commands_with_options(
            &output.scene,
            engine.fonts(),
            &DrawOptions {
                px_per_em: scale,
                units: DrawUnits::Px,
                ..DrawOptions::default()
            },
        )
        .unwrap();
        assert_eq!(px.units, DrawUnits::Px);
        assert_eq!(px.px_per_em, Some(scale));
        assert!((px.width - em_base.width * scale).abs() < 0.002);
        assert!((px.height - em_base.height * scale).abs() < 0.002);
        assert!((px.ascent - em_base.ascent * scale).abs() < 0.002);
        assert!((px.descent - em_base.descent * scale).abs() < 0.002);
        assert_eq!(px.items.len(), em_base.items.len());
        for (px_item, em_item) in px.items.iter().zip(em_base.items.iter()) {
            let px_numbers = path_numbers(&px_item.d);
            let em_numbers = path_numbers(&em_item.d);
            assert_eq!(px_numbers.len(), em_numbers.len());
            for (px_number, em_number) in px_numbers.iter().zip(em_numbers.iter()) {
                assert!(
                    (px_number - em_number * scale).abs() < 0.002,
                    "px {px_number} != em {em_number} * {scale}"
                );
            }
            match (px_item.stroke_width, em_item.stroke_width) {
                (Some(px_width), Some(em_width)) => {
                    assert!((px_width - em_width * scale).abs() < 0.002);
                }
                (None, None) => {}
                other => panic!("unexpected stroke widths {other:?}"),
            }
        }
    }
}

#[test]
fn baseline_sits_at_y_equals_ascent() {
    let scene = make_scene(
        2.0,
        1.0,
        0.5,
        vec![SceneItem::Rule(RuleItem {
            x: 0.0,
            y_top: 0.0,
            width: 1.0,
            thickness: 0.5,
            color: None,
        })],
    );
    let fonts = mathwright_font::FontSet::new();
    let em = scene_to_commands_with_options(
        &scene,
        &fonts,
        &DrawOptions {
            units: DrawUnits::Em,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    assert_eq!(em.width, 2.0);
    assert_eq!(em.height, 1.5);
    assert_eq!(em.ascent, 1.0);
    assert_eq!(em.descent, 0.5);
    assert_eq!(path_origin(&em.items[0].d), (0.0, 1.0));

    let px = scene_to_commands_with_options(
        &scene,
        &fonts,
        &DrawOptions {
            px_per_em: 16.0,
            units: DrawUnits::Px,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    assert_eq!(px.width, 32.0);
    assert_eq!(px.height, 24.0);
    assert_eq!(px.ascent, 16.0);
    assert_eq!(px.descent, 8.0);
    assert_eq!(path_origin(&px.items[0].d), (0.0, 16.0));
}

#[test]
fn resolved_and_theme_paint_differ_only_in_default_colors() {
    let scene = make_scene(
        2.0,
        1.0,
        0.5,
        vec![
            SceneItem::Rule(RuleItem {
                x: 0.0,
                y_top: 0.5,
                width: 1.0,
                thickness: 0.1,
                color: None,
            }),
            SceneItem::Rule(RuleItem {
                x: 0.0,
                y_top: 0.2,
                width: 1.0,
                thickness: 0.1,
                color: Some(Color::rgb(0xFF, 0x00, 0x00)),
            }),
            SceneItem::Path(PathItem {
                cmds: vec![PathCmd::M(0.0, 0.5), PathCmd::L(1.0, 0.5)],
                fill: None,
                stroke: Some(Stroke {
                    width: 0.1,
                    color: None,
                }),
            }),
            SceneItem::Path(PathItem {
                cmds: vec![PathCmd::M(0.0, 0.2), PathCmd::L(1.0, 0.2)],
                fill: None,
                stroke: Some(Stroke {
                    width: 0.1,
                    color: Some(Color::rgb(0x00, 0xFF, 0x00)),
                }),
            }),
        ],
    );
    let fonts = mathwright_font::FontSet::new();
    let base = DrawOptions {
        px_per_em: 10.0,
        default_color: Color::rgb(0x11, 0x22, 0x33),
        ..DrawOptions::default()
    };
    let resolved = scene_to_commands_with_options(
        &scene,
        &fonts,
        &DrawOptions {
            paint: DrawPaint::Resolved,
            ..base.clone()
        },
    )
    .unwrap();
    assert_eq!(resolved.paint, DrawPaint::Resolved);
    assert_eq!(resolved.items[0].fill.as_deref(), Some("#112233"));
    assert_eq!(resolved.items[1].fill.as_deref(), Some("#ff0000"));
    assert_eq!(resolved.items[2].stroke.as_deref(), Some("#112233"));
    assert_eq!(resolved.items[3].stroke.as_deref(), Some("#00ff00"));

    let theme = scene_to_commands_with_options(
        &scene,
        &fonts,
        &DrawOptions {
            paint: DrawPaint::Theme,
            ..base
        },
    )
    .unwrap();
    assert_eq!(theme.paint, DrawPaint::Theme);
    assert_eq!(theme.items[0].fill.as_deref(), Some("currentColor"));
    assert_eq!(theme.items[1].fill.as_deref(), Some("#ff0000"));
    assert_eq!(theme.items[2].stroke.as_deref(), Some("currentColor"));
    assert_eq!(theme.items[3].stroke.as_deref(), Some("#00ff00"));
    assert_eq!(
        resolved
            .items
            .iter()
            .map(|item| &item.d)
            .collect::<Vec<_>>(),
        theme.items.iter().map(|item| &item.d).collect::<Vec<_>>()
    );
}

#[test]
fn number_formatting_is_deterministic_and_avoids_scientific_notation() {
    let scene = make_scene(
        200000.0,
        1.0,
        0.0,
        vec![SceneItem::Path(PathItem {
            cmds: vec![
                PathCmd::M(-0.0000001, 1.0000001),
                PathCmd::L(123456.789012345, 1.0),
                PathCmd::L(0.5, 1.0),
            ],
            fill: Some(Color::BLACK),
            stroke: None,
        })],
    );
    let fonts = mathwright_font::FontSet::new();
    let commands = scene_to_commands_with_options(
        &scene,
        &fonts,
        &DrawOptions {
            units: DrawUnits::Em,
            precision_digits: 9,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    let d = &commands.items[0].d;
    assert_eq!(d, "M0 0 L123456.789012 0 L0.5 0");
    assert!(!d.contains('e') && !d.contains('E'));
}

#[test]
fn viewport_translates_geometry_and_cull_drops_outside_items() {
    let scene = make_scene(
        10.0,
        2.0,
        1.0,
        vec![
            SceneItem::Rule(RuleItem {
                x: 3.0,
                y_top: 1.5,
                width: 1.0,
                thickness: 0.5,
                color: None,
            }),
            SceneItem::Rule(RuleItem {
                x: 9.0,
                y_top: 1.0,
                width: 0.5,
                thickness: 0.2,
                color: None,
            }),
        ],
    );
    let fonts = mathwright_font::FontSet::new();
    let viewport = Rect {
        x: 2.0,
        y: 0.0,
        width: 4.0,
        height: 2.0,
    };
    let options = DrawOptions {
        px_per_em: 10.0,
        viewport: Some(viewport),
        ..DrawOptions::default()
    };
    assert!(!options.cull);

    let without_cull = scene_to_commands_with_options(&scene, &fonts, &options).unwrap();
    assert_eq!(without_cull.width, 40.0);
    assert_eq!(without_cull.height, 20.0);
    assert_eq!(without_cull.ascent, 20.0);
    assert_eq!(without_cull.descent, 0.0);
    assert_eq!(without_cull.items.len(), 2);
    assert_eq!(path_origin(&without_cull.items[0].d), (10.0, 5.0));
    assert_eq!(path_origin(&without_cull.items[1].d), (70.0, 10.0));

    let culled = scene_to_commands_with_options(
        &scene,
        &fonts,
        &DrawOptions {
            cull: true,
            ..options
        },
    )
    .unwrap();
    assert_eq!(culled.items.len(), 1);
    assert_eq!(path_origin(&culled.items[0].d), (10.0, 5.0));

    let negative = scene_to_commands_with_options(
        &scene,
        &fonts,
        &DrawOptions {
            px_per_em: 10.0,
            viewport: Some(Rect {
                x: -1.0,
                y: -0.5,
                width: 2.0,
                height: 2.0,
            }),
            ..DrawOptions::default()
        },
    )
    .unwrap();
    assert_eq!(negative.width, 20.0);
    assert_eq!(negative.height, 20.0);
    assert_eq!(negative.ascent, 15.0);
    assert_eq!(negative.descent, 5.0);

    let invalid = DrawOptions {
        viewport: Some(Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 1.0,
        }),
        ..DrawOptions::default()
    };
    assert!(scene_to_commands_with_options(&scene, &fonts, &invalid).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn serialized_commands_use_snake_case_fields_without_camel_case_aliases() {
    let engine = engine();
    let output = engine
        .layout(r"\cancel{x}", LayoutOptions::default())
        .unwrap();
    let opts = resolved_render_options(24.0, Color::BLACK);
    let commands = scene_to_commands(&output.scene, engine.fonts(), &opts).unwrap();
    let value = serde_json::to_value(&commands).unwrap();
    assert_eq!(value["schema_version"], "draw-commands/1");
    assert_eq!(value["units"], "px");
    assert_eq!(value["paint"], "resolved");
    assert!(value["px_per_em"].as_f64().is_some());
    assert!(value["width"].as_f64().is_some());
    assert!(value["height"].as_f64().is_some());
    assert!(value["ascent"].as_f64().is_some());
    assert!(value["descent"].as_f64().is_some());
    assert!(value.get("schemaVersion").is_none());
    assert!(value.get("pxPerEm").is_none());
    let items = value["items"].as_array().unwrap();
    let stroke = items
        .iter()
        .find(|item| item.get("stroke").is_some())
        .unwrap();
    assert!(
        stroke
            .get("stroke_width")
            .and_then(|v| v.as_f64())
            .is_some()
    );
    assert!(stroke.get("strokeWidth").is_none());

    let em_theme = scene_to_commands_with_options(
        &output.scene,
        engine.fonts(),
        &DrawOptions {
            units: DrawUnits::Em,
            paint: DrawPaint::Theme,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    let em_value = serde_json::to_value(&em_theme).unwrap();
    assert_eq!(em_value["units"], "em");
    assert_eq!(em_value["paint"], "theme");
    assert!(em_value.get("px_per_em").is_none());
}

#[test]
fn inline_fragment_paths_match_em_draw_commands_for_single_atom() {
    let engine = engine();
    let tex = r"\frac{a+b}{c}";
    let layout_options =
        LayoutRequestOptions::from_request(RequestOptions::new().with_format(InputFormat::Tex));
    let fragments = engine
        .layout_inline_fragments_request(tex.as_bytes(), &layout_options)
        .unwrap();
    assert_eq!(fragments.fragments.len(), 1);
    let fragment = &fragments.fragments[0];
    let layout = engine.layout(tex, LayoutOptions::default()).unwrap();
    let commands = scene_to_commands_with_options(
        &layout.scene,
        engine.fonts(),
        &DrawOptions {
            units: DrawUnits::Em,
            paint: DrawPaint::Theme,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    assert_eq!(fragment.paths.len(), commands.items.len());
    assert!((fragment.width - commands.width).abs() < 1e-9);
    assert!((fragment.ascent - commands.ascent).abs() < 1e-9);
    assert!((fragment.descent - commands.descent).abs() < 1e-9);
    for (path, command) in fragment.paths.iter().zip(commands.items.iter()) {
        assert_eq!(path.d, command.d);
        assert_eq!(path.fill, command.fill);
        assert_eq!(path.stroke, command.stroke);
        assert_eq!(path.stroke_width, command.stroke_width);
    }
}
