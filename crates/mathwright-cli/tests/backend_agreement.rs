//! Cross-backend agreement test: one Scene produces SVG, PDF, RGBA and Canvas output.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright::{
    Color, Engine, FontData, LayoutOptions, PdfOptions, RasterBackend, RasterOptions,
    RenderOptions, SvgBackend, SvgOptions, render_pdf, render_scene, scene_to_commands,
};
use mathwright_render::{
    ColorMode, DrawOptions, DrawPaint, DrawUnits, scene_to_commands_with_options,
};

fn engine_with_lm() -> Engine {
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
fn one_scene_drives_svg_pdf_rgba_and_canvas_with_consistent_geometry() {
    let engine = engine_with_lm();
    let formula = r"\frac{a+b}{c} = \int_0^1 x^2\,dx";
    let output = engine
        .layout(formula, LayoutOptions { display: true })
        .unwrap();
    let scene = &output.scene;
    scene.validate().unwrap();
    let fonts = engine.fonts();
    let px_per_em = 24.0;

    let render_options = RenderOptions {
        px_per_em,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    let svg = render_scene(
        scene,
        fonts,
        SvgBackend::new(SvgOptions::default()),
        &render_options,
    )
    .unwrap();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("width="));
    assert!(svg.contains("<path"));
    assert!(svg.contains("currentColor"));

    let pdf = render_pdf(
        scene,
        fonts,
        &PdfOptions {
            pt_per_em: px_per_em,
            ..PdfOptions::default()
        },
    )
    .unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(pdf.ends_with(b"%%EOF\n") || pdf.ends_with(b"%%EOF"));

    let image = render_scene(
        scene,
        fonts,
        RasterBackend::new(RasterOptions::default()),
        &render_options,
    )
    .unwrap();
    assert!(image.width > 0 && image.height > 0);
    assert_eq!(
        image.data.len(),
        image.width as usize * image.height as usize * 4
    );
    assert!(
        (image.width as f64 - scene.width * px_per_em).abs() <= 2.0,
        "raster width {} disagrees with scene width {}",
        image.width,
        scene.width * px_per_em
    );
    assert!(
        (image.height as f64 - (scene.ascent + scene.descent) * px_per_em).abs() <= 2.0,
        "raster height {} disagrees with scene height {}",
        image.height,
        (scene.ascent + scene.descent) * px_per_em
    );

    let commands = scene_to_commands(scene, fonts, &render_options).unwrap();
    assert_eq!(commands.schema_version, "draw-commands/1");
    assert_eq!(commands.units, DrawUnits::Px);
    assert_eq!(commands.paint, DrawPaint::Resolved);
    assert_eq!(commands.px_per_em, Some(px_per_em));
    assert!((commands.width - image.width as f64).abs() <= 2.0);
    assert!((commands.height - image.height as f64).abs() <= 2.0);
    assert!(!commands.items.is_empty());
    assert!(commands.items.iter().all(|item| {
        !item.d.is_empty()
            && item
                .fill
                .as_deref()
                .is_some_and(|fill| fill.starts_with('#'))
            || item
                .stroke
                .as_deref()
                .is_some_and(|stroke| stroke.starts_with('#'))
    }));

    let theme = scene_to_commands_with_options(
        scene,
        fonts,
        &DrawOptions {
            px_per_em,
            default_color: Color::BLACK,
            units: DrawUnits::Em,
            paint: DrawPaint::Theme,
            ..DrawOptions::default()
        },
    )
    .unwrap();
    assert_eq!(theme.schema_version, "draw-commands/1");
    assert_eq!(theme.units, DrawUnits::Em);
    assert_eq!(theme.paint, DrawPaint::Theme);
    assert!(theme.px_per_em.is_none());
    assert!(!theme.items.is_empty());
    assert!(theme.items.iter().all(|item| {
        item.fill.as_deref() == Some("currentColor")
            || item.stroke.as_deref() == Some("currentColor")
    }));
}
