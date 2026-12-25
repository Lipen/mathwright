---
title: "Determinism and performance"
description: "Given the same input, format, preamble, limits, font bytes and internal layout version, layout produces byte-identical results."
---

## Determinism guarantees

Given the same input bytes, input format, display flag, preamble, effective limits, font bytes and internal `LAYOUT_VERSION`, layout produces byte-identical [`Scene`](../../reference/scene-format/) values.
Scene items are emitted in stable layout order and do not depend on hash iteration order.
Font selection uses registration order, never pointer values or hash order.
The text fallback chain order is part of the font fingerprint, so the same chain and bytes produce the same glyph ids, positions and Scene.
Serialization with postcard produces equal bytes for equal Scenes at internal version `1`.
SVG and PDF output depend only on the Scene, font outlines, scale, color mode and render options.
The PDF writer emits objects in fixed order and omits creation timestamps, so equal inputs produce equal PDF bytes.
Draw commands emit items in paint order with deterministic numeric formatting, trailing zeros removed and `-0` printed as `0`.

Floating-point results use f64 in layout and f32 only at the render boundary.
Layout and serialization rely on IEEE-754 arithmetic and ordered operations without hash-order dependence.
SVG, PDF and draw command number formatting uses fixed precision, and WASM follows the same f64 operations as native builds.
Scene and layout versions are internal identifiers, so bumping `LAYOUT_VERSION` is a maintenance action rather than a public schema change.

## Layout cache

The engine keeps an LRU cache keyed by input bytes, input format, display flag, layout version and font fingerprint.
The font fingerprint covers registered font bytes, default math and text fonts, the text fallback chain order and the preamble fingerprint.
Request-scoped preambles enter the cache key without mutating engine state.
Changing limits or applying a limits profile clears the cache because limits affect layout errors and output.
Request limits overrides are validated per call, and a result produced under looser limits is never reused for a stricter request.
Cache entries store the complete `LayoutOutput` including its warnings.

The cache is bounded by entry count and approximate Scene byte budget.
When the budget is exceeded, the least recently used entries are evicted.
`Engine::clear_cache`, host `clearCache()` and `mw_engine_clear_cache` release cached layouts promptly.

## What costs time?

- Font parsing happens once per registration and is the largest fixed cost for short sessions.
- Parser and layout are proportional to input tokens and scene items.
- Outline conversion is cached by font, glyph id and style.
- SVG string building is proportional to glyph count and outline complexity.
- Rasterization cost scales with pixel area and glyph path length.
- Text shaping with Harfrust runs only for `\text{}` and styled token runs, and text fallback tries chain fonts only for clusters the current font does not cover.
- Trace and selection computations run only when an editor requests them and do not change Scene or draw commands.
- The `untrusted` profile lowers input, node, grid, output and raster budgets, while `editor` raises cache and font budgets for interactive use.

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
Any layout change that alters output must update snapshots intentionally.
Because Scene is internal and `trace/1`, `draw-commands/1` and `measurements/1` are public contracts, public geometry changes update their schemas, golden examples and documentation.

## Subset fonts and determinism

A subset font is deterministic only when glyph ids are preserved.
Use the `pyftsubset --retain-gids` procedure in [verify font subsets](../../how-to/verify-font-subsets/) to keep Scene glyph ids identical to the full font.
