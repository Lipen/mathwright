# mathwright-ohos

OpenHarmony N-API adapter for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/integral-light.svg">
  <img src="../../website/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2">
</picture>

The module name is `mathwright_ohos` and the built shared library is `libmathwright_ohos.so`.
`MathwrightEngine` exposes font registration and fallback chains, limits and profiles, layout with warnings, SVG, straight RGBA, PNG data URI, Canvas draw commands, parsing, inspection with filters, measurement, validation, fonts, trace, hit-testing, selection rectangles and capabilities to ArkTS.
All convenience APIs default to TeX; pass `format: "auto"` explicitly to auto-detect input.
`LayoutOptions` accepts `display`, `format`, request-scoped `preamble`, a partial `limits` override, `inspect` filtering (`sections`, `depth`, `limit`, `offset`) and render/draw/trace options such as `colorMode`, `background`, `units` and `paint`.
Errors are JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, UTF-16 `span` in the input string, `byte_span` for wire comparison, `format`, `path` and a `details` object for kind-specific values, and `parseMathwrightError(error)` reads them with a legacy `MW:` fallback.
Status `12` is `io`.
There is no shared `cancelled` status, and background RGBA cancellation rejects with a host-local error carrying `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"` and `stage = "host"`.
Capabilities expose only shared contract fields, `limitsProfiles()` returns the `default` and `untrusted` profiles, and inspection returns `document`, `model`, `fonts` and `diagnostics` sections.
The module stays loaded for the whole process because OpenHarmony emulated TLS makes `dlclose` of a Rust library crash, and `dispose()` only clears caches.

## Build the HAR

```sh
cargo install cargo-ohos --version 0.3.7 --locked
export OHOS_SDK_NATIVE="$HOME/OpenHarmony/sdk/20/native"
bash ohos-demo/tools/build-ohos.sh
```

The script builds `arm64-v8a` and `x86_64` libraries, stages the package and zips `dist/mathwright-ohos.har`.

## Add to an app

Add the HAR to the module `oh-package.json5` dependencies and run `ohpm install`.

```json5
{
  "dependencies": {
    "mathwright-ohos": "file:../libs/mathwright-ohos.har"
  }
}
```

```sh
ohpm install
```

See the [OpenHarmony host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) for a minimal ArkTS page and the ABI filter.

## Example

```ts
import { MathwrightEngine } from 'mathwright-ohos';

const engine = new MathwrightEngine({ cacheEntries: 256 });
const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
const id = engine.registerFont('lm-math', font);
engine.setDefaultMathFont(id);
const svg = engine.renderSvg('\\frac{a+b}{c}', { display: true }, vp2px(24));
console.log(svg.svg, svg.warnings);
```

`renderSvg` returns `{ svg, warnings }`, `renderMathMl` returns `{ mathml, warnings }`, and `renderRgba` returns `{ width, height, row_stride, pixel_format, color_space, premultiplied, data, warnings }` with straight RGBA bytes in `data`.
Pass `result.data.buffer` to `image.createPixelMap` with `PixelMapPixelFormat.RGBA_8888` and `AlphaType.UNPREMUL`.
`renderPngDataUri` returns `{ dataUri, warnings }`.
`setPreamble(text)` compiles and atomically replaces or clears the bounded TeX preamble on one engine, and an invalid preamble keeps the previous state; request-scoped `preamble` in options does not mutate it.
`limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose the complete camelCase limits surface; `EngineOptions.cacheEntries` remains a constructor shortcut. Zero in `Limits` is a literal limit.

See [embed on OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) and [platform adapters](https://lipen.github.io/mathwright/docs/explanation/platform-adapters/).
