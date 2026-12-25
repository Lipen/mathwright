# @mathwright/wasm

WebAssembly adapter for Mathwright for browsers and bundlers.

## Install

```sh
npm install @mathwright/wasm
```

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine({ cacheEntries: 16 });
const font = await fetch(new URL("./fonts/latinmodern-math.otf", import.meta.url)).then((r) => r.arrayBuffer());
engine.registerFont("lm-math", new Uint8Array(font));
const result = engine.renderSvg("\\frac{a+b}{c}", { display: true, format: "tex" }, 24);
console.log(result.svg, result.warnings);
const report = engine.validate("\\frac{", "tex", null);
```

The package contains the generated wasm-bindgen module, `.wasm` binary, typed TypeScript declarations and this README.
Result methods return typed objects for capabilities, parsing, inspection, measurements, validation, fonts, trace and snake_case `draw-commands/1`.
All convenience APIs default to TeX; pass `format: "auto"` explicitly to auto-detect input. Options accept a request-scoped `preamble`, a partial `limits` override, `inspect` filters, and SVG/raster/draw/trace settings such as `colorMode`, `background`, `units`, `paint` and `includeItems`.
`limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose limits and the `default` and `untrusted` profiles.
Zero is a literal limit and changing limits clears the cache.
`layout` returns warnings with the metrics, `renderSvg` returns `{ svg, warnings }`, `renderMathMl` returns `{ mathml, warnings }`, and `renderRgba` returns `{ width, height, row_stride, pixel_format, color_space, premultiplied, data, warnings }`.
`setPreamble(text)` compiles and atomically replaces or clears the bounded TeX preamble on one engine, and an invalid preamble keeps the previous state.
Errors are JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, UTF-16 `span`, `byte_span`, `format`, `path` and a `details` object for kind-specific values. Status `12` is `io`.
Capabilities expose only shared contract fields, and inspection returns `document`, `model`, `fonts` and `diagnostics` sections.
It has no native binaries and no platform dependencies.
See [render on the web](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) for browser setup and size gates.
