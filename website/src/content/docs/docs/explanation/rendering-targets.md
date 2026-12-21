---
title: "Choosing a rendering target"
description: "Mathwright separates layout from painting through Scene."
---

Mathwright separates layout from painting through Scene.
Every target consumes the same layout result, so choosing a target is about host needs rather than formula behavior.

## Scene is the contract

A Scene contains glyph ids, rule rectangles and typed path commands in `em`.
It also carries semantic groups and optional colors.
Scale and host color live in render options, so a cached Scene can be repainted at any size or color.

## Target comparison

| Target | Best for | Strengths | Tradeoffs |
|---|---|---|---|
| SVG | Web, SSR, docs, `<img>` | Tiny vector output, CSS color inheritance, responsive scaling | Path-only output is not selectable text |
| PDF | Print, papers, attachments | Vector print quality, fixed page sizes, deterministic bytes | Path-only output is not selectable text and has no tagged structure yet |
| PNG | Thumbnails, OHOS `PixelMap`, chat previews | Universal raster format, exact pixel control | Resolution-bound and larger on disk |
| Canvas commands | Web and ArkTS interactive canvases | Resolution independent redraw, small transfer | Host owns drawing and hit testing |
| MathML Core | Accessibility and semantic search | Screen reader support and copyable semantics | Layout depends on browser math support |

SVG and PDF outputs contain only glyph paths, rectangles and stroked paths with optional fill or stroke.
No `<text>` element, embedded font or external reference is emitted, so viewers cannot substitute a different font.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/matrix-v2.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses" loading="lazy" />
</figure>

## Why path-only vector output first?

Glyph outlines are already available from Skrifa for rasterization.
Reusing outlines for SVG and PDF guarantees that every target draws identical shapes with identical spacing.
It also avoids font subsetting, CID mapping and document-version-specific font embedding rules in the core backends.
Text extraction and tagged PDF can be layered on later through MathML or associated files.

## Rasterization

The raster backend paints the same glyph outlines, rules and paths with tiny-skia.
Output is straight RGBA by default and can be premultiplied for host APIs such as OHOS `PixelMap`.
PNG encoding is an optional feature so the WASM build can hand raw pixels to `canvas` and let the browser encode PNG.

## Web hosts

The WASM adapter exposes SVG, RGBA pixels, PDF bytes, MathML and Scene draw commands.
Canvas and `Path2D` hosts use the command list, while static pages can embed the SVG string directly.
The interactive playground in `web-demo/` exercises all targets from one layout.

## Desktop and native hosts

Rust hosts call the facade directly and can choose any backend.
C hosts use the C ABI and receive owned buffers for SVG, RGBA, draw command JSON and Scene serialization.
The desktop viewer uses the raster backend for preview and writes SVG, PNG and PDF exports.

## Platform hosts

OpenHarmony hosts use the N-API module and can display RGBA pixels through `PixelMap` or draw commands through `Path2D`.
OpenHarmony pixel maps require straight RGBA input and a fresh object per rerender.
Node.js hosts can use the native `@mathwright/core` npm package or build `mathwright-wasm` for the `nodejs` target as a CI and smoke alternative.
See [platform adapters](../platform-adapters/) for the host matrix and [the architecture](../architecture/) for layer boundaries and [the Scene format reference](../../reference/scene-format/) for field details.
