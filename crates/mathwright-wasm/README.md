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
Result methods return typed objects for capabilities, parsing, inspection, measurements, validation, fonts and snake_case `draw-commands/1`.
All convenience APIs default to TeX; pass `format: "auto"` explicitly to auto-detect input. Options accept a request-scoped `preamble`, a partial `limits` override, `inspect` filters, and SVG/raster/draw settings such as `colorMode`, `background`, `units` and `paint`.
`limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose limits and the `default` and `untrusted` profiles.
Zero is a literal limit and changing limits clears the cache.
`layout` returns warnings with the metrics, `renderSvg` returns `{ svg, warnings }`, `renderMathMl` returns `{ mathml, warnings }`, and `renderRgba` returns `{ width, height, row_stride, pixel_format, color_space, premultiplied, data, warnings }`.
`setPreamble(text)` compiles and atomically replaces or clears the bounded TeX preamble on one engine, and an invalid preamble keeps the previous state.
Errors are JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, UTF-16 `span`, `byte_span`, `format`, `path` and a `details` object for kind-specific values. Status `12` is `io`.
Capabilities expose only shared contract fields, and inspection returns `document`, `model`, `fonts` and `diagnostics` sections.
It has no native binaries and no platform dependencies.
See [render on the web](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) for browser setup and size gates.

## Custom element

The package exports a declarative `<mathwright-formula>` custom element through the `@mathwright/wasm/element` subpath.

```js
import "@mathwright/wasm/element";
```

```html
<mathwright-formula source="\frac{a+b}{c}"></mathwright-formula>
<mathwright-formula display>\int_0^1 x^2\,dx</mathwright-formula>
```

The element accepts `source`, `format`, `display`, `color`, `font-url` and `aria-label`.
`format` defaults to `tex`, and `source` falls back to the element text content.
It renders one SVG with `role="img"` inside shadow DOM and inherits `currentColor` unless `color` is set.
The bundled Latin Modern Math font is included in the package and fetched lazily once per page.
All elements on a page share one WASM module, one engine and one font cache.
A changing `font-url` registers another math font once and switches the shared engine default before each synchronous render.

The module exports `defineMathwrightElement()` and auto-defines the element when `customElements` exists.
Set `globalThis.MATHWRIGHT_ELEMENT_AUTO_DEFINE = false` before importing the module to define the element yourself.
Top-level code does not touch DOM globals, so importing the module during SSR is safe.
Formula layout still happens in the browser through WASM.

`render()` returns a Promise, `getMathML()` returns the current MathML Core string or `null`, and `mathwright-render` and `mathwright-error` events bubble and cross the shadow boundary.
Errors are normalized objects with `code`, `kind`, `offset` and `message`, and failed renders show a safe text fallback with `data-error`.
The package includes `element.js`, `element.d.ts`, `fonts/latinmodern-math.otf` and the font license file.
See [use the web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) for attributes, events and browser examples.
