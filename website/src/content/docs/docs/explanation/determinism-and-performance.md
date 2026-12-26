---
title: "Determinism and performance"
description: "The same input, options, font bytes and layout version produce byte-identical geometry on every host."
---

Mathwright treats layout as a pure function. Given the same input bytes, input format, display flag, preamble, effective limits, font bytes and layout version, layout produces byte-identical geometry on every supported host.

## Determinism guarantees

- **Stable item order:** Scene items follow layout order and never depend on hash iteration order. Font selection uses registration order and never pointer values or hash order.
- **Explicit font input:** Registered font bytes and the ordered text fallback chain are part of the layout key. The same fonts and chain produce the same glyph ids, positions and warnings.
- **Stable serialization:** SVG, PDF and `draw-commands/1` output depends only on geometry, outlines, scale, color mode and render options. PDF writes objects in a fixed order without timestamps. Number formatting uses fixed precision, removes trailing zeros and prints `-0` as `0`.
- **Portable arithmetic:** Layout uses f64 with ordered operations, and WASM follows the same arithmetic as native builds. Scene and layout version numbers are internal identifiers, so changing layout algorithms is a maintenance action rather than a public schema change.

## Layout cache

The engine keeps a bounded LRU cache keyed by input bytes, input format, display flag, layout version, effective limits, preamble fingerprint and font fingerprint. The font fingerprint covers registered font bytes, default math and text fonts and the text fallback chain order.

Changing limits or applying a limits profile clears the cache because limits affect errors and output. A request-scoped preamble enters the key without mutating engine state. Request overrides are validated per call, and a result produced under looser limits is never reused for a stricter request.

The cache is bounded by entry count and approximate Scene byte size. `Engine::clear_cache`, host `clearCache()` and `mw_engine_clear_cache` release cached layouts promptly.

## What costs time?

- Font parsing happens once per registration and is the largest fixed cost for short sessions.
- Parsing and layout scale with input tokens and Scene items.
- Outline conversion is cached by font, glyph id and style.
- SVG string building scales with glyph count and outline complexity, while rasterization scales with pixel area and path length.
- HarfRust shaping runs only for `\text{}` and styled token runs. Text fallback tries chain fonts only for clusters the current font does not cover.
- The `untrusted` profile uses a larger input byte budget and lowers node, grid, output, raster and cache budgets for external input.

## Benchmarks

Criterion benchmarks live in `crates/mathwright-core/benches/layout.rs`, `crates/mathwright-scene/benches/serialize.rs`, `crates/mathwright-svg/benches/svg.rs`, `crates/mathwright-raster/benches/raster.rs` and `crates/mathwright-font/benches/font.rs`. Run one package at a time:

```sh
cargo bench -p mathwright-core --bench layout
```

Recorded sample baselines live in `crates/mathwright-core/benches/baselines.md`. Ordinary formulas lay out in tens of microseconds, and cache hits stay near sixty nanoseconds.

## Regression checks

CI and nightly workflows run unit tests, corpus warnings, golden snapshots and pixel goldens. The nightly workflow also runs fuzz smoke, C ABI smoke and the WASM size gate. Local `just check` runs `cargo deny`. Golden snapshots cover Scene JSON and SVG. Any layout change that alters geometry updates the snapshots and public measurement or draw-command examples intentionally.

## Subset fonts and determinism

A subset font preserves determinism only when glyph ids are preserved. Use the `pyftsubset --retain-gids` procedure in [verify font subsets](../../how-to/verify-font-subsets/) to keep Scene glyph ids identical to the full font.
