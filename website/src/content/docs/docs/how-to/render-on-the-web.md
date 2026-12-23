---
title: "How to render Mathwright formulas on the web"
description: "The mathwright-wasm crate builds a browser package with wasm-bindgen and publishes it as @mathwright/wasm."
---

The `mathwright-wasm` crate builds a browser package with wasm-bindgen and publishes it as `@mathwright/wasm`.
It exposes path draw commands for Canvas, self-contained SVG and straight RGBA pixels.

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

The CI size gate requires raw size at most 2.5 MiB and gzip size at most 900 KiB.
The measured size after wasm-opt is under 2.2 MiB raw and under 850 KiB gzip.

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

console.log(engine.renderSvg("\\frac{a+b}{c}", { display: true }, 32));
```

`@mathwright/core` selects a prebuilt platform package for Linux x64, Linux arm64, macOS x64, macOS arm64 or Windows x64.
The unscoped `mathwright` package re-exports the same API.

## Initialize and register a font

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const fontBytes = new Uint8Array(await (await fetch("/fonts/latinmodern-math.otf")).arrayBuffer());
const id = engine.registerFont("lm-math", fontBytes);
engine.setDefaultMathFont(id);
```

The package contains `mathwright_wasm.js`, `mathwright_wasm_bg.wasm`, both declaration files and a README.
The staged package manifest has name `@mathwright/wasm` and version equal to the workspace version.

The WASM build contains no font data.
The host must fetch or bundle an OpenType MATH font and pass its bytes. `registerFont` automatically selects the font as default when no default exists. `registerTextFont(name, bytes)` registers a text font for `\text{}` shaping.

## Set a TeX preamble

`engine.setPreamble(text)` compiles and atomically replaces the active bounded TeX preamble on one engine.
An empty string clears it, an invalid preamble keeps the previous state, and a failed compile throws `MathwrightError` with the parse offset inside the preamble text.
The preamble affects only TeX input, and installing the same preamble again preserves the layout cache.

```js
engine.setPreamble("\\newcommand{\\R}{\\mathbb{R}}");
const svg = engine.renderSvg("\\R", { display: true }, 32);
engine.setPreamble("");
```

## Render SVG

```js
const svg = engine.renderSvg("\\frac{a+b}{c}", { display: true }, 32);
document.getElementById("preview").innerHTML = svg;
```

The returned string is a complete `<svg>` element with `<title>` and `role="img"`.
It works inside `<img>`, Shadow DOM and sanitizer policies that allow only paths and rectangles.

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
    ctx.lineWidth = item.strokeWidth ?? 1;
    ctx.stroke(path);
  }
}
```

Commands use device pixel coordinates with y growing down from the top left.
Every `d` string contains only `M`, `L`, `Q`, `C` and `Z`.
Pass an optional `color` hex string in `opts` to override the default color for items without an explicit color. `sceneToCommands`, `renderRgba` and `renderPdf` honor this option, while SVG keeps `currentColor` inheritance.

## Render RGBA pixels

```js
const image = engine.renderRgba("\\frac{a}{b}", { display: false }, 24);
const pixels = new Uint8ClampedArray(image.data);
const imageData = new ImageData(pixels, image.width, image.height);
canvas.getContext("2d").putImageData(imageData, 0, 0);
```

The buffer is an `ArrayBuffer` of straight RGBA bytes.
PNG encoding is intentionally left to the browser through `canvas.toBlob`.

## Render vector PDF

```js
const pdf = engine.renderPdf("\\frac{a}{b}", { display: true }, 24);
const blob = new Blob([pdf], { type: "application/pdf" });
const url = URL.createObjectURL(blob);
```

`renderPdf` returns a `Uint8Array` containing a complete path-only PDF document.
The third argument is points per `em`.

## Render MathML for accessibility

```js
const mathml = engine.renderMathMl("\\frac{a}{b}", { display: true });
document.getElementById("semantic").innerHTML = mathml;
```

The returned string is a MathML Core `<math>` element derived from [canonical Math IR](../../reference/input-formats/).

## Measure for inline layout

```js
const metrics = engine.layout("x^2 + 1 = 0", { display: false });
const widthPx = metrics.width * pxPerEm;
const heightPx = (metrics.ascent + metrics.descent) * pxPerEm;
const baselineFromTop = metrics.ascent * pxPerEm;
```

The returned metrics are `{ width, ascent, descent }` in `em`.
Multiply by `pxPerEm` to size an inline canvas or image.

## Errors

Failures throw an `Error` named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message` and optional `offset`, `span`, `format`, `path` and `details` properties.

```js
try {
  engine.renderSvg("\\unknowncommand{x}", {}, 24);
} catch (error) {
  console.error(error.name, error.status, error.kind, error.code, error.stage, error.offset, error.message);
}
```

`kind` values are `invalid_argument`, `parse`, `unsupported`, `missing_glyph`, `font`, `resource_limit`, `scene`, `render`, `internal`, `ir`, `frontend`, `cancelled` and `io`.
Numeric `status` values run from 1 to 13 with the same mapping as the C ABI.
The module also exports `version()` returning the package version string.

## Select input format

Render methods accept an optional `format` field in the options object.
The default format is `tex`.
The other values are `typst-math`, `unicodemath`, `mathml`, `omml`, `ast-json` and `auto`.

```js
const mathml = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
const svg = engine.renderSvg(mathml, { display: true, format: "mathml" }, 32);
const omml = '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>';
const ommlSvg = engine.renderSvg(omml, { display: false, format: "omml" }, 32);
const unknown = engine.validate("\\frac{", "tex");
const report = engine.inspect("{a+b}/c", "unicodemath", { display: false });
```

## Inspect, measure and validate without rendering

The `MathwrightEngine` class exposes `capabilities()`, `parse(input, format?, opts?)`, `inspect(input, format?, opts?)`, `measure(input, format?, opts?)` and `validate(input, format?)`.
These methods return typed objects without rendering and use the same limits and error codes as every other host. `validate` returns `{ valid, format, diagnostics }` instead of throwing for invalid input.
`new MathwrightEngine({ cacheEntries })` configures the layout cache, and `clearCache()` resets it.
The generated declaration file includes interfaces for capabilities, diagnostics, losses, Math IR, measurements, validation and draw commands.
Node.js uses the same typed result objects and accepts `format` and `color` in its render options.
A Node.js build of the same WASM package is checked by `node-smoke.cjs` in CI.

## Try the playground

Open the [live Playground](/mathwright/playground/) on the documentation site for a zero-install WASM demo.
For local development run the same playground from the repository.

```sh
just web-demo
```

The recipe builds the WASM package, stages `web-demo/` with `pkg/` and `fonts/` into `target/web-demo` and serves only that directory with `python3`.
It binds `127.0.0.1` on a free port chosen by the operating system and prints the URL to open directly.
Pass an explicit port with `just web-demo 8765` when you need a stable address.
A manual server works the same way after `just web-stage`.

```sh
just web-stage
python3 -u -m http.server 8765 --bind 127.0.0.1 --directory target/web-demo
```

The playground fetches Latin Modern Math and STIX Two Math from the staged `fonts/` directory.
It exposes six input formats and SVG, Canvas, PNG and MathML render views plus Parse, Inspect, Measure, Validate, Capabilities, Fonts and Exports data views.
The Playground also provides a shared header with theme and language controls, grouped examples with live previews, Canvas pan and zoom, PNG background presets, partial selection and copy in MathML and JSON outputs, and on-demand PDF downloads.
Every view and action is backed by the same WASM engine.
The Astro documentation build stages the identical playground into `website/public/playground/` through `website/scripts/stage-local.mjs`.
