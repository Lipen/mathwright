//! Benchmark-only stability probe for already-rendered glyphs across adjacent prefixes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::cast_precision_loss
)]

use std::sync::Arc;

use mathwright_core::{BindingOrigin, BlockRole, Engine, InputFormat, LayoutOptions, LayoutOutput};
use mathwright_scene::SceneItem;
use std::time::Instant;

include!("common/partial_corpus.rs");

const LM_MATH: &[u8] = include_bytes!("../../../fonts/latinmodern-math.otf");

type GlyphKey = (usize, usize, u8, u32);
type GlyphPosition = (f64, f64, f64);

fn role_tag(role: BlockRole) -> u8 {
    match role {
        BlockRole::Row => 0,
        BlockRole::Atom => 1,
        BlockRole::Fraction => 2,
        BlockRole::Script => 3,
        BlockRole::Radical => 4,
        BlockRole::Delimiter => 5,
        BlockRole::Accent => 6,
        BlockRole::Grid => 7,
        BlockRole::Text => 8,
        BlockRole::Space => 9,
        BlockRole::Container => 10,
    }
}

fn glyph_positions(layout: &LayoutOutput) -> std::collections::BTreeMap<GlyphKey, GlyphPosition> {
    let mut positions: std::collections::BTreeMap<GlyphKey, Option<GlyphPosition>> =
        std::collections::BTreeMap::new();
    for binding in &layout.model.scene_bindings {
        if binding.origin != BindingOrigin::Direct {
            continue;
        }
        let Some(block) = layout
            .model
            .blocks
            .iter()
            .find(|block| block.id == binding.block_id)
        else {
            continue;
        };
        let Some(span) = block.source_span else {
            continue;
        };
        let role = role_tag(block.role);
        let mut ordinal = 0u32;
        for index in binding.item_range.clone() {
            let Some(SceneItem::Glyph(glyph)) = layout.scene.items.get(index) else {
                continue;
            };
            let key = (span.start, span.end, role, ordinal);
            match positions.entry(key) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(Some((glyph.x, glyph.y, glyph.size)));
                }
                std::collections::btree_map::Entry::Occupied(mut entry) => {
                    entry.insert(None);
                }
            }
            ordinal += 1;
        }
    }
    positions
        .into_iter()
        .filter_map(|(key, position)| position.map(|position| (key, position)))
        .collect()
}

fn percentile(sorted: &[f64], numerator: usize, denominator: usize) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = (sorted.len().saturating_sub(1) * numerator) / denominator;
    sorted[index]
}

fn main() {
    let data: Arc<[u8]> = Arc::from(LM_MATH);
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();

    let mut frames = 0usize;
    let mut matched = 0usize;
    let mut moved = 0usize;
    let mut rescaled = 0usize;
    let mut max_items = 0usize;
    let mut displacements = Vec::new();
    let mut layout_nanos = Vec::new();

    for (format, source) in CORPUS {
        let mut previous: Option<std::collections::BTreeMap<GlyphKey, GlyphPosition>> = None;
        for (index, _) in source
            .char_indices()
            .chain(std::iter::once((source.len(), '\0')))
        {
            let prefix = &source[..index];
            let started = Instant::now();
            let partial = engine
                .layout_partial(prefix.as_bytes(), *format, LayoutOptions::default())
                .unwrap_or_else(|error| {
                    panic!("{format:?} {prefix:?} should lay out partially: {error:?}")
                });
            layout_nanos.push(started.elapsed().as_nanos() as u64);
            frames += 1;
            max_items = max_items.max(partial.output.scene.items.len());
            let current = glyph_positions(&partial.output);
            if let Some(previous) = &previous {
                for (key, (prev_x, prev_y, prev_size)) in previous {
                    let Some((next_x, next_y, next_size)) = current.get(key) else {
                        continue;
                    };
                    matched += 1;
                    let dx = next_x - prev_x;
                    let dy = next_y - prev_y;
                    let displacement = (dx * dx + dy * dy).sqrt();
                    if displacement > 0.0 {
                        moved += 1;
                    }
                    if (next_size - prev_size).abs() > 1e-12 {
                        rescaled += 1;
                    }
                    displacements.push(displacement);
                }
            }
            previous = Some(current);
        }
    }

    layout_nanos.sort_unstable();
    fn ns_percentile(sorted: &[u64], numerator: usize, denominator: usize) -> f64 {
        if sorted.is_empty() {
            return 0.0;
        }
        let index = (sorted.len().saturating_sub(1) * numerator) / denominator;
        sorted[index] as f64 / 1_000_000.0
    }
    println!(
        "layout_partial_ms: p50={:.4} p95={:.4} p99={:.4} max={:.4}",
        ns_percentile(&layout_nanos, 50, 100),
        ns_percentile(&layout_nanos, 95, 100),
        ns_percentile(&layout_nanos, 99, 100),
        ns_percentile(&layout_nanos, 100, 100)
    );
    displacements.sort_by(|left, right| left.total_cmp(right));
    println!("frames={frames} max_scene_items={max_items}");
    println!(
        "tracked_glyph_observations={matched} moved={moved} rescaled={rescaled} stationary={}",
        matched.saturating_sub(moved)
    );
    println!(
        "glyph_displacement_em: p50={:.6} p90={:.6} p95={:.6} p99={:.6} max={:.6}",
        percentile(&displacements, 50, 100),
        percentile(&displacements, 90, 100),
        percentile(&displacements, 95, 100),
        percentile(&displacements, 99, 100),
        displacements.last().copied().unwrap_or(0.0)
    );
}
