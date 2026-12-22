//! Scene serialization benchmarks.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use mathwright_scene::{
    Color, GlyphItem, GroupKind, PathCmd, PathItem, RuleItem, SCENE_FORMAT_VERSION, Scene,
    SceneFormat, SceneGroup, SceneItem, Stroke, TextRun, serialize,
};

fn sample_scene(glyphs: usize) -> Scene {
    let mut items = Vec::with_capacity(glyphs + 2);
    for index in 0..glyphs {
        items.push(SceneItem::Glyph(GlyphItem {
            font: 0,
            glyph: 100 + index as u32,
            x: index as f64 * 0.5,
            y: 0.0,
            size: 1.0,
            color: None,
        }));
    }
    items.push(SceneItem::Rule(RuleItem {
        x: 0.0,
        y_top: 0.4,
        width: glyphs as f64 * 0.5,
        thickness: 0.04,
        color: None,
    }));
    items.push(SceneItem::Path(PathItem {
        cmds: vec![
            PathCmd::M(0.0, 0.0),
            PathCmd::C([0.1, 0.2, 0.3, 0.4, 0.5, 0.6]),
            PathCmd::Z,
        ],
        fill: None,
        stroke: Some(Stroke {
            width: 0.06,
            color: Some(Color::BLACK),
        }),
    }));
    let len = items.len();
    Scene {
        version: SCENE_FORMAT_VERSION,
        width: glyphs as f64 * 0.5,
        ascent: 1.0,
        descent: 0.5,
        items,
        groups: vec![SceneGroup {
            range: 0..len,
            kind: GroupKind::Row,
            tex: Some(Arc::from(r"\frac{a}{b}")),
        }],
        text_runs: (0..glyphs)
            .map(|index| TextRun {
                range: index..index + 1,
                text: Arc::from("x"),
            })
            .collect(),
    }
}

fn bench_serialize(c: &mut Criterion) {
    let mut group = c.benchmark_group("scene");
    group
        .sample_size(50)
        .measurement_time(Duration::from_secs(1));
    let scene = sample_scene(8);
    group.bench_function("postcard_8_glyphs", |b| {
        b.iter(|| serialize(&scene, SceneFormat::Postcard).unwrap());
    });
    group.bench_function("json_8_glyphs", |b| {
        b.iter(|| serialize(&scene, SceneFormat::Json).unwrap());
    });
    group.finish();
}

criterion_group!(benches, bench_serialize);
criterion_main!(benches);
