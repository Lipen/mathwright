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
- Use the sample buttons for fractions, roots, sums, matrices, limits, integrals, styles and an intentional error.
- Switch between SVG, Canvas, PNG, PDF and MathML render tabs.
- Open Parse, Inspect, Measure, Validate and Capabilities tabs to see the same data returned by the Rust, C ABI, Node.js and OpenHarmony APIs.
- Change the font between Latin Modern Math and STIX Two Math and compare metrics and glyph shapes.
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
