---
title: Playground
description: Run Mathwright in the browser with TeX, UnicodeMath, MathML and AST JSON inputs, rendering tabs and inspection tools.
---

# Playground

The live playground runs entirely in your browser through the Mathwright WASM build and the bundled fonts.
No formula, font or result is sent to a server.
Use it to compare output targets, test input formats, inspect Math IR and metrics, and see structured errors without installing anything.

<iframe class="mw-playground-frame" src="assets/playground/" title="Mathwright interactive playground" loading="lazy" style="width: 100%; min-height: 1120px; border: 1px solid var(--md-default-fg-color--lightest); border-radius: 12px;"></iframe>

If the embedded playground does not fit your window, open the [standalone playground](assets/playground/) in a new tab.

## What to try

- Choose TeX, UnicodeMath, MathML, AST JSON or automatic detection in the input format selector.
- Type or paste a formula and watch it re-render reactively with live mode enabled.
- Use the sample buttons for fractions, roots, sums, matrices, limits, integrals, styles and an intentional error.
- Switch between the Render mode and the Inspect & data mode.
- In Render mode switch between SVG, Canvas, PNG, PDF and MathML tabs.
- In Inspect & data mode open Parse, Inspect, Measure, Validate, Capabilities, Fonts and Exports tabs to see the same data returned by the Rust, C ABI, Node.js and OpenHarmony APIs.
- Change the font between Latin Modern Math and STIX Two Math and compare metrics and glyph shapes.
- Read font metrics and coverage in the Fonts tab and deterministic export sizes and SHA-256 hashes in the Exports tab.
- Trigger the error sample and read the structured `MathwrightError` code, kind, offset and message.

## What the tabs show

| Tab | Data |
|---|---|
| SVG | Self-contained path-only SVG with currentColor inheritance |
| Canvas | Pixel-space `Path2D` commands from `sceneToCommands` |
| PNG | Straight RGBA raster rendered from the same Scene |
| PDF | Vector PDF bytes and download |
| MathML | MathML Core generated from the parsed document |
| Parse | `ParsedInput` with canonical Math IR, diagnostics and losses |
| Inspect | `Inspection` with Math IR, virtual model, font metrics, coverage and diagnostics |
| Measure | `Measurements` with width, ascent, descent, height, baseline and fingerprints |
| Validate | `ValidationReport` without throwing on invalid input |
| Capabilities | `capabilities/1` document for the WASM host |
| Fonts | Font metrics, `MATH` metadata, glyph counts and requested coverage for registered fonts |
| Exports | Sizes and SHA-256 hashes for SVG, PDF, MathML and Canvas commands plus PNG dimensions when rasterized |

## Run it locally

```sh
just web-demo
```

The recipe builds the WASM package, stages only the playground files, fonts and `pkg/` into `target/web-demo`, and serves that directory on a free loopback port.
The same source files are staged into the documentation site by `just docs-stage-playground`.

## Reproduce a tab from the CLI or library

The playground is not a separate engine.
Every tab maps to a public operation that is also available through the CLI, Rust facade, C ABI and N-API adapters.
See [Examples](examples.md) and the [Input formats reference](reference/input-formats.md) for the full surface.
