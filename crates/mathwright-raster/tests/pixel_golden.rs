//! Pixel golden tests for the raster backend.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{Engine, LayoutOptions};
use mathwright_font::{FontData, MathwrightError};
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{ColorMode, RenderOptions, render_scene};
use mathwright_scene::Color;

const CASES: &[(&str, &str, bool, f64)] = &[
    (
        "quadratic",
        r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
        true,
        24.0,
    ),
    ("fraction", r"\frac{a+b}{c}", false, 32.0),
    ("integral", r"\int_0^1 x^2 \, dx = \frac{1}{3}", true, 20.0),
    (
        "colorbox_cancel",
        r"\colorbox{#ffd166}{\xcancel{x}}",
        false,
        24.0,
    ),
    (
        "cfrac_middle",
        r"\cfrac[l]{a+b}{c} \quad \left( \frac{a}{b} \middle| \frac{c}{d} \right)",
        true,
        20.0,
    ),
];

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

fn golden_dir() -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests", "golden"]
        .iter()
        .collect()
}

fn decode_png(path: &PathBuf) -> (u32, u32, Vec<u8>) {
    let file = std::fs::File::open(path)
        .unwrap_or_else(|error| panic!("cannot open {}: {error}", path.display()));
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().unwrap();
    let mut buffer = vec![0u8; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    buffer.truncate(info.buffer_size());
    (info.width, info.height, buffer)
}

#[test]
fn raster_matches_pixel_golden_within_tolerance() {
    let engine = engine();
    for (name, tex, display, px_per_em) in CASES {
        let output = engine
            .layout(tex, LayoutOptions { display: *display })
            .unwrap();
        let opts = RenderOptions {
            px_per_em: *px_per_em,
            default_color: Color::BLACK,
            viewport: None,
            color_mode: ColorMode::Resolved,
        };
        let image = render_scene(
            &output.scene,
            engine.fonts(),
            RasterBackend::new(RasterOptions::default()),
            &opts,
        )
        .unwrap();
        let golden_path = golden_dir().join(format!("{name}.png"));
        let (golden_width, golden_height, golden) = decode_png(&golden_path);
        assert_eq!(image.width, golden_width, "{name} width");
        assert_eq!(image.height, golden_height, "{name} height");
        assert_eq!(image.data.len(), golden.len(), "{name} byte length");
        let total_pixels = (image.width as u64) * (image.height as u64);
        let allowed = ((total_pixels as f64) * 0.001).floor() as u64;
        let allowed = allowed.max(1);
        let mut differing_pixels = 0u64;
        for (actual, expected) in image
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .zip(golden.as_chunks::<4>().0.iter())
        {
            let channel_diff = actual
                .iter()
                .zip(expected.iter())
                .map(|(a, b)| u16::from(*a).abs_diff(u16::from(*b)))
                .max()
                .unwrap_or(0);
            if channel_diff > 2 {
                differing_pixels += 1;
            }
        }
        assert!(
            differing_pixels <= allowed,
            "{name}: {differing_pixels} pixels differ beyond tolerance (allowed {allowed})"
        );
        // Also verify no pixel exceeds the per-channel delta of 2 by more than the allowed fraction, and that the image is non-empty.
        assert!(
            image
                .data
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] > 0)
        );
    }
}

#[test]
fn raster_renders_new_constructs_with_expected_colors() {
    let engine = engine();
    let output = engine
        .layout(
            r"\colorbox{#ff0000}{\xcancel{x}} \quad \left( a \middle| b \right) \quad \cfrac[l]{a}{b}",
            LayoutOptions { display: true },
        )
        .unwrap();
    let opts = RenderOptions {
        px_per_em: 24.0,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    let image = render_scene(
        &output.scene,
        engine.fonts(),
        RasterBackend::new(RasterOptions::default()),
        &opts,
    )
    .unwrap();
    assert!(image.width > 20);
    assert!(image.height > 20);
    let pixels = image.data.as_chunks::<4>().0;
    assert!(
        pixels
            .iter()
            .any(|pixel| pixel[0] > 200 && pixel[1] < 40 && pixel[2] < 40 && pixel[3] > 200)
    );
    assert!(
        pixels
            .iter()
            .any(|pixel| pixel[3] > 200 && pixel[0] < 80 && pixel[1] < 80 && pixel[2] < 80)
    );
    assert!(pixels.iter().filter(|pixel| pixel[3] > 0).count() > 50);
}

#[test]
fn raster_respects_dimension_and_pixel_limits() {
    let engine = engine();
    let output = engine
        .layout(r"\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    let opts = RenderOptions {
        px_per_em: 100.0,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    let options = RasterOptions {
        max_dimension_px: 64,
        ..RasterOptions::default()
    };
    let error = render_scene(
        &output.scene,
        engine.fonts(),
        RasterBackend::new(options),
        &opts,
    )
    .unwrap_err();
    assert!(error.message().contains("dimension"), "{error}");

    let options = RasterOptions {
        max_pixels: 16,
        ..RasterOptions::default()
    };
    let error = render_scene(
        &output.scene,
        engine.fonts(),
        RasterBackend::new(options),
        &opts,
    )
    .unwrap_err();
    assert!(error.message().contains("pixels"), "{error}");

    let options = RasterOptions {
        max_font_size_px: 8.0,
        ..RasterOptions::default()
    };
    let error = render_scene(
        &output.scene,
        engine.fonts(),
        RasterBackend::new(options),
        &opts,
    )
    .unwrap_err();
    assert!(error.message().contains("font_size"), "{error}");
}

#[test]
#[cfg(feature = "png")]
fn premultiplied_output_and_png_encoding() {
    use mathwright_raster::encode_png;
    use mathwright_scene::GroupKind;
    use mathwright_scene::{RuleItem, SCENE_FORMAT_VERSION, Scene, SceneGroup, SceneItem};

    let scene = Scene {
        version: SCENE_FORMAT_VERSION,
        width: 1.0,
        ascent: 1.0,
        descent: 0.0,
        items: vec![SceneItem::Rule(RuleItem {
            x: 0.0,
            y_top: 1.0,
            width: 1.0,
            thickness: 1.0,
            color: Some(Color::rgba(255, 0, 0, 128)),
        })],
        groups: vec![SceneGroup {
            range: 0..1,
            kind: GroupKind::Row,
            tex: None,
        }],
        text_runs: Vec::new(),
    };
    let fonts = mathwright_font::FontSet::new();
    let opts = RenderOptions {
        px_per_em: 2.0,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    let straight = render_scene(
        &scene,
        &fonts,
        RasterBackend::new(RasterOptions::default()),
        &opts,
    )
    .unwrap();
    let premultiplied = render_scene(
        &scene,
        &fonts,
        RasterBackend::new(RasterOptions {
            premultiplied: true,
            ..RasterOptions::default()
        }),
        &opts,
    )
    .unwrap();
    assert_eq!(straight.width, 2);
    assert_eq!(straight.height, 2);
    let opaque_color = straight
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .find(|pixel| pixel[3] > 0)
        .unwrap();
    assert_eq!(u32::from(opaque_color[3]), 128);
    assert_eq!(opaque_color[0], 255);
    let premul = premultiplied
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .find(|pixel| pixel[3] > 0)
        .unwrap();
    assert!((u32::from(premul[0]) as i32 - 128).abs() <= 1);
    let png = encode_png(&straight).unwrap();
    assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
}

#[test]
fn rgba_buf_carries_metadata_and_premultiplied_flag() {
    use mathwright_scene::{
        GroupKind, RuleItem, SCENE_FORMAT_VERSION, Scene, SceneGroup, SceneItem,
    };

    let scene = Scene {
        version: SCENE_FORMAT_VERSION,
        width: 1.0,
        ascent: 1.0,
        descent: 0.0,
        items: vec![SceneItem::Rule(RuleItem {
            x: 0.0,
            y_top: 1.0,
            width: 1.0,
            thickness: 1.0,
            color: Some(Color::rgba(255, 0, 0, 128)),
        })],
        groups: vec![SceneGroup {
            range: 0..1,
            kind: GroupKind::Row,
            tex: None,
        }],
        text_runs: Vec::new(),
    };
    let fonts = mathwright_font::FontSet::new();
    let opts = RenderOptions {
        px_per_em: 2.0,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    for premultiplied in [false, true] {
        let image = render_scene(
            &scene,
            &fonts,
            RasterBackend::new(RasterOptions {
                premultiplied,
                ..RasterOptions::default()
            }),
            &opts,
        )
        .unwrap();
        assert_eq!(image.width, 2);
        assert_eq!(image.height, 2);
        assert_eq!(image.row_stride, image.width * 4);
        assert_eq!(image.pixel_format, "rgba8");
        assert_eq!(image.color_space, "srgb");
        assert_eq!(image.premultiplied, premultiplied);
        assert_eq!(image.data.len(), (image.row_stride * image.height) as usize);
    }
}

#[test]
fn raster_rejects_current_color_with_invalid_argument() {
    let engine = engine();
    let output = engine
        .layout(r"\frac{a}{b}", LayoutOptions::default())
        .unwrap();
    let opts = RenderOptions {
        px_per_em: 10.0,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::CurrentColor,
    };
    let error = render_scene(
        &output.scene,
        engine.fonts(),
        RasterBackend::new(RasterOptions::default()),
        &opts,
    )
    .unwrap_err();
    assert!(
        matches!(&error, MathwrightError::InvalidArgument { .. }),
        "expected InvalidArgument, got {error}"
    );
    assert!(error.message().contains("currentColor"), "{error}");
}

#[test]
fn stroked_path_without_color_uses_render_default() {
    use mathwright_scene::{
        GroupKind, PathCmd, PathItem, SCENE_FORMAT_VERSION, Scene, SceneGroup, SceneItem, Stroke,
    };

    let scene = Scene {
        version: SCENE_FORMAT_VERSION,
        width: 1.0,
        ascent: 1.0,
        descent: 0.0,
        items: vec![SceneItem::Path(PathItem {
            cmds: vec![PathCmd::M(0.0, 0.5), PathCmd::L(1.0, 0.5)],
            fill: None,
            stroke: Some(Stroke {
                width: 0.5,
                color: None,
            }),
        })],
        groups: vec![SceneGroup {
            range: 0..1,
            kind: GroupKind::Row,
            tex: None,
        }],
        text_runs: Vec::new(),
    };
    let fonts = mathwright_font::FontSet::new();
    let opts = RenderOptions {
        px_per_em: 10.0,
        default_color: Color::rgb(0, 200, 0),
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    let image = render_scene(
        &scene,
        &fonts,
        RasterBackend::new(RasterOptions::default()),
        &opts,
    )
    .unwrap();
    let painted = image
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .find(|pixel| pixel[3] > 0)
        .unwrap();
    assert!(painted[1] > 100, "green channel = {}", painted[1]);
    assert!(
        painted[0] < 20 && painted[2] < 20,
        "unexpected stroke color {painted:?}"
    );
}
