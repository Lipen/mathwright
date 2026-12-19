//! Layout benchmarks against the phase 0 performance budgets.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use mathwright_core::{Engine, LayoutOptions, Limits, layout_ir, parse_with_display};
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

fn bench_layout(c: &mut Criterion) {
    let mut group = c.benchmark_group("layout");
    group
        .sample_size(30)
        .measurement_time(Duration::from_secs(1));
    let engine = engine_with_lm();
    let limits = Limits::default();

    let uncached = |tex: &str, display: bool| -> mathwright_core::LayoutOutput {
        let document = parse_with_display(tex, &limits, display).unwrap();
        layout_ir(&document, engine.fonts(), &limits, display).unwrap()
    };

    let quadratic = r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}";
    group.bench_function("quadratic", |b| {
        b.iter(|| uncached(quadratic, true));
    });

    let frac = r"\frac{a}{b}";
    let _ = engine
        .layout(frac, LayoutOptions::default())
        .expect("warm cache");
    group.bench_function("frac_cache_hit", |b| {
        b.iter(|| engine.layout(frac, LayoutOptions::default()).unwrap());
    });

    let matrix = r"\begin{pmatrix} a & b & c & d & e & f \\ g & h & i & j & k & l \\ m & n & o & p & q & r \\ s & t & u & v & w & x \\ y & z & a & b & c & d \\ e & f & g & h & i & j \end{pmatrix}";
    group.bench_function("matrix_6x6", |b| {
        b.iter(|| uncached(matrix, true));
    });

    let tall = r"\left(\frac{1}{1+\frac{1}{1+\frac{1}{x}}}\right)";
    group.bench_function("delim_assembly_tall", |b| {
        b.iter(|| uncached(tall, true));
    });

    group.finish();
}

criterion_group!(benches, bench_layout);
criterion_main!(benches);
