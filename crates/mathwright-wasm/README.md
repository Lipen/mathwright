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
const svg = engine.renderSvg("\\frac{a+b}{c}", { display: true, format: "tex" }, 24);
const report = engine.validate("\\frac{", "tex");
```

The package contains the generated wasm-bindgen module, `.wasm` binary, typed TypeScript declarations and this README.
Result methods return typed objects for capabilities, parsing, inspection, measurements, validation and draw commands.
Render options accept `display`, `format` and a CSS hex `color`, and `clearCache()` resets layout cache entries.
`setPreamble(text)` compiles and atomically replaces or clears the bounded TeX preamble on one engine, and an invalid preamble keeps the previous state.
Errors are JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message` and optional source fields.
It has no native binaries and no platform dependencies.
See [render on the web](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) for browser setup and size gates.
