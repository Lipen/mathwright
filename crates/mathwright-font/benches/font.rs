//! Font registration and metric benchmarks.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use mathwright_font::{FontData, FontSet, MathFont, MathFontProvider};

fn stix_data() -> FontData {
    let path: std::path::PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "fonts",
        "STIXTwoMath-Regular.otf",
    ]
    .iter()
    .collect();
    Arc::from(std::fs::read(path).unwrap())
}

fn bench_font(c: &mut Criterion) {
    let mut group = c.benchmark_group("font");
    group
        .sample_size(20)
        .measurement_time(Duration::from_secs(1));

    let data = stix_data();
    group.bench_function("register_stix_two_math", |b| {
        b.iter(|| {
            let mut set = FontSet::new();
            let id = set.register_math_font("stix-two", data.clone()).unwrap();
            set.set_default_math_font(id).unwrap();
        });
    });

    let font = MathFont::new("stix-two", data).unwrap();
    group.bench_function("glyph_lookup_italic_a", |b| {
        b.iter(|| font.glyph('a', mathwright_font::MathStyle::Italic));
    });

    group.finish();
}

criterion_group!(benches, bench_font);
criterion_main!(benches);
