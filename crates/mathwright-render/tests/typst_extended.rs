//! Canvas command regression test for the extended Typst math subset.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{Engine, InputFormat, LayoutOptions};
use mathwright_font::FontData;
use mathwright_render::{ColorMode, RenderOptions, scene_to_commands};
use mathwright_scene::Color;

const TYPST_FORMULA: &str = "attach(x, t: a, b: c, tl: 1, tr: 2, bl: 3, br: 4) + cancel(x, length: #200%, cross: #true, stroke: #ff0000) + overbracket(a + b) + a mid(|) b + mat(augment: #1, gap: #0.5em, 1, 2; 3, 4) + #text(fill: #2563eb, x^2)";

fn engine() -> Engine {
    let path: PathBuf = [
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
fn typst_extended_formula_matches_canvas_golden() {
    let engine = engine();
    let output = engine
        .layout_with_format(
            TYPST_FORMULA,
            InputFormat::TypstMath,
            LayoutOptions { display: true },
        )
        .unwrap();
    assert!(output.warnings.is_empty(), "{:?}", output.warnings);
    let options = RenderOptions {
        px_per_em: 24.0,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    let commands = scene_to_commands(&output.scene, engine.fonts(), &options).unwrap();
    let json = format!("{commands:#?}\n");
    let golden_path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "golden",
        "typst_extended_commands.txt",
    ]
    .iter()
    .collect();
    let expected = std::fs::read_to_string(&golden_path).unwrap();
    assert_eq!(json, expected);
}
