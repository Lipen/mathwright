---
title: "Choosing a rendering target"
description: "Mathwright separates layout from painting through an internal Scene and a shared color and draw-command contract."
---

Mathwright separates layout from painting through an internal Scene.
Every target consumes the same layout result, so choosing a target is about host needs rather than formula behavior.
The internal Scene is a backend seam without payload compatibility promises, while `trace/1` is the public editor geometry contract.
Draw commands use the public `draw-commands/1` schema.

## Layout and color mode

A Scene contains glyph ids, rule rectangles and typed path commands in `em`.
It also carries semantic groups and optional colors.
Render options supply scale and one shared color mode, so a cached Scene can be repainted at any size or color.
`ColorMode::Resolved` resolves default ink to an explicit color such as `RenderOptions.default_color`.
`ColorMode::CurrentColor` emits `currentColor` so the host theme controls default ink while explicit scene colors remain explicit.
SVG supports both modes and defaults to `currentColor` on every host.
Draw commands express the same policy through `paint: "resolved"` and `paint: "theme"`, with `resolved` as the default.
Raster and PDF require resolved colors and reject `currentColor` with `invalid_argument`.

## Target comparison

| Target | Best for | Strengths | Tradeoffs |
|---|---|---|---|
| SVG | Web, SSR, docs, `<img>` | Tiny vector output, theme-aware `currentColor`, responsive scaling | Paths only, use MathML Core for selectable semantics |
| PDF | Print, papers, attachments | Vector print quality, fixed page sizes, deterministic bytes | Resolved colors only, optional text layer |
| PNG | Thumbnails, OHOS `PixelMap`, chat previews | Universal raster format, exact pixel control | Resolution-bound and larger on disk |
| Draw commands | Web and ArkTS interactive canvases | Resolution independent redraw, theme switching, small transfer | Host owns drawing and hit testing |
| MathML Core | Accessibility and semantic search | Screen reader support and copyable semantics | Layout depends on browser math support |
| Trace | Editors and rich-text hosts | Scene-space blocks, source spans, hit-testing and selection | Geometry metadata rather than pixels |

SVG and PDF outputs contain only glyph paths, rectangles and stroked paths with optional fill or stroke.
No `<text>` element, embedded font or external reference is emitted, so viewers cannot substitute a different font.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/matrix-v2.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses" loading="lazy" />
</figure>

## Draw commands contract

`draw-commands/1` is canonical JSON with snake_case fields and a fixed schema.

```json
{
  "schema_version": "draw-commands/1",
  "units": "px",
  "paint": "resolved",
  "px_per_em": 24.0,
  "width": 120.5,
  "height": 40.0,
  "ascent": 28.0,
  "descent": 12.0,
  "items": [
    {
      "d": "M 0 0 L 10 0 L 10 10 Z",
      "fill": "#14181e",
      "stroke_width": 1.25
    }
  ]
}
```

`units` accepts `px` and `em`.
In `px` mode coordinates and sizes are pixels at `px_per_em`, the origin is the top-left of the canvas and y grows down.
The `px_per_em` field is present and positive.
In `em` mode coordinates, `width`, `height`, `ascent`, `descent` and `stroke_width` use root `em` units with y still growing down from the top, and `px_per_em` is absent or `null`.
The host scales geometry with its own transform and can draw at any size without new layout.
The baseline sits at `y = ascent` in both modes, which gives the host an immediate inline alignment anchor.
`paint` accepts `resolved` and `theme`.
In `resolved` mode all fill and stroke values are explicit CSS hex colors.
In `theme` mode items that used the default ink receive `currentColor`, while explicit scene colors stay hex.
Paths use a non-empty fill rule compatible with Canvas `Path2D`, and strokes use round caps and round joins.
Number formatting is deterministic, without scientific notation, with up to six digits after the point, trailing zeros removed and `-0` printed as `0`.
The element order is deterministic within one layout version and follows paint order.
A viewport lets the host crop and translate geometry to the viewport origin, and `cull: true` drops items whose bounds do not intersect the viewport.
`cull` is off by default, and without it a host still clips off-viewport elements when drawing.

## Why path-only vector output first?

Glyph outlines are already available from Skrifa for rasterization.
Reusing outlines for SVG and PDF guarantees that every target draws identical shapes with identical spacing.
It also avoids font subsetting, CID mapping and document-version-specific font embedding rules in the core backends.

## Rasterization

The raster backend paints the same glyph outlines, rules and paths with tiny-skia.
It requires resolved colors and rejects `currentColor`.
Output carries full metadata on every host: `width`, `height`, `row_stride`, `pixel_format`, `color_space`, `premultiplied` and `data`.
The default is straight sRGB RGBA8, and `premultiplied` output is available for host APIs such as OHOS `PixelMap`.
Explicit raster dimensions, premultiplied alpha and raster limits are available across hosts.
PNG encoding is an optional feature so the WASM build can hand raw pixels to `canvas` and let the browser encode PNG.

## Web hosts

The WASM adapter exposes SVG, RGBA pixels, PDF bytes, MathML, `trace/1`, `draw-commands/1` and editor selection helpers.
Canvas and `Path2D` hosts use the command list, while static pages can embed the SVG string directly.
SVG defaults to `currentColor` when no resolved color is requested.
The interactive playground in `web-demo/` exercises all targets from one layout.

## Desktop and native hosts

Rust hosts call the facade directly and can choose any backend.
C hosts use the C ABI and receive owned buffers for SVG, RGBA, `draw-commands/1` JSON, `trace/1` JSON and experimental Scene serialization.
The C ABI render options default to SVG `currentColor` through `mw_render_options_init`, while raster callers select resolved colors.
The desktop viewer uses the raster backend for preview and writes SVG, PNG and PDF exports.

## Platform hosts

OpenHarmony hosts use the N-API module and can display RGBA pixels through `PixelMap` or draw commands through `Path2D`.
OpenHarmony pixel maps require straight RGBA input and a fresh object per rerender, and async cancellation is reported as a host-local error outside the shared error kinds.
Node.js hosts can use the native `@mathwright/core` npm package or build `mathwright-wasm` for the `nodejs` target as a CI and smoke alternative.
See [platform adapters](../platform-adapters/) for the host matrix and [the architecture](../architecture/) for layer boundaries and [the Scene format reference](../../reference/scene-format/) for internal Scene and public trace details.
