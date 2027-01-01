# @mathwright/core

Native Node.js addon for [Mathwright](https://lipen.github.io/mathwright/), a deterministic math layout and interchange runtime written in Rust.
It works in Node.js, Electron and worker threads and renders TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML and AST JSON to SVG, MathML, RGBA, PDF and Canvas commands.

[Documentation](https://lipen.github.io/mathwright/docs/) · [Node.js guide](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/#use-from-nodejs) · [Examples](https://lipen.github.io/mathwright/docs/examples/) · [Playground](https://lipen.github.io/mathwright/playground/)

## Install

```sh
npm install @mathwright/core
```

The package resolves the matching prebuilt addon for Linux x64 or arm64, macOS x64 or arm64, or Windows x64.
The unscoped `mathwright` package re-exports the same API.

## Quick start

Register any OpenType `MATH` font, such as Latin Modern Math from the Mathwright repository.

```js
const fs = require("node:fs");
const { MathwrightEngine } = require("@mathwright/core");

const engine = new MathwrightEngine({ cacheEntries: 16 });
const fontId = engine.registerFont("lm-math", fs.readFileSync("fonts/latinmodern-math.otf"));
engine.setDefaultMathFont(fontId);

const { svg, warnings } = engine.renderSvg(
  "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
  { display: true, format: "tex" },
  32,
);

console.log(svg, warnings);
```

## API overview

| Area | Methods |
|---|---|
| Parse and inspect | `parse`, `validate`, `inspect`, `measure` |
| Layout and Canvas | `layout`, `inlineFragments`, `sceneToCommands` |
| Render | `renderSvg`, `renderMathMl`, `renderRgba`, `renderPdf` |
| Text and speech | `exportText`, `speech` |
| Fonts | `registerFont`, `registerTextFont`, `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks`, `fonts` |
| Engine | `setPreamble`, `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `limitsProfiles`, `capabilities`, `clearCache` |

Convenience methods default to `tex`.
Pass `format` to use `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml`, `ast-json` or `auto`.
`RequestOptions` covers `format`, `display`, `preamble`, partial request-scoped `limits` and `inspect` filters, while `LayoutOptions` adds `wrapWidth`, `wrapAlign` and render or draw settings such as `colorMode`, `background`, `units`, `paint` and `viewport`. Non-layout operations reject wrap settings, and `inlineFragments` also rejects wrap settings.
Request overrides do not mutate engine state.
The module also exports `version()`, `abiVersion()` and `parseMathwrightError(error)`.

## Errors

Failed calls throw JavaScript `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, `span`, `byte_span`, `format`, `path` and `details`.
Use `parseMathwrightError(error)` to read normalized fields or legacy `MW:` messages.

## TypeScript

`index.d.ts` declares typed inputs, options and results for capabilities, Math IR, inspection, measurements, validation, fonts, diagnostics, `draw-commands/1` and `inline-fragments/1`.
For host-controlled layout, compose `measure` with `sceneToCommands` using `units: 'em'` and `paint: 'theme'`.
The two payloads agree on geometry and draw commands contain no glyph ids.
See [compose formulas in paragraphs](https://lipen.github.io/mathwright/docs/how-to/compose-formulas-in-paragraphs/).
SVG uses `currentColor` by default, raster output returns straight RGBA metadata, and PDF returns a `Buffer`.

[Source and issues](https://github.com/Lipen/mathwright/tree/master/crates/mathwright-node) · [Full API reference](https://lipen.github.io/mathwright/docs/reference/surfaces/#nodejs-n-api-api)

[MIT](https://github.com/Lipen/mathwright/blob/master/LICENSE-MIT) or [Apache-2.0](https://github.com/Lipen/mathwright/blob/master/LICENSE-APACHE)
