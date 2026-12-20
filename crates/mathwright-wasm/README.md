# @mathwright/wasm

WebAssembly adapter for Mathwright for browsers and bundlers.

## Install

```sh
npm install @mathwright/wasm
```

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const font = await fetch(new URL("./fonts/latinmodern-math.otf", import.meta.url)).then((r) => r.arrayBuffer());
engine.registerFont("lm-math", new Uint8Array(font));
const svg = engine.renderSvg("\\frac{a+b}{c}", { display: true, format: "tex" }, 24);
```

The package contains the generated wasm-bindgen module, `.wasm` binary, TypeScript declarations and this README.
It has no native binaries and no platform dependencies.
See [render on the web](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) for browser setup and size gates.
