//! SVG backend benchmarks.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use mathwright_core::{Engine, LayoutOptions};
use mathwright_font::FontData;
use mathwright_render::{ColorMode, RenderOptions, render_scene};
use mathwright_scene::Color;
use mathwright_svg::{SvgBackend, SvgOptions};

fn quadratic_scene() -> (Engine, mathwright_scene::Scene) {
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
            r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
            LayoutOptions::default(),
        )
        .unwrap();
    (engine, output.scene)
}

fn bench_svg(c: &mut Criterion) {
    let mut group = c.benchmark_group("svg");
    group
        .sample_size(30)
        .measurement_time(Duration::from_secs(1));
    let (engine, scene) = quadratic_scene();
    let opts = RenderOptions {
        px_per_em: 24.0,
        default_color: Color::BLACK,
        viewport: None,
        color_mode: ColorMode::Resolved,
    };
    group.bench_function("quadratic", |b| {
        b.iter(|| {
            render_scene(
                &scene,
                engine.fonts(),
                SvgBackend::new(SvgOptions::default()),
                &opts,
            )
            .unwrap()
        });
    });
    group.finish();
}

criterion_group!(benches, bench_svg);
criterion_main!(benches);
