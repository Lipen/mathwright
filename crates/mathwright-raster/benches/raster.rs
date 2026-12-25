//! Raster backend benchmark against the 400x120 @2x budget.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use mathwright_core::{Engine, LayoutOptions};
use mathwright_font::FontData;
use mathwright_raster::{RasterBackend, RasterOptions};
use mathwright_render::{ColorMode, RenderOptions, render_scene};
use mathwright_scene::Color;

fn prepared() -> (Engine, mathwright_scene::Scene, RenderOptions) {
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
    let output = engine
        .layout(
            r"\int_0^1 \frac{x^2 + \sqrt{x}}{1 + x}\, dx = \frac{1}{2} \ln 2 + \frac{1}{3}",
            LayoutOptions::default(),
        )
        .unwrap();
    let opts = RenderOptions {
        px_per_em: 40.0,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    (engine, output.scene, opts)
}

fn bench_raster(c: &mut Criterion) {
    let mut group = c.benchmark_group("raster");
    group
        .sample_size(30)
        .measurement_time(Duration::from_secs(1));
    let (engine, scene, opts) = prepared();
    group.bench_function("formula_400px_wide_2x", |b| {
        b.iter(|| {
            render_scene(
                &scene,
                engine.fonts(),
                RasterBackend::new(RasterOptions::default()),
                &opts,
            )
            .unwrap()
        });
    });
    group.finish();
}

criterion_group!(benches, bench_raster);
criterion_main!(benches);
