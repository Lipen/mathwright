# mathwright-ohos

OpenHarmony N-API adapter for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/integral-light.svg">
  <img src="../../website/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2">
</picture>

The module name is `mathwright_ohos` and the built shared library is `libmathwright_ohos.so`.
`MathwrightEngine` exposes font registration, layout, SVG, straight RGBA, PNG data URI, Canvas commands, parsing, inspection, measurement, validation and capabilities to ArkTS.
Errors are JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message` and optional `offset`, `span`, `format`, `path` and `details` properties, and `parseMathwrightError(error)` reads them with a legacy `MW:` fallback.
Background RGBA cancellation rejects with status `12` and kind `cancelled`.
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
```

`renderRgba` returns straight RGBA bytes in a `Uint8Array`.
Pass `result.data.buffer` to `image.createPixelMap` with `PixelMapPixelFormat.RGBA_8888` and `AlphaType.UNPREMUL`.
`setPreamble(text)` compiles and atomically replaces or clears the bounded TeX preamble on one engine, and an invalid preamble keeps the previous state.

See [embed on OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) and [platform adapters](https://lipen.github.io/mathwright/docs/explanation/platform-adapters/).
