---
title: "How to embed Mathwright on OpenHarmony"
description: "The mathwright-ohos crate is an N-API module for ArkTS."
---

The `mathwright-ohos` crate is an N-API module for ArkTS.
The module name is `mathwright_ohos` and the shared library is `libmathwright_ohos.so`.
The shipped HAR contains `arm64-v8a` and `x86_64` libraries.
Release archives attach `mathwright-ohos-<version>.har` to GitHub Releases.
See [native hosts versus the web renderer](../../explanation/platform-adapters/) for the mobile mockups and native embedding boundary.

## Build the HAR

Install `cargo-ohos` and install the OpenHarmony SDK for API 20:

```sh
cargo install cargo-ohos --locked
cargo ohos init sdk --api 20
```

`cargo ohos init sdk` downloads SDK components into `~/.cache/cargo-ohos/ohos-sdk`.
Keep the default `--components all` when you also plan to assemble the demo HAP with `hvigor`.
`--components native` is enough for the cross-compiled HAR.

To use an SDK that is already installed elsewhere, set `OHOS_SDK_HOME` to its root directory:

```sh
export OHOS_SDK_HOME="$HOME/OpenHarmony/sdk"
```

Verify the environment from the repository root:

```sh
cargo ohos env --target aarch64-unknown-linux-ohos
```

The helper script builds both targets, stages the package and zips `dist/mathwright-ohos.har`:

```sh
bash demos/ohos/tools/build-ohos.sh
```

The package layout is:

```
package/
  oh-package.json5
  index.ets
  libs/index.d.ts
  libs/arm64-v8a/libmathwright_ohos.so
  libs/x86_64/libmathwright_ohos.so
```

Add the HAR to your module dependencies and run `ohpm install` from the project root.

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

For a shipping product, exclude `armeabi-v7a` prebuilt libraries in `build-profile.json5` when the product only ships the verified ABIs.

```json5
{
  "app": {
    "products": [
      {
        "name": "default",
        "compileSdkVersion": "20",
        "targetSdkVersion": "20",
        "compatibleSdkVersion": "20",
        "runtimeOS": "OpenHarmony",
        "buildOption": {
          "nativeLib": {
            "filter": {
              "excludes": ["**/armeabi-v7a/*.so"]
            }
          }
        }
      }
    ]
  }
}
```

## Minimal ArkTS page

Place `fonts/latinmodern-math.otf` under `entry/src/main/resources/rawfile/fonts/` and copy this page to `entry/src/main/ets/pages/Index.ets`.

```ts
import common from '@ohos.app.ability.common';
import image from '@ohos.multimedia.image';
import { MathwrightEngine, parseMathwrightError } from 'mathwright-ohos';

interface FormulaPreview {
  pixels: image.PixelMap;
  width: number;
  height: number;
}

@Entry
@Component
struct FormulaPage {
  @State preview: FormulaPreview | undefined = undefined;
  @State errorText: string = '';
  private engine: MathwrightEngine | undefined = undefined;

  async aboutToAppear(): Promise<void> {
    try {
      const context = getContext(this) as common.UIAbilityContext;
      const engine = new MathwrightEngine({ cacheEntries: 256 });
      const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
      const fontId = engine.registerFont('lm-math', font);
      engine.setDefaultMathFont(fontId);
      const result = engine.renderRgba('\\frac{a+b}{c}', { display: true }, vp2px(28));
      const pixels = await image.createPixelMap(result.data.buffer as ArrayBuffer, {
        size: { width: result.width, height: result.height },
        pixelFormat: image.PixelMapPixelFormat.RGBA_8888,
        alphaType: image.AlphaType.UNPREMUL,
        editable: false,
      });
      this.engine = engine;
      this.preview = { pixels, width: result.width, height: result.height };
    } catch (error) {
      this.errorText = parseMathwrightError(error as Error).message;
    }
  }

  aboutToDisappear(): void {
    this.engine?.dispose();
    this.engine = undefined;
  }

  build() {
    Column({ space: 12 }) {
      if (this.preview !== undefined) {
        Image(this.preview.pixels)
          .width(px2vp(this.preview.width))
          .height(px2vp(this.preview.height))
          .objectFit(ImageFit.None)
      }
      if (this.errorText.length > 0) {
        Text(this.errorText)
          .fontSize(13)
          .fontColor('#B42318')
      }
    }
    .padding(24)
    .width('100%')
    .height('100%')
  }
}
```

## Register rawfile fonts

Put the font under `resources/rawfile/fonts/latinmodern-math.otf`.
Read it once at startup with `getRawFileContent`.

```ts
import common from '@ohos.app.ability.common';
import { MathwrightEngine } from 'mathwright-ohos';

const context = getContext(this) as common.UIAbilityContext;
const engine = new MathwrightEngine({ cacheEntries: 256 });
const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
const id = engine.registerFont('lm-math', font);
engine.setDefaultMathFont(id);
```

The constructor takes an explicit options object because optional N-API arguments have ROM compatibility issues. `registerFont` selects the font as default when no math font is registered yet.

`engine.setPreamble(text)` compiles and atomically replaces the engine-scoped TeX preamble on one engine.
An empty string clears it, an invalid preamble keeps the previous state, and embedded NUL bytes become a normal parse error.
The preamble affects only TeX input.
Request options accept a request-scoped `preamble` without changing engine state or clearing the shared cache.
Convenience options default `format` to `tex`, while `auto` must be passed explicitly.

`engine.limits()`, `engine.setLimits(limits)`, `engine.defaultLimits()`, `engine.resetLimits()` and `engine.limitsProfiles()` expose the 16-field limits contract and the `default` and `untrusted` profiles.
Every limits field is literal including zero.
`engine.fonts()` returns the `fonts/1` report, and `engine.addTextFontFallback(id)`, `engine.setTextFontFallbacks(ids)` and `engine.clearTextFontFallbacks()` manage the text fallback chain used by `\text{}`.
A missing text cluster produces a `text_missing_glyph` warning with `.notdef`, while a missing math glyph remains a fatal `MissingGlyph` error.
Warnings are returned alongside layout and render results, and draw commands use `draw-commands/1` with `units`, `paint` and `stroke_width`.

`engine.exportText(input, target, opts)` returns canonical TeX, UnicodeMath or OMML as `{ text, format, losses, warnings }`, and `engine.speech(input, opts)` returns `{ text, document, warnings }` with a `speech/1` plan and basic English text.
Both methods accept request options and default to `tex` input.

## Display formulas as PixelMap

```ts
const pxPerEm = vp2px(24);
const info = engine.layout(tex, { display: true });
const result = engine.renderRgba(tex, { display: true }, pxPerEm);
const pixels = await image.createPixelMap(result.data.buffer as ArrayBuffer, {
  size: { width: result.width, height: result.height },
  pixelFormat: image.PixelMapPixelFormat.RGBA_8888,
  alphaType: image.AlphaType.UNPREMUL,
  editable: false,
});
```

`renderRgba` returns straight RGBA bytes in a `Uint8Array`.
Pass `result.data.buffer` to `createPixelMap` and always set `PixelMapPixelFormat.RGBA_8888`.
Do not reuse or mutate a PixelMap in place, because ArkUI `Image` does not observe the change.
Create a new PixelMap for each rerender.

## Inline formulas with ImageSpan

Place an `ImageSpan` inside `Text` so ArkUI owns line breaking.
Compute the baseline offset from `layout()` metrics.

```ts
Text() {
  Span('Inline: ')
  ImageSpan(pixelMap)
    .width(px2vp(result.width))
    .height(px2vp(result.height))
    .verticalAlign(ImageSpanAlignment.BASELINE)
    .baselineOffset(px2vp(info.descent * pxPerEm))
}
```

The formula baseline sits `ascent` below the top edge and `descent` above the bottom edge.
Lifting the image by `descent` aligns the formula baseline with the text baseline.

## Accessibility

`PixelMap` and `ImageSpan` do not expose formula text to the ArkUI accessibility tree.
Build an accessible label with `engine.speech(tex, opts)` and attach it to the component that renders the formula.

```ts
const tex = '\\frac{a+b}{c}';
const pxPerEm = vp2px(24);
const info = engine.layout(tex, { display: true });
const result = engine.renderRgba(tex, { display: true }, pxPerEm);
const pixels = await image.createPixelMap(result.data.buffer as ArrayBuffer, {
  size: { width: result.width, height: result.height },
  pixelFormat: image.PixelMapPixelFormat.RGBA_8888,
  alphaType: image.AlphaType.UNPREMUL,
  editable: false,
});
const speechText = engine.speech(tex, { display: true }).text;

Image(pixels)
  .width(px2vp(result.width))
  .height(px2vp(result.height))
  .accessibilityText(speechText);
```

For inline formulas, set `accessibilityText` on the outer `Text`.
`ImageSpan` does not expose accessibility attributes in ArkUI, so include the speech label in the accessible sentence.

```ts
Text() {
  Span('Inline formula: ')
  ImageSpan(pixels)
    .width(px2vp(result.width))
    .height(px2vp(result.height))
    .verticalAlign(ImageSpanAlignment.BASELINE)
    .baselineOffset(px2vp(info.descent * pxPerEm))
  Span(' is rendered inline.')
}
.accessibilityText(`Inline formula: ${speechText} is rendered inline.`);
```

For localized or screen-reader-tuned speech, pass the `speech/1` `document` from `engine.speech()` to an external speech engine instead of the basic English `text`.

## Vector drawing on Canvas

```ts
const commands = engine.sceneToCommands(tex, { display: false }, vp2px(20));
for (const item of commands.items) {
  const path = new Path2D(item.d);
  if (item.fill) {
    ctx.fillStyle = item.fill;
    ctx.fill(path);
  }
}
```

`sceneToCommands` returns device pixel coordinates with y pointing down.

## Async rendering and cancellation

```ts
const result = await engine.renderRgbaAsync(tex, { display: true }, vp2px(24));
```

The work runs on a worker thread through an ohos-rs `Task`.
If the engine font set changes before a queued task starts, the task rejects with a host-local `MathwrightError` where `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"`.
This cancellation is outside the shared `ErrorKind` and `mw_status` model.
OHOS capabilities report the same fields as other hosts, and common status 12 remains `io`.

## PNG data URI convenience

```ts
const { dataUri } = engine.renderPngDataUri(tex, { display: false }, vp2px(20));
```

This method returns `{ dataUri, warnings }` where `dataUri` is a `data:image/png;base64,...` string for `Image` or `ImageSpan` sources.

## Errors

Native errors are JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, `span` and `byte_span` objects, and optional `format`, `path` and `details` object properties.
The host-local cancellation error stays outside the shared kinds.
Use `parseMathwrightError` from the HAR entry point to read the structured fields and normalize legacy `MW:` messages.

```ts
import { parseMathwrightError } from 'mathwright-ohos';

try {
  engine.layout('\\unknowncommand{x}', {});
} catch (error) {
  const parsed = parseMathwrightError(error as Error);
  console.error(parsed.status, parsed.kind, parsed.code, parsed.stage, parsed.span?.start, parsed.message);
}
```

## Lifecycle and toolchain notes

Never rely on unloading the Rust `.so`, because OHOS emulated TLS makes `dlclose` crash. `dispose()` clears the layout cache while the native handle and shared library stay loaded for the process.
Exclude `armeabi-v7a` prebuilt libraries with `buildOption.nativeLib.filter.excludes` when shipping only two architectures.
Set `OHOS_SDK_HOME` or `DEVECO_SDK_HOME` to the SDK root that contains version directories such as `20/`.
The demo project lives in `demos/ohos/` and carries the full integration example.
