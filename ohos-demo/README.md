# Mathwright OpenHarmony demo and integration guide

Mathwright ships an N-API module (`libmathwright_ohos.so`) inside an OHOS HAR package.
The module wraps the same Rust engine as the C ABI and WASM adapters.

## Build the library and HAR

Install `cargo-ohos` and point the SDK environment at the OpenHarmony native SDK.

```sh
cargo install cargo-ohos --locked
export OHOS_SDK_NATIVE="$HOME/OpenHarmony/sdk/20/native"
bash ohos-demo/tools/build-ohos.sh
```

The script builds `arm64-v8a` and `x86_64` libraries with `cargo ohos build`, stages the HAR layout under `dist/har/package`, writes `dist/mathwright-ohos.har`, and copies the HAR and `fonts/latinmodern-math.otf` into the demo.
When `ohpm` and `hvigorw` are available it also assembles the demo HAP.

## Add the HAR to an app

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

The full minimal ArkTS page, `build-profile.json5` ABI filter and PixelMap/ImageSpan examples live in the [OpenHarmony host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/).

## Load fonts from rawfile

Place math fonts under `entry/src/main/resources/rawfile/fonts`.
Read them once at startup and register them on the engine.

```ts
const context = getContext(this) as common.UIAbilityContext;
const engine = new MathwrightEngine({ cacheEntries: 256 });
const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
const id = engine.registerFont('lm-math', font);
engine.setDefaultMathFont(id);
```

## Render with PixelMap and ImageSpan

`renderRgba(tex, opts, pxPerEm)` returns straight RGBA bytes.
Create a PixelMap with `PixelMapPixelFormat.RGBA_8888` so ArkUI does not swap red and blue channels.
Create a fresh PixelMap on every rerender because ArkUI Image does not observe in-place PixelMap mutation.
Inline formulas work best inside `Text` with an `ImageSpan`.
Use `layout()` metrics in `em` multiplied by `pxPerEm` to align the formula baseline.
The demo lifts the ImageSpan by `descent` pixels with `baselineOffset` so the formula baseline meets the text baseline.

## Vector path for canvas hosts

`sceneToCommands(tex, opts, pxPerEm)` returns path data strings in device pixels with y growing down.
Pass each `d` to `Path2D` and fill or stroke with the returned colors.

## Async rendering and cancellation

`renderRgbaAsync` runs layout and rasterization on a worker thread and resolves a Promise.
Changing the font set invalidates the generation token so stale tasks reject with message `MW:6:cancelled`.

## Errors

N-API errors carry a message prefix `MW:<code>:` or `MW:<code>@<offset>:`.
The HAR entry point exports `parseMathwrightError(error)` which turns the prefix into `{ code, offset, message }`.

| Code | Meaning |
|---|---|
| 1 | invalid argument |
| 2 | parse error |
| 3 | unsupported command or environment |
| 4 | missing math glyph |
| 5 | font error |
| 6 | resource limit or cancelled |
| 7 | scene error |
| 8 | render error |
| 9 | internal error |

## Toolchain limits

The Rust `.so` is never unloaded because OHOS emulated TLS makes `dlclose` crash. `dispose()` clears caches only.
The demo excludes `armeabi-v7a` prebuilt libraries through `buildOption.nativeLib.filter.excludes`.
On x86_64 emulators that require weak intrinsics, build with `-Z build-std-features=compiler-builtins-weak-intrinsics`.
The module name `libmathwright_ohos.so` matches the N-API module name `mathwright_ohos`.
