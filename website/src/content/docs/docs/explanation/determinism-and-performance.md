---
title: "Determinism and performance"
description: "Given the same TeX input, display flag, font bytes and LAYOUT_VERSION, layout produces byte-identical Scene values."
---

## Determinism guarantees

Given the same TeX input, display flag, font bytes and `LAYOUT_VERSION`, layout produces byte-identical [`Scene`](../../reference/scene-format/) values.
Scene items are emitted in stable layout order and do not depend on hash iteration order.
Font selection uses registration order, never pointer values or hash order.
Serialization with postcard produces equal bytes for equal Scenes.
SVG and PDF output depend only on the Scene, font outlines, scale and color options.
The PDF writer emits objects in fixed order and omits creation timestamps, so equal inputs produce equal PDF bytes.

Floating-point results use f64 in layout and f32 only at the render boundary.
Layout and serialization rely on IEEE-754 arithmetic and ordered operations without hash-order dependence.
SVG number formatting uses fixed precision, and WASM follows the same f64 operations as native builds.

## Layout cache

The engine keeps an LRU cache keyed by input text, layout version and font fingerprint.
The fingerprint changes when fonts are registered or default fonts change.
Changing limits clears the cache because limits affect layout errors and output.
Cache entries store the complete `LayoutOutput` including warnings.

The cache is bounded by entry count and approximate Scene byte budget.
When the budget is exceeded, the least recently used entries are evicted.
`Engine::clear_cache` is available when an application wants to release memory promptly.

## What costs time?

- Font parsing happens once per registration and is the largest fixed cost for short sessions.
- Parser and layout are proportional to input tokens and scene items.
- Outline conversion is cached by font, glyph id and style.
- SVG string building is proportional to glyph count and outline complexity.
- Rasterization cost scales with pixel area and glyph path length.
- Text shaping with Harfrust runs only for `\text{}` and styled token runs.

## Benchmarks

Criterion benchmarks live in `crates/mathwright-core/benches/layout.rs`, `crates/mathwright-scene/benches/serialize.rs`, `crates/mathwright-svg/benches/svg.rs`, `crates/mathwright-raster/benches/raster.rs` and `crates/mathwright-font/benches/font.rs`.
Run one package at a time:

```sh
cargo bench -p mathwright-core --bench layout
```

Recorded sample baselines live in `crates/mathwright-core/benches/baselines.md`.
Ordinary formulas lay out in tens of microseconds, and cache hits stay near sixty nanoseconds.

## Regression checks

CI runs unit tests, corpus warnings, golden snapshots, pixel golden, fuzz smoke, C ABI smoke, WASM size gate and `cargo deny`.
The golden corpus snapshots both postcard-derived Scene JSON and SVG.
Any layout change that alters output must update snapshots intentionally and bump `LAYOUT_VERSION` when the public Scene contract changes.

## Subset fonts and determinism

A subset font is deterministic only when glyph ids are preserved.
Use the `pyftsubset --retain-gids` procedure in [verify font subsets](../../how-to/verify-font-subsets/) to keep Scene glyph ids identical to the full font.
