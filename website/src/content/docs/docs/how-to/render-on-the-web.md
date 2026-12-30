---
title: "How to render Mathwright formulas on the web"
description: "The mathwright-wasm crate builds a browser package with wasm-bindgen and publishes it as @mathwright/wasm."
---

The `mathwright-wasm` crate builds a browser package with wasm-bindgen and publishes it as `@mathwright/wasm`.
It exposes path draw commands for Canvas, self-contained SVG, straight RGBA pixels, PDF bytes, MathML, fonts reporting and limits.

<figure class="mw-shot">
  <img src="/mathwright/assets/docs/playground.png" alt="Mathwright web Playground rendering a formula with the browser WASM package" />
  <figcaption>The zero-install web Playground runs the same engine through `@mathwright/wasm`.</figcaption>
</figure>

## Install or build the package

```sh
npm install @mathwright/wasm
```

```js
import init, { MathwrightEngine } from "@mathwright/wasm";
```

For a local build run:

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

The full CI size budget is at most 3 MiB raw and 1.25 MiB gzip.
The `@mathwright/wasm/slim` budget is at most 2.5 MiB raw and 1 MiB gzip; it keeps all input formats and omits only the PDF and raster backends.
The `<mathwright-formula>` element and `@mathwright/wasm/ssr` use the slim engine internally.

Serve `mathwright_wasm.js` and `mathwright_wasm_bg.wasm` from the same directory or let your bundler emit the `.wasm` asset.

## Use from Node.js

For Node.js, Electron or server-side JavaScript install the native N-API package instead of `@mathwright/wasm`.

```sh
npm install @mathwright/core
```

```js
const fs = require("node:fs");
const { MathwrightEngine } = require("@mathwright/core");

const engine = new MathwrightEngine({ cacheEntries: 16 });
const font = fs.readFileSync("fonts/latinmodern-math.otf");
const fontId = engine.registerFont("lm-math", font);
engine.setDefaultMathFont(fontId);

console.log(engine.renderSvg("\\frac{a+b}{c}", { display: true }, 32).svg);
```

`@mathwright/core` selects a prebuilt platform package for Linux x64, Linux arm64, macOS x64, macOS arm64 or Windows x64.
The unscoped `mathwright` package re-exports the same API.
Node also exposes `exportText(input, target, opts)` for canonical TeX, UnicodeMath and OMML text and `speech(input, opts)` for the `speech/1` plan with basic English text.

## Initialize and register fonts

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const fontBytes = new Uint8Array(await (await fetch("/fonts/latinmodern-math.otf")).arrayBuffer());
const id = engine.registerFont("lm-math", fontBytes);
engine.setDefaultMathFont(id);
```

The package contains the full `mathwright_wasm.js`, `mathwright_wasm_bg.wasm` and declarations at the root, the slim variant under `slim/`, and a README.
The staged package manifest has name `@mathwright/wasm` and version equal to the workspace version.
The WASM build contains no font data, and the host must fetch or bundle an OpenType MATH font and pass its bytes.
`registerFont` automatically selects the font as default when no default exists.
`registerTextFont(name, bytes)` registers a text font for `\text{}` shaping.
`addTextFontFallback(id)`, `setTextFontFallbacks(ids)` and `clearTextFontFallbacks()` manage the ordered text fallback chain, and `fonts()` returns the `fonts/1` report.
A missing text cluster produces a `text_missing_glyph` warning with `.notdef`, while a missing math glyph remains a fatal `MissingGlyph` error.

## Limits and profiles

`engine.limits()` returns the active 16-field resource limits, `defaultLimits()` returns the compiled defaults, `limitsProfiles()` returns the `default` and `untrusted` profiles, `setLimits(limits)` merges a partial override into the active limits, and `resetLimits()` restores the defaults.
Every limits field is literal including zero.
Request options accept a partial `limits` override for one call without modifying engine limits.
For untrusted input, validate first with the chosen profile and then render with the same policy.

## Set a TeX preamble

`engine.setPreamble(text)` compiles and atomically replaces the engine-scoped bounded TeX preamble on one engine.
An empty string clears it, an invalid preamble keeps the previous state, and a failed compile throws `MathwrightError` with the parse offset inside the preamble text.
The preamble affects only TeX input, and installing the same preamble again preserves the layout cache.
Request options accept a `preamble` field for one call without changing engine state or clearing the shared cache.

```js
engine.setPreamble("\\newcommand{\\R}{\\mathbb{R}}");
const { svg } = engine.renderSvg("\\R", { display: true }, 32);
engine.setPreamble("");
```

## Render SVG

```js
const result = engine.renderSvg("\\frac{a+b}{c}", { display: true }, 32);
document.getElementById("preview").innerHTML = result.svg;
```

`renderSvg` returns `{ svg, warnings }`.
The SVG string is a complete `<svg>` element with `<title>` and `role="img"`.
It works inside `<img>`, Shadow DOM and sanitizer policies that allow only paths and rectangles.
SVG defaults to `currentColor` when no color is supplied.
Pass `colorMode: "resolved"` with a `color` hex string to bake explicit colors.

## Draw on Canvas with Path2D

```js
const commands = engine.sceneToCommands("\\int_0^1 x^2\\,dx", { display: false }, 24);
ctx.clearRect(0, 0, commands.width, commands.height);
for (const item of commands.items) {
  const path = new Path2D(item.d);
  if (item.fill) {
    ctx.fillStyle = item.fill;
    ctx.fill(path);
  }
  if (item.stroke) {
    ctx.strokeStyle = item.stroke;
    ctx.lineWidth = item.stroke_width ?? 1;
    ctx.stroke(path);
  }
}
```

`sceneToCommands` returns canonical `draw-commands/1` with snake_case fields `schema_version`, `units`, `paint`, `width`, `height`, `ascent`, `descent` and `items` containing `d`, `fill`, `stroke` and `stroke_width`. `px_per_em` is present in `px` mode and omitted in `em` mode.
By default it emits pixel coordinates with y growing down from the top left and resolved colors.
Pass `units: "em"` and `paint: "theme"` to reuse one layout across scales and themes, with default ink as `currentColor`.
Pass `cull: true` with a viewport to drop items outside the visible region.
Every `d` string contains only `M`, `L`, `Q`, `C` and `Z`.

## Render RGBA pixels

```js
const image = engine.renderRgba("\\frac{a}{b}", { display: false }, 24);
const pixels = new Uint8ClampedArray(image.data);
const imageData = new ImageData(pixels, image.width, image.height);
canvas.getContext("2d").putImageData(imageData, 0, 0);
```

`renderRgba` returns `{ width, height, row_stride, pixel_format, color_space, premultiplied, data, warnings }`.
The data buffer is an `ArrayBuffer` of straight sRGB RGBA8 bytes by default.
Rasterization requires resolved colors and rejects `currentColor`.
Pass `premultiplied: true` for premultiplied alpha or explicit `widthPx` and `heightPx` for fixed raster dimensions.
PNG encoding is intentionally left to the browser through `canvas.toBlob`.

## Render vector PDF

```js
const pdf = engine.renderPdf("\\frac{a}{b}", { display: true }, 24);
const blob = new Blob([pdf], { type: "application/pdf" });
const url = URL.createObjectURL(blob);
```

`renderPdf` returns a `Uint8Array` containing a complete vector PDF document with resolved colors.
The third argument is points per `em`.
Pass `pdfText: true` in the options to emit a Type3 text layer with `ToUnicode` for browser selection and copy, matching `PdfTextMode::Text` in Rust. The default remains path-only.

## Render MathML for accessibility

```js
const result = engine.renderMathMl("\\frac{a}{b}", { display: true });
document.getElementById("semantic").innerHTML = result.mathml;
```

`renderMathMl` returns `{ mathml, warnings }` with a MathML Core `<math>` element derived from [canonical Math IR](../../reference/input-formats/).

## Export canonical TeX, UnicodeMath or OMML

```js
const exported = engine.exportText("\\frac{a}{b}", "tex", { display: true });
console.log(exported.text, exported.losses, exported.warnings);
```

`exportText(input, target, opts)` accepts `tex`, `unicodemath` or `omml` and any supported input format through `opts.format`.
It returns `{ text, format, losses, warnings }`, and `opts.preamble` applies a request-scoped TeX preamble without mutating engine state.
The `<mathwright-formula>` element exposes the same canonical TeX through `getTeX()`, and `@mathwright/wasm/ssr` returns it as `tex` from `renderFormulaSvg`.
This gives a host Copy as TeX action that works for non-TeX inputs and does not depend on browser PDF text extraction.

## Measure for inline layout

```js
const metrics = engine.layout("x^2 + 1 = 0", { display: false });
const widthPx = metrics.width * pxPerEm;
const heightPx = (metrics.ascent + metrics.descent) * pxPerEm;
const baselineFromTop = metrics.ascent * pxPerEm;
```

`layout` returns `{ width, ascent, descent, warnings }` in `em`.
Multiply by `pxPerEm` to size an inline canvas or image.
`measure` returns `measurements/1` with `baseline`, `ink_bounds` and `layout_fingerprint`.
The `<mathwright-formula>` element exposes the same result through `await formula.measure()`.

## Render unfinished input

Partial rendering is opt-in and supports only explicit `tex` and `typst-math` formats.
Strict `layout`, `renderSvg` and other methods keep their existing behavior.

```js
const partial = engine.layoutPartial("\\frac{a}{", { format: "tex", display: true });
const partialSvg = engine.renderSvgPartial("\\frac{a}{", { format: "tex", display: true }, 32);
if (!partialSvg.complete) {
  console.log(partialSvg.incomplete);
}
```

`layoutPartial` returns `{ complete, incomplete, width, ascent, descent, warnings }` in `em`.
`renderSvgPartial` returns `{ svg, warnings, complete, incomplete, width, ascent, descent }`, so a live preview needs one partial layout call per render.
Complete input matches the strict result, and incomplete input reports markers with `code`, `message`, a UTF-16 `span` and a UTF-8 `byte_span`.
Recovery only handles unfinished end-of-input constructs, while genuine errors and resource limits still throw.
An incomplete result renders SVG only, so PNG and PDF actions stay disabled until the input is complete.
`<mathwright-formula>` uses the same partial path in its `streaming` mode with `appendSource()` chunks and `finishStreaming()` for the strict final render.
See [Use the web component](../use-web-component/) for the element lifecycle and events.

## Errors

Failures throw an `Error` named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, `span` and `byte_span` objects, and nullable `format`, `path` and `details` properties.

```js
try {
  engine.renderSvg("\\unknowncommand{x}", {}, 24);
} catch (error) {
  console.error(error.name, error.status, error.kind, error.code, error.stage, error.span, error.byte_span, error.details, error.message);
}
```

`kind` values are `invalid_argument`, `parse`, `unsupported`, `missing_glyph`, `font`, `resource_limit`, `scene`, `render`, `internal`, `ir`, `frontend` and `io`.
Numeric `status` values run from 1 to 12 with the same mapping as the C ABI, and status 12 is `io`.
The module also exports `version()` and `abiVersion()`.

## Select input format

Render and request methods accept an optional `format` field in the options object.
The default format is `tex`.
The other values are `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` and explicit `auto`.

```js
const mathml = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
const svg = engine.renderSvg(mathml, { display: true, format: "mathml" }, 32);
const omml = '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>';
const ommlSvg = engine.renderSvg(omml, { display: false, format: "omml" }, 32);
const unknown = engine.validate("\\frac{", "tex");
const report = engine.inspect("{a+b}/c", "unicodemath", { display: false });
```

## Inspect, measure and validate without rendering

The `MathwrightEngine` class exposes `capabilities()`, `parse(input, format?, opts?)`, `inspect(input, format?, opts?)`, `measure(input, format?, opts?)` and `validate(input, format?, opts?)`.
These methods return typed objects with `schema_version` without rendering and use the same limits and error codes as every other host.
`inspect` accepts `sections`, `depth`, `limit` and `offset` through `opts` or the nested `inspect` field.
`validate` returns `{ valid, format, diagnostics }` with schema version instead of throwing for invalid input.
`new MathwrightEngine({ cacheEntries })` configures the layout cache, and `clearCache()` resets it.
The generated declaration file includes interfaces for capabilities, diagnostics, Math IR, measurements, validation, fonts and draw commands.
Node.js exposes the same typed result shapes and request options, with host-native buffer types such as `Uint8Array` RGBA data and `Buffer` PDF bytes.
A Node.js build of the same WASM package is checked by `node-smoke.cjs` in CI.

## Try the playground

For a drop-in HTML tag see [Use the web component](../use-web-component/).
Open the [live Playground](/mathwright/playground/) on the documentation site for a zero-install WASM demo.
For local development run the same playground from the repository.

```sh
just playground
```

The recipe builds the WASM package, stages `playground/` with `pkg/` and `fonts/` into `target/playground` and serves only that directory with `python3`.
It binds `127.0.0.1` on a free port chosen by the operating system and prints the URL to open directly.
Pass an explicit port with `just playground 8765` when you need a stable address.

The playground fetches Latin Modern Math and STIX Two Math from the staged `fonts/` directory.
It exposes seven input formats and SVG, Canvas, PNG and MathML render views plus Parse, Inspect, Measure, Validate, Capabilities, Fonts and Exports data views.
The Astro Playground page wraps the same body in the shared site header with theme and language controls.
Grouped examples with live previews, Canvas pan and zoom, PNG background presets, partial selection, MathML and JSON copy and on-demand PDF downloads live in the shared `demo.mjs`.
Every view and action is backed by the same WASM engine.
The Astro build stages `demo.mjs`, `playground.css`, the WASM package and fonts into `website/public/playground/` through `website/scripts/stage-local.mjs`.
