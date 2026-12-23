# @mathwright/core for Node.js

Native N-API adapter for Node.js, Electron and server-side JavaScript.
The package ships a small loader and resolves one prebuilt platform package with the native addon.
Supported first-slice platforms are `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` and `win32-x64-msvc`.

## Install

```sh
npm install @mathwright/core
```

The unscoped bridge `mathwright` re-exports the same surface.

## Usage

Render an SVG formula from Node.js with the bundled font.

```js
const fs = require("node:fs");
const { MathwrightEngine } = require("@mathwright/core");

const engine = new MathwrightEngine({ cacheEntries: 16 });
const font = fs.readFileSync("fonts/latinmodern-math.otf");
const fontId = engine.registerFont("lm-math", font);
engine.setDefaultMathFont(fontId);

const svg = engine.renderSvg(
  "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
  { display: true, format: "tex", color: "#111827" },
  32,
);
console.log(svg);
```

## Development

```sh
cd crates/mathwright-node
npm ci
npm run build
node test/smoke.cjs ./mathwright.linux-x64-gnu.node ../../fonts/latinmodern-math.otf
```

The generated `binding.cjs` loads a local build first and then the matching `@mathwright/core-<platform>` package.
The adapter exposes layout, SVG, MathML, PDF, RGBA, Canvas commands, parsing, inspection, measurement, validation and capabilities.
`index.d.ts` declares typed options and result interfaces for capabilities, diagnostics, Math IR, measurements, validation and draw commands.
Render options accept `display`, `format` and a CSS hex `color`; `parse`, `inspect`, `measure` and `validate` default to auto-detection while rendering defaults to TeX.
`engine.setPreamble(text)` compiles and atomically replaces or clears the bounded TeX preamble on one engine, and an invalid preamble keeps the previous state.
Errors are JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message` and optional `offset`, `span`, `format`, `path` and `details` properties.
The package exports `parseMathwrightError(error)` to read those fields and normalize legacy `MW:` messages.

See [platform adapters](https://lipen.github.io/mathwright/docs/explanation/platform-adapters/) for the capability matrix and conformance rules.
