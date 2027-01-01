# @mathwright/wasm

Browser and bundler WebAssembly build of [Mathwright](https://lipen.github.io/mathwright/), a deterministic math layout and interchange runtime written in Rust.
It renders TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML and AST JSON to SVG, MathML, RGBA, PDF and Canvas commands, and ships the `<mathwright-formula>` custom element.

[Documentation](https://lipen.github.io/mathwright/docs/) · [Web guide](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) · [Web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) · [Playground](https://lipen.github.io/mathwright/playground/)

## Install

```sh
npm install @mathwright/wasm
```

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine({ cacheEntries: 16 });
const font = await fetch("/fonts/latinmodern-math.otf").then((r) => r.arrayBuffer());
engine.registerFont("lm-math", new Uint8Array(font));

const { svg, warnings } = engine.renderSvg(
  "\\frac{a+b}{c}",
  { display: true, format: "tex" },
  24,
);
console.log(svg, warnings);
```

Serve the bundled `fonts/latinmodern-math.otf` at that path or pass your own OpenType MATH font.
The package contains the full engine at the root and the `slim/` engine used by the custom element and SSR helpers.

- `@mathwright/wasm` exposes every input format and includes `renderPdf` and `renderRgba`.
- `@mathwright/wasm/slim` keeps every input format plus SVG, MathML, draw commands and text export, without `renderPdf` or `renderRgba`.
- The `<mathwright-formula>` element and `@mathwright/wasm/ssr` use the slim engine internally.

The package also contains the generated wasm-bindgen modules, `.wasm` binaries, TypeScript declarations, the custom element, SSR helpers and the bundled Latin Modern Math font.

## API overview

| Area | Methods |
|---|---|
| Parse and inspect | `parse`, `validate`, `inspect`, `measure` |
| Layout and Canvas | `layout`, `sourceRegions`, `inlineFragments`, `sceneToCommands` |
| Partial input | `layoutPartial`, `renderSvgPartial` |
| Render | `renderSvg`, `renderMathMl`, `renderRgba`, `renderPdf` |
| Text export | `exportText` |
| Fonts | `registerFont`, `registerTextFont`, `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks`, `fonts` |
| Engine | `setPreamble`, `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `limitsProfiles`, `capabilities`, `clearCache` |

- Convenience methods default to `tex`. Pass `format` for `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml`, `ast-json` or `auto`.
- Request options support `display`, `preamble`, partial request-scoped `limits`, `inspect` filters and render settings such as `colorMode`, `background`, `units`, `paint` and `viewport`.
- `layoutPartial` and `renderSvgPartial` opt into unfinished end-of-input TeX and Typst math with `complete` and `incomplete` markers using UTF-16 `span` and UTF-8 `byte_span`. `renderSvgPartial` also returns `width`, `ascent` and `descent` in `em` for one-call live previews.
- `sourceRegions(input, opts)` returns opt-in absolute source regions with `block_id`, `ir_node`, `role`, `depth`, UTF-16 `span`, UTF-8 `byte_span` and `bounds` in scene `em`.
- `inlineFragments(input, format, opts)` returns `inline-fragments/1` with self-contained breakable root-row fragments, local metrics, draw-command paths, UTF-8 source spans, gaps and break priorities; the host owns paragraph line breaking and wrap options are rejected.
- Zero is a literal limit and changing limits clears the cache.
- `renderSvg` returns `{ svg, warnings }`, `renderMathMl` returns `{ mathml, warnings }`, `renderRgba` returns raster metadata with `data`, and `renderPdf` returns PDF bytes.
- `exportText(input, target, opts)` accepts `tex`, `unicodemath` or `omml` and returns `{ text, format, losses, warnings }` for any input format.
- `renderPdf` is path-only by default and accepts `pdfText: true` to add Type3 glyphs with `ToUnicode` for browser selection and copy.
- For host-controlled layout, compose `measure` with `sceneToCommands` using `units: 'em'` and `paint: 'theme'`. The two payloads agree on geometry and draw commands contain no glyph ids. See [compose formulas in paragraphs](https://lipen.github.io/mathwright/docs/how-to/compose-formulas-in-paragraphs/).

Errors are JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, UTF-16 `span`, `byte_span`, `format`, `path` and `details`.
Status `12` is `io`, and invalid options, colors, preambles and limits are rejected before rendering.
The build has no native binaries or platform dependencies.

## Custom element

The `@mathwright/wasm/element` subpath exports a declarative `<mathwright-formula>` custom element.

```js
import "@mathwright/wasm/element";
```

```html
<mathwright-formula source="\frac{a+b}{c}"></mathwright-formula>
<mathwright-formula display>
  \int_0^1 x^2\,dx
</mathwright-formula>
```

| Attribute | Meaning |
|---|---|
| `source` | Formula text; falls back to the element text content |
| `format` | Input format, defaulting to `tex` |
| `display` | Boolean display style |
| `fit` | Display overflow mode: `scroll` by default, or `scale` to shrink to the container width |
| `wrap-width` | Optional display root row wrapping width in `em`; requires `display` |
| `wrap-align` | Optional wrapped line alignment: `center` by default, or `left`; requires `wrap-width` |
| `color` | CSS color; defaults to inherited `currentColor` |
| `font-url` | Optional custom OpenType MATH font URL |
| `text-font-url` | Optional whitespace-separated ordered text font URL chain for `\text{}` |
| `preamble` | Request-scoped TeX preamble for bounded macros |
| `streaming` | Boolean streaming mode for unfinished `tex` and `typst-math` input |
| `selectable` | Boolean opt-in selectable text layer carrying canonical TeX by default |
| `copy` | Selectable layer content: `tex`, `source` or `unicodemath`; ignored without `selectable` |
| `source-sync` | Boolean opt-in source region overlay, hover/pick events and `highlightSource()` API |
| `aria-label` | Optional accessible name |

- The element renders one SVG inside shadow DOM and shares one WASM engine and font cache across all elements on a page.
- Display formulas scroll horizontally by default, while `fit="scale"` shrinks them to the container width and `wrap-width` with `display` enables opt-in greedy line breaking of the root display row at top-level operators and explicit spaces. Wrapped lines are centered by default, and `wrap-align="left"` aligns them to the left edge.
- Inline formulas remain width-fitted for baseline alignment.
- The bundled Latin Modern Math font loads lazily on first render.
- `text-font-url` registers an ordered chain of OTF or TTF text fonts for `\text{}` without replacing the math font.
- Set `streaming` to render unfinished `tex` or `typst-math` chunks through partial layout.
- `appendSource(chunk)` appends input, `finishStreaming()` performs the strict final render, and `getIncomplete()` returns the last markers.
- `mathwright-render` detail adds `complete`, `streaming` and `incomplete`, while `getMathML()` and `getTeX()` stay `null` until the strict final render.
- `selectable` adds an `aria-hidden` transparent layer after a strict render, so dragging over the formula selects TeX without changing the default path-only SVG; `copy` selects `tex`, `source` or `unicodemath` content for that layer.
- `source-sync` adds a transparent SVG overlay and emits `mathwright-source-hover` and `mathwright-source-pick` with `{ block_id, ir_node, role, depth, span, byte_span, bounds }`; `getSourceRegions()` returns the regions and `highlightSource(span)` highlights a UTF-16 source range.
- Source-sync is client-only and skips SSR hydration; streaming renders omit regions until `finishStreaming()` completes.
- `render()` returns a Promise, `getMathML()` returns MathML Core or `null`, `getTeX()` returns canonical TeX or `null`, and `measure()` returns `measurements/1` in `em` without mutating the DOM.
- `mathwright-render` and `mathwright-error` events bubble across the shadow boundary.
- Failed renders keep a safe text fallback with `data-error`.
- The module exports `defineMathwrightElement()` and auto-defines the element when `customElements` exists.
- Top-level code does not touch DOM globals, so importing the element module during SSR is safe.

## Server-side rendering

The Node-only `@mathwright/wasm/ssr` subpath renders with the same slim WASM binary, bundled font and formatting helpers without a DOM.

```js
import { renderFormulaSvg, renderFormulaHtml } from "@mathwright/wasm/ssr";

const { svg, mathml, tex, warnings } = await renderFormulaSvg("\\frac{a+b}{c}", {
  display: true,
  preamble: "\\newcommand{\\R}{\\mathbb{R}}",
});

const html = await renderFormulaHtml("\\R^n", {
  preamble: "\\newcommand{\\R}{\\mathbb{R}}",
  ariaLabel: "R to the n",
});
```

- `renderFormulaSvg` returns deterministic SVG, MathML Core, canonical TeX, `measurements/1` in `em` and warnings.
- `renderFormulaSvg` and `renderFormulaHtml` accept `wrapWidth` in `em` with `display: true` to enable opt-in root display row line breaking, and `wrapAlign` (`center` or `left`) to choose line alignment.
- `renderFormulaHtml` returns a `<mathwright-formula>` host with a declarative shadow root and source text fallback, and the browser element hydrates it without an initial WASM or font request.
- `renderFormulaHtml` accepts `selectable: true` to include the same `aria-hidden` layer in the server-rendered shadow root, and `copy: "source" | "unicodemath"` selects its content instead of canonical TeX.
- Custom server fonts are passed as `Uint8Array` bytes together with `fontUrl` when needed.
- Text fonts are passed as an ordered `textFonts` array of `{ url, bytes }` entries; `renderFormulaHtml` emits `text-font-url` for hydration.
- Invalid options, alpha colors, non-TeX preambles and resource limits reject with normalized `MathwrightError` objects.

[Source and issues](https://github.com/Lipen/mathwright/tree/master/crates/mathwright-wasm) · [Full API reference](https://lipen.github.io/mathwright/docs/reference/surfaces/)

[MIT](https://github.com/Lipen/mathwright/blob/master/LICENSE-MIT) or [Apache-2.0](https://github.com/Lipen/mathwright/blob/master/LICENSE-APACHE)
