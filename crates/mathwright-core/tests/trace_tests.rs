//! Editor trace, hit-test, selection rect and model ink contract tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use mathwright_core::{
    BlockRole, Engine, LayoutOptions, Limits, SourceSpan, TRACE_SCHEMA_VERSION, Trace, TraceBlock,
    TraceFilter, build_trace, hit_test, layout_ir, parse, selection_rects,
};
use mathwright_font::FontData;
use mathwright_scene::{Scene, SceneItem};

const EPS: f64 = 1e-9;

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

fn layout(engine: &Engine, tex: &str, display: bool) -> mathwright_core::LayoutOutput {
    engine
        .layout(tex, LayoutOptions { display })
        .unwrap_or_else(|error| panic!("layout failed for {tex:?}: {error}"))
}

fn trace_for(
    engine: &Engine,
    output: &mathwright_core::LayoutOutput,
    filter: &TraceFilter,
) -> Trace {
    build_trace(output, engine.fonts(), filter).unwrap()
}

fn block_by_id(trace: &Trace, id: u32) -> &TraceBlock {
    trace
        .blocks
        .iter()
        .find(|block| block.id == id)
        .expect("trace block")
}

fn blocks_with_role(trace: &Trace, role: BlockRole) -> Vec<&TraceBlock> {
    trace
        .blocks
        .iter()
        .filter(|block| block.role == role)
        .collect()
}

fn single_block_with_role(trace: &Trace, role: BlockRole) -> &TraceBlock {
    let blocks = blocks_with_role(trace, role);
    assert_eq!(blocks.len(), 1, "expected one {role:?} block");
    blocks[0]
}

fn span_of(tex: &str, needle: &str) -> SourceSpan {
    let start = tex.find(needle).unwrap();
    SourceSpan::new(start, start + needle.len()).unwrap()
}

#[test]
fn virtual_model_has_no_baseline_field_in_json() {
    let engine = engine_with_lm();
    let output = layout(&engine, r"\frac{a}{b}", true);
    let json = output.model.to_json_pretty().unwrap();
    assert!(!json.contains("\"baseline\""));
    let decoded = mathwright_model::VirtualModel::from_json(&json).unwrap();
    assert_eq!(decoded, output.model);
}

#[test]
fn model_ink_bounds_match_scene_ink_for_common_constructs() {
    let engine = engine_with_lm();
    for (tex, role) in [
        (r"\frac{a}{b}", BlockRole::Fraction),
        (r"x^2", BlockRole::Script),
        (r"\sqrt{x}", BlockRole::Radical),
        (r"\begin{pmatrix}a&b\\c&d\end{pmatrix}", BlockRole::Grid),
        (r"\text{office}", BlockRole::Text),
        (r"\hat{x}", BlockRole::Accent),
        (r"\left(x\right)", BlockRole::Delimiter),
    ] {
        let output = layout(&engine, tex, true);
        let root = output.model.root_block().unwrap();
        assert!(
            root.geometry.ink_bounds.is_some(),
            "root ink missing for {tex}"
        );
        let target = output
            .model
            .blocks
            .iter()
            .find(|block| block.role == role)
            .unwrap_or_else(|| panic!("missing {role:?} block for {tex}"));
        assert!(
            target.geometry.ink_bounds.is_some(),
            "{role:?} ink missing for {tex}"
        );
        for block in &output.model.blocks {
            if let Some(ink) = block.geometry.ink_bounds {
                assert!(ink.left.is_finite() && ink.right.is_finite());
                assert!(ink.bottom.is_finite() && ink.top.is_finite());
                assert!(ink.left <= ink.right && ink.bottom <= ink.top);
            }
        }
        let trace = trace_for(&engine, &output, &TraceFilter::default());
        let trace_root = block_by_id(&trace, output.model.root);
        assert_eq!(trace_root.ink_bounds, root.geometry.ink_bounds);
    }

    for tex in ["", r"\,"] {
        let output = layout(&engine, tex, false);
        for block in &output.model.blocks {
            assert!(
                block.geometry.ink_bounds.is_none(),
                "inkless formula {tex:?} produced ink for block {}",
                block.id
            );
        }
    }

    let phantom = layout(&engine, r"\phantom{x}", false);
    assert!(
        phantom
            .model
            .blocks
            .iter()
            .all(|block| block.geometry.ink_bounds.is_none())
    );
}

#[test]
fn measurements_use_ascent_baseline_and_scene_ink() {
    let engine = engine_with_lm();
    let measurements = engine
        .measure(r"\frac{a}{b}", LayoutOptions { display: true })
        .unwrap();
    assert_eq!(measurements.schema_version, "measurements/1");
    assert_eq!(measurements.units, "em");
    assert_eq!(measurements.baseline, measurements.ascent);
    let ink = measurements.ink_bounds.expect("fraction ink bounds");
    assert!(ink.left <= ink.right && ink.bottom <= ink.top);
    assert!(ink.top > 0.0 && ink.bottom < 0.0);

    let output = layout(&engine, r"\frac{a}{b}", true);
    assert_eq!(
        ink,
        output
            .model
            .root_block()
            .unwrap()
            .geometry
            .ink_bounds
            .unwrap()
    );

    let empty = engine.measure("", LayoutOptions::default()).unwrap();
    assert_eq!(empty.baseline, empty.ascent);
    assert!(empty.ink_bounds.is_none());
}

#[test]
fn trace_fraction_places_nested_blocks_in_scene_space() {
    let engine = engine_with_lm();
    let tex = r"\frac{a}{b}";
    let output = layout(&engine, tex, true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    assert_eq!(trace.schema_version, TRACE_SCHEMA_VERSION);
    assert_eq!(trace.units, "em");
    assert_eq!(trace.width, output.scene.width);
    assert_eq!(trace.ascent, output.scene.ascent);
    assert_eq!(trace.descent, output.scene.descent);

    let fraction = single_block_with_role(&trace, BlockRole::Fraction);
    assert_eq!(fraction.parent, Some(output.model.root));
    assert!(fraction.source_span.is_some());
    assert!((fraction.x - 0.0).abs() < EPS);
    assert!((fraction.baseline - 0.0).abs() < EPS);

    let rule_index = output
        .scene
        .items
        .iter()
        .position(|item| matches!(item, SceneItem::Rule(_)))
        .expect("fraction rule");
    let SceneItem::Rule(rule) = &output.scene.items[rule_index] else {
        unreachable!();
    };
    let rule_item = &trace.items[rule_index];
    assert_eq!(rule_item.block_id, fraction.id);
    assert!(rule_item.generated);
    assert!((rule_item.bounds.left - rule.x).abs() < EPS);
    assert!((rule_item.bounds.right - (rule.x + rule.width)).abs() < EPS);
    assert!((rule_item.bounds.top - rule.y_top).abs() < EPS);
    assert!((rule_item.bounds.bottom - (rule.y_top - rule.thickness)).abs() < EPS);

    let atoms = blocks_with_role(&trace, BlockRole::Atom);
    let (numerator, denominator) = if atoms[0].baseline > atoms[1].baseline {
        (atoms[0], atoms[1])
    } else {
        (atoms[1], atoms[0])
    };
    let bar_y = rule.y_top - rule.thickness / 2.0;
    let expected_num_baseline = bar_y + 0.24 + numerator.descent;
    let expected_den_baseline = bar_y - 0.24 - denominator.ascent;
    assert!(
        (numerator.baseline - expected_num_baseline).abs() < 1e-9,
        "numerator baseline {} vs {}",
        numerator.baseline,
        expected_num_baseline
    );
    assert!(
        (denominator.baseline - expected_den_baseline).abs() < 1e-9,
        "denominator baseline {} vs {}",
        denominator.baseline,
        expected_den_baseline
    );
    assert!(numerator.baseline > fraction.baseline);
    assert!(denominator.baseline < fraction.baseline);
    assert!(fraction.item_range.start <= rule_index && rule_index < fraction.item_range.end);
    assert!(numerator.item_range.start >= fraction.item_range.start);
    assert!(denominator.item_range.end <= fraction.item_range.end);

    // Symbol blocks sit at their glyph baseline exactly.
    for block in [numerator, denominator] {
        let item = output
            .scene
            .items
            .iter()
            .enumerate()
            .find(|(index, _)| block.item_range.contains(index))
            .map(|(_, item)| item)
            .unwrap();
        let SceneItem::Glyph(glyph) = item else {
            panic!("expected symbol glyph item");
        };
        assert!(
            (block.baseline - glyph.y).abs() < EPS,
            "symbol block baseline {} vs glyph y {}",
            block.baseline,
            glyph.y
        );
    }
    let glyph_item = trace
        .items
        .iter()
        .find(|item| item.block_id == numerator.id)
        .unwrap();
    assert!(!glyph_item.generated);
}

#[test]
fn trace_nested_script_and_radical_and_delimiter_positions() {
    let engine = engine_with_lm();

    let output = layout(&engine, r"\frac{a^2}{b}", true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let fraction = single_block_with_role(&trace, BlockRole::Fraction);
    let scripts = single_block_with_role(&trace, BlockRole::Script);
    let script_atoms: Vec<&TraceBlock> = trace
        .blocks
        .iter()
        .filter(|block| {
            block.role == BlockRole::Atom && scripts.item_range.contains(&block.item_range.start)
        })
        .collect();
    assert_eq!(script_atoms.len(), 2);
    let numerator_atom = script_atoms
        .iter()
        .copied()
        .find(|block| block.item_range.start == scripts.item_range.start)
        .unwrap();
    let sup_atom = script_atoms
        .iter()
        .copied()
        .find(|block| block.item_range.start != scripts.item_range.start)
        .unwrap();
    assert!(scripts.baseline > fraction.baseline);
    assert!(numerator_atom.baseline > fraction.baseline);
    assert!((numerator_atom.baseline - scripts.baseline).abs() < EPS);
    assert!(sup_atom.baseline > numerator_atom.baseline);
    assert!(sup_atom.x > numerator_atom.x);
    assert!(numerator_atom.item_range.start >= scripts.item_range.start);
    assert!(scripts.item_range.end <= fraction.item_range.end);

    let output = layout(&engine, r"\sqrt{x}", true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let radical = single_block_with_role(&trace, BlockRole::Radical);
    let radicand = single_block_with_role(&trace, BlockRole::Atom);
    assert!((radical.baseline - 0.0).abs() < EPS);
    assert!((radicand.baseline - 0.0).abs() < EPS);
    assert!(radicand.x > radical.x);
    assert!(radical.x == 0.0);
    let rule_item = trace
        .items
        .iter()
        .find(|item| {
            item.generated
                && item.block_id == radical.id
                && matches!(output.scene.items[item.index], SceneItem::Rule(_))
        })
        .expect("radical rule");
    assert!(rule_item.bounds.top > radicand.baseline + radicand.ascent);
    assert!(radicand.item_range.start >= radical.item_range.start);
    assert!(radicand.item_range.end <= radical.item_range.end);

    let tex = r"\left(\frac{a}{b}\right)";
    let output = layout(&engine, tex, true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let fenced = single_block_with_role(&trace, BlockRole::Delimiter);
    let fraction = single_block_with_role(&trace, BlockRole::Fraction);
    assert!(fraction.x > fenced.x);
    assert!(fenced.item_range.start <= fraction.item_range.start);
    assert!(fraction.item_range.end <= fenced.item_range.end);
    let left = trace.items.first().unwrap();
    let right = trace.items.last().unwrap();
    assert_eq!(left.block_id, fenced.id);
    assert_eq!(right.block_id, fenced.id);
    assert!(left.generated && right.generated);
    assert!(fraction.x > left.bounds.left);
    assert!(fraction.x + fraction.width < right.bounds.right);
}

#[test]
fn trace_grid_and_text_and_accent_scene_space() {
    let engine = engine_with_lm();

    let tex = r"\begin{pmatrix}1&2\\3&4\end{pmatrix}";
    let output = layout(&engine, tex, true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let grid = single_block_with_role(&trace, BlockRole::Grid);
    assert_eq!(grid.item_range, 0..output.scene.items.len());
    let find_atom = |needle: &str| {
        let span = span_of(tex, needle);
        trace
            .blocks
            .iter()
            .find(|block| block.role == BlockRole::Atom && block.source_span == Some(span))
            .unwrap_or_else(|| panic!("missing atom {needle}"))
    };
    let a = find_atom("1");
    let b = find_atom("2");
    let c = find_atom("3");
    let d = find_atom("4");
    assert!(a.baseline > c.baseline);
    assert!((a.baseline - b.baseline).abs() < EPS);
    assert!((c.baseline - d.baseline).abs() < EPS);
    assert!(b.x > a.x);
    assert!(d.x > c.x);
    for cell in [a, b, c, d] {
        assert!(grid.item_range.start <= cell.item_range.start);
        assert!(cell.item_range.end <= grid.item_range.end);
        assert!(cell.x >= grid.x && cell.x + cell.width <= grid.x + grid.width + EPS);
    }
    let first_item = &trace.items[0];
    let last_item = trace.items.last().unwrap();
    assert_eq!(first_item.block_id, grid.id);
    assert_eq!(last_item.block_id, grid.id);
    assert!(first_item.generated && last_item.generated);

    let tex = r"\text{office}";
    let output = layout(&engine, tex, true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let text = single_block_with_role(&trace, BlockRole::Text);
    assert!(text.width > 0.0 && text.ascent > 0.0);
    assert!((text.baseline - 0.0).abs() < EPS);
    assert!(text.ink_bounds.is_some());
    let visible: String = trace
        .text_runs
        .iter()
        .map(|run| run.text.as_str())
        .collect();
    assert_eq!(visible, "office");
    for run in &trace.text_runs {
        assert!(text.item_range.start <= run.item_range.start);
        assert!(run.item_range.end <= text.item_range.end);
        assert_eq!(
            block_by_id(&trace, run.block_id).source_span,
            Some(span_of(tex, r"\text{office}"))
        );
    }
    for item in &trace.items {
        assert!(!item.bounds.left.is_nan());
        assert!(item.bounds.left >= text.x - EPS);
        assert!(item.bounds.right <= text.x + text.width + EPS);
    }

    let output = layout(&engine, r"\hat{x}", true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let accent = single_block_with_role(&trace, BlockRole::Accent);
    let base = single_block_with_role(&trace, BlockRole::Atom);
    assert!((accent.baseline - base.baseline).abs() < EPS);
    assert!(accent.item_range.start <= base.item_range.start);
    assert!(base.item_range.end <= accent.item_range.end);
    assert!(accent.ink_bounds.is_some());
    assert!(accent.ink_bounds.unwrap().top >= base.ink_bounds.unwrap().top);
}

#[test]
fn trace_bindings_items_and_deterministic_serialization() {
    let engine = engine_with_lm();
    for tex in [
        "x+1",
        r"\frac{a+b}{c}",
        r"\left(\frac{a+b}{c}\right)",
        r"\sqrt{x^2}",
        r"\sum_{i=1}^{n} x_i^2",
        r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
        r"\text{office}",
        r"\hat{x}",
        r"\overset{a}{b}",
        r"\left(a\middle|b\right)",
        r"x\,y",
        r"\phantom{x}",
    ] {
        let output = layout(&engine, tex, true);
        let trace = trace_for(&engine, &output, &TraceFilter::default());
        trace.validate().unwrap();
        assert_eq!(trace.blocks.len(), output.model.blocks.len(), "{tex}");
        for (position, item) in trace.items.iter().enumerate() {
            assert_eq!(item.index, position, "{tex}");
            block_by_id(&trace, item.block_id);
        }
        let root = block_by_id(&trace, output.model.root);
        assert_eq!(root.item_range, 0..output.scene.items.len(), "{tex}");
        assert_eq!(root.parent, None, "{tex}");
        for block in &trace.blocks {
            if let Some(span) = block.source_span {
                assert!(span.start <= span.end, "{tex}");
                assert!(span.end <= tex.len(), "{tex}");
            }
            if let Some(parent) = block.parent {
                let parent_block = block_by_id(&trace, parent);
                assert!(
                    parent_block.item_range.start <= block.item_range.start,
                    "{tex}"
                );
                assert!(block.item_range.end <= parent_block.item_range.end, "{tex}");
            }
        }
        let json = trace.to_json().unwrap();
        let pretty = trace.to_json_pretty().unwrap();
        let again = trace_for(&engine, &output, &TraceFilter::default());
        assert_eq!(json, again.to_json().unwrap(), "{tex}");
        assert_eq!(pretty, again.to_json_pretty().unwrap(), "{tex}");
        assert!(json.contains("\"schema_version\":\"trace/1\""), "{tex}");
        assert!(json.contains("\"units\":\"em\""), "{tex}");

        let without_items = trace_for(
            &engine,
            &output,
            &TraceFilter {
                include_items: false,
            },
        );
        without_items.validate().unwrap();
        assert!(without_items.items.is_empty(), "{tex}");
        assert_eq!(without_items.blocks, trace.blocks, "{tex}");
        assert_eq!(without_items.text_runs, trace.text_runs, "{tex}");
    }
}

#[test]
fn trace_does_not_mutate_scene_or_model() {
    let engine = engine_with_lm();
    let output = layout(&engine, r"\frac{a+b}{c}", true);
    let scene_before: Scene = output.scene.clone();
    let model_before = output.model.clone();
    let scene_bytes =
        mathwright_scene::serialize(&output.scene, mathwright_scene::SceneFormat::Postcard)
            .unwrap();
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    assert!(!trace.blocks.is_empty());
    assert_eq!(output.scene, scene_before);
    assert_eq!(output.model, model_before);
    let scene_bytes_after =
        mathwright_scene::serialize(&output.scene, mathwright_scene::SceneFormat::Postcard)
            .unwrap();
    assert_eq!(scene_bytes, scene_bytes_after);
}

#[test]
fn hit_test_uses_half_open_bounds_depth_and_root_fallback() {
    let engine = engine_with_lm();
    let tex = r"\frac{a}{b}";
    let output = layout(&engine, tex, true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let fraction = single_block_with_role(&trace, BlockRole::Fraction);
    let atoms = blocks_with_role(&trace, BlockRole::Atom);
    let numerator = atoms
        .iter()
        .copied()
        .max_by(|left, right| left.baseline.total_cmp(&right.baseline))
        .unwrap();

    let glyph_item = trace
        .items
        .iter()
        .find(|item| item.block_id == numerator.id && !item.generated)
        .expect("numerator glyph item");
    let cx = (glyph_item.bounds.left + glyph_item.bounds.right) / 2.0;
    let cy = (glyph_item.bounds.bottom + glyph_item.bounds.top) / 2.0;
    let hit = hit_test(&trace, cx, cy);
    assert!(hit.hit && !hit.fallback);
    assert_eq!(hit.block_id, numerator.id);
    assert_eq!(hit.item_index, Some(glyph_item.index));
    let numerator_span = numerator.source_span.unwrap();
    assert_eq!(hit.source_span, Some(numerator_span));

    let rule_item = trace
        .items
        .iter()
        .find(|item| item.generated && item.block_id == fraction.id)
        .expect("rule item");
    let rx = (rule_item.bounds.left + rule_item.bounds.right) / 2.0;
    let ry = (rule_item.bounds.bottom + rule_item.bounds.top) / 2.0;
    let rule_hit = hit_test(&trace, rx, ry);
    assert!(rule_hit.hit);
    assert_eq!(rule_hit.block_id, fraction.id);
    assert_eq!(rule_hit.item_index, Some(rule_item.index));
    assert_eq!(rule_hit.source_span, fraction.source_span);

    // Right and top edges are exclusive.
    let right_edge = hit_test(&trace, numerator.x + numerator.width, numerator.baseline);
    assert_ne!(right_edge.block_id, numerator.id);
    let top_edge = hit_test(
        &trace,
        numerator.x + numerator.width / 2.0,
        numerator.baseline + numerator.ascent,
    );
    assert_ne!(top_edge.block_id, numerator.id);
    let inside_bottom_left = hit_test(&trace, numerator.x, numerator.baseline - numerator.descent);
    assert!(inside_bottom_left.hit);
    assert_eq!(inside_bottom_left.block_id, numerator.id);

    let miss = hit_test(&trace, -10.0, 10.0);
    assert!(!miss.hit && miss.fallback);
    assert_eq!(miss.block_id, output.model.root);
    assert_eq!(miss.item_index, None);
    assert_eq!(
        miss.source_span,
        block_by_id(&trace, output.model.root).source_span
    );

    // Every sampled interior point of a block resolves to that block or a descendant.
    for block in &trace.blocks {
        if block.width <= 0.0 || block.ascent + block.descent <= 0.0 {
            continue;
        }
        let x = block.x + block.width * 0.5;
        let y = block.baseline + (block.ascent - block.descent) * 0.5;
        let result = hit_test(&trace, x, y);
        assert!(result.hit, "block {} center missed", block.id);
        let resolved = block_by_id(&trace, result.block_id);
        assert!(resolved.item_range.start <= block.item_range.end);
        assert!(resolved.item_range.end >= block.item_range.start);
    }
}

#[test]
fn selection_rects_handle_single_multiple_nested_and_empty_spans() {
    let engine = engine_with_lm();
    let tex = "x+y+z";
    let output = layout(&engine, tex, true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());

    let x_span = span_of(tex, "x");
    let rects = selection_rects(&trace, x_span);
    assert_eq!(rects.len(), 1);
    let x_block = trace
        .blocks
        .iter()
        .find(|block| block.source_span == Some(x_span))
        .unwrap();
    assert_eq!(rects[0].block_id, x_block.id);
    assert!((rects[0].left - x_block.x).abs() < EPS);
    assert!((rects[0].right - (x_block.x + x_block.width)).abs() < EPS);
    assert!((rects[0].top - (x_block.baseline + x_block.ascent)).abs() < EPS);
    assert!((rects[0].bottom - (x_block.baseline - x_block.descent)).abs() < EPS);

    let across = selection_rects(&trace, SourceSpan::new(0, 3).unwrap());
    assert_eq!(across.len(), 3);
    let spans: Vec<SourceSpan> = across
        .iter()
        .map(|rect| block_by_id(&trace, rect.block_id).source_span.unwrap())
        .collect();
    assert_eq!(
        spans,
        vec![
            SourceSpan::new(0, 1).unwrap(),
            SourceSpan::new(1, 2).unwrap(),
            SourceSpan::new(2, 3).unwrap()
        ]
    );
    assert!(
        across
            .windows(2)
            .all(|pair| pair[0].block_id < pair[1].block_id)
    );

    let empty = selection_rects(&trace, SourceSpan::new(2, 2).unwrap());
    assert!(empty.is_empty());

    let frac_tex = r"x+\frac{a+b}{c}";
    let output = layout(&engine, frac_tex, true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let fraction_span = span_of(frac_tex, r"\frac{a+b}{c}");
    let fraction = trace
        .blocks
        .iter()
        .find(|block| block.role == BlockRole::Fraction)
        .unwrap();
    assert_eq!(fraction.source_span, Some(fraction_span));
    let frac_rects = selection_rects(&trace, fraction_span);
    assert_eq!(frac_rects.len(), 1);
    assert_eq!(frac_rects[0].block_id, fraction.id);
    let rule = trace
        .items
        .iter()
        .find(|item| item.block_id == fraction.id && item.generated)
        .unwrap();
    assert!(rule.bounds.top <= frac_rects[0].top + EPS);
    assert!(rule.bounds.bottom >= frac_rects[0].bottom - EPS);
    assert!(rule.bounds.left >= frac_rects[0].left - EPS);
    assert!(rule.bounds.right <= frac_rects[0].right + EPS);

    let numerator_span = span_of(frac_tex, "a+b");
    let numerator_rects = selection_rects(&trace, numerator_span);
    assert_eq!(numerator_rects.len(), 1);
    let numerator = block_by_id(&trace, numerator_rects[0].block_id);
    assert!(numerator.role == BlockRole::Row || numerator.role == BlockRole::Container);
    assert!(numerator.baseline > fraction.baseline);
    assert!(numerator_rects[0].top <= frac_rects[0].top + EPS);

    let partial = selection_rects(&trace, SourceSpan::new(1, 3).unwrap());
    assert_eq!(partial.len(), 1);
    assert!(
        block_by_id(&trace, partial[0].block_id)
            .source_span
            .is_some()
    );

    let standalone_tex = r"\frac{a}{b}";
    let output = layout(&engine, standalone_tex, true);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    let fraction = trace
        .blocks
        .iter()
        .find(|block| block.role == BlockRole::Fraction)
        .unwrap();
    let rects = selection_rects(&trace, span_of(standalone_tex, standalone_tex));
    assert_eq!(rects.len(), 1);
    assert_eq!(rects[0].block_id, fraction.id);
}

#[test]
fn trace_keeps_inkless_blocks_without_ink_and_nested_ranges() {
    let engine = engine_with_lm();
    let tex = r"x\,y";
    let output = layout(&engine, tex, false);
    let trace = trace_for(&engine, &output, &TraceFilter::default());
    assert_eq!(trace.items.len(), output.scene.items.len());
    let space = trace
        .blocks
        .iter()
        .find(|block| block.role == BlockRole::Space)
        .expect("space block");
    assert!(space.ink_bounds.is_none());
    assert_eq!(space.item_range.start, space.item_range.end);
    let parent = block_by_id(&trace, space.parent.unwrap());
    assert!(parent.item_range.start <= space.item_range.start);
    assert!(space.item_range.end <= parent.item_range.end);

    let phantom = layout(&engine, r"\phantom{x}", false);
    let trace = trace_for(&engine, &phantom, &TraceFilter::default());
    assert!(trace.items.is_empty());
    assert!(trace.blocks.iter().all(|block| block.ink_bounds.is_none()));
    assert!(trace.blocks.iter().all(|block| block.item_range == (0..0)));
}

#[test]
fn trace_works_on_ir_layout_without_engine_cache() {
    let engine = engine_with_lm();
    let document = parse(r"\sqrt{x}", &Limits::default()).unwrap();
    let output = layout_ir(&document, engine.fonts(), &Limits::default(), false).unwrap();
    let trace = build_trace(&output, engine.fonts(), &TraceFilter::default()).unwrap();
    trace.validate().unwrap();
    assert!(
        trace
            .blocks
            .iter()
            .any(|block| block.role == BlockRole::Radical)
    );
}
