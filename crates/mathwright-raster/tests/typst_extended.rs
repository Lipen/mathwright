//! Raster regression test for the extended Typst math subset.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{Engine, InputFormat, LayoutOptions};
use mathwright_font::FontData;
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{ColorMode, RenderOptions, render_scene};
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
fn typst_extended_formula_matches_raster_golden() {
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
    let image = render_scene(
        &output.scene,
        engine.fonts(),
        RasterBackend::new(RasterOptions::default()),
        &options,
    )
    .unwrap();
    let golden_path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "golden",
        "typst_extended.png",
    ]
    .iter()
    .collect();
    let file = std::fs::File::open(&golden_path).unwrap();
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0u8; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    buffer.truncate(info.buffer_size());
    assert_eq!(image.width, info.width);
    assert_eq!(image.height, info.height);
    assert_eq!(image.data.len(), buffer.len());
    let total_pixels = u64::from(image.width) * u64::from(image.height);
    let allowed = (((total_pixels as f64) * 0.001).floor() as u64).max(1);
    let mut differing = 0u64;
    for (actual, expected) in image
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .zip(buffer.as_chunks::<4>().0.iter())
    {
        let channel_diff = actual
            .iter()
            .zip(expected.iter())
            .map(|(a, b)| u16::from(*a).abs_diff(u16::from(*b)))
            .max()
            .unwrap_or(0);
        if channel_diff > 2 {
            differing += 1;
        }
    }
    assert!(
        differing <= allowed,
        "{differing} pixels differ beyond {allowed}"
    );
}
