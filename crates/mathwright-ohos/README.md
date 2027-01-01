# mathwright-ohos

OpenHarmony N-API adapter for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/integral-light.svg">
  <img src="../../website/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2">
</picture>

This crate builds the `mathwright_ohos` N-API module as `libmathwright_ohos.so` for ArkTS applications.
It exposes the same math IR, layout, limits and structured errors as the other Mathwright hosts through `MathwrightEngine`.

## Build the HAR

```sh
cargo install cargo-ohos --version 0.3.7 --locked
cargo ohos init sdk --api 20
bash demos/ohos/tools/build-ohos.sh
```

`cargo ohos init sdk` caches the SDK in `~/.cache/cargo-ohos/ohos-sdk`.
If the SDK is already installed elsewhere, set `OHOS_SDK_HOME` to its root directory.
The script builds `arm64-v8a` and `x86_64` libraries, stages the module and writes `dist/mathwright-ohos.har`.

## Usage

```ts
import { MathwrightEngine } from 'mathwright-ohos';

const engine = new MathwrightEngine({ cacheEntries: 256 });
const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
const fontId = engine.registerFont('lm-math', font);
engine.setDefaultMathFont(fontId);

const result = engine.renderSvg('\\frac{a+b}{c}', { display: true }, vp2px(24));
console.log(result.svg, result.warnings);
```

- Convenience methods default to TeX; pass `format: "auto"` explicitly to auto-detect input.
- `RequestOptions` supports `display`, `format`, request-scoped `preamble`, partial `limits` and `inspect` filters. `LayoutOptions` extends it with `wrapWidth`, `wrapAlign` and render or draw options such as `colorMode`, `background`, `units` and `paint`; non-layout operations reject wrap settings.
- `renderSvg` returns `{ svg, warnings }` and `renderMathMl` returns `{ mathml, warnings }`.
- `exportText(input, target, opts)` returns `{ text, format, losses, warnings }` for canonical TeX, UnicodeMath or OMML text, and `speech(input, opts)` returns `{ text, document, warnings }` with a `speech/1` plan and basic English text.
- `inlineFragments(input, format, opts)` returns `inline-fragments/1` with self-contained breakable root-row fragments, gaps and break priorities; the host owns paragraph line breaking.
- `renderRgba` returns `{ width, height, row_stride, pixel_format, color_space, premultiplied, data, warnings }` with straight RGBA bytes.
- Pass `result.data.buffer` to `image.createPixelMap` with `PixelMapPixelFormat.RGBA_8888` and `AlphaType.UNPREMUL`.
- `renderPngDataUri` returns `{ dataUri, warnings }`, and `sceneToCommands` returns `draw-commands/1` paths for `Path2D`.
- For host-controlled placeholders, compose `measure` with `sceneToCommands` using `units: 'em'` and `paint: 'theme'`. See [compose formulas in paragraphs](https://lipen.github.io/mathwright/docs/how-to/compose-formulas-in-paragraphs/).

## Limits, preamble and errors

- `limits()`, `setLimits()`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose the full camelCase limits surface.
- Zero is a literal limit, and changing limits clears the cache.
- `setPreamble(text)` compiles and atomically replaces or clears the engine TeX preamble, while request-scoped `preamble` options never mutate it.
- Failed calls throw JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, UTF-16 `span`, `byte_span`, `format`, `path` and `details`.
- `parseMathwrightError(error)` reads those fields with a legacy `MW:` fallback, and status `12` is `io`.
- Async cancellation is host-local with `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"` and `stage = "host"`.

The module stays loaded for the whole process because OpenHarmony emulated TLS crashes on `dlclose`, and `dispose()` clears caches only.
Capabilities expose only shared contract fields, advertise `svg`, `png`, `rgba`, `canvas-commands`, `mathml`, `tex`, `unicodemath`, `omml`, `speech` and `inline-fragments` outputs, `limitsProfiles()` returns `default` and `untrusted`, and inspection returns `document`, `model`, `fonts` and `diagnostics`.

See [embed on OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) and [platform adapters](https://lipen.github.io/mathwright/docs/explanation/platform-adapters/).
