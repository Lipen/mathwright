# Mathwright OpenHarmony demo and integration guide

Mathwright ships the N-API module `libmathwright_ohos.so` inside an OpenHarmony HAR package.
The module wraps the same Rust engine as the C ABI and WASM adapters.

[OpenHarmony host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/)

## Build the library and HAR

Install `cargo-ohos` and the OpenHarmony SDK for API 20, then run the helper script from the repository root:

```sh
cargo install cargo-ohos --locked
cargo ohos init sdk --api 20
bash demos/ohos/tools/build-ohos.sh
```

`cargo ohos init sdk` caches the SDK in `~/.cache/cargo-ohos/ohos-sdk`.
Keep the default `--components all` when you also assemble the demo HAP.
`--components native` is enough for the HAR.
If the SDK is already installed elsewhere, set `OHOS_SDK_HOME` to its root directory.

The script builds `arm64-v8a` and `x86_64` libraries with `cargo ohos build`, stages the HAR layout under `dist/har/package`, writes `dist/mathwright-ohos.har`, and copies the HAR and `fonts/latinmodern-math.otf` into the demo.
When `ohpm` and `hvigorw` are available it also assembles the demo HAP.

## Add the HAR to an app

Add the HAR to `oh-package.json5` dependencies and run `ohpm install`.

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

## Load the font and render

Place the OpenType MATH font under `entry/src/main/resources/rawfile/fonts` and register it once at startup.

```ts
const context = getContext(this) as common.UIAbilityContext;
const engine = new MathwrightEngine({ cacheEntries: 256 });
const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
const id = engine.registerFont('lm-math', font);
engine.setDefaultMathFont(id);
```

- `renderRgba(tex, opts, pxPerEm)` returns straight RGBA bytes.
- Create a PixelMap with `PixelMapPixelFormat.RGBA_8888` so ArkUI does not swap the red and blue channels.
- Create a fresh PixelMap on every rerender because ArkUI Image does not observe in-place mutation.
- Inline formulas work inside `Text` with an `ImageSpan`: scale `layout()` metrics in `em` by `pxPerEm` and lift the ImageSpan by `descent` pixels.
- `engine.speech(tex, opts).text` builds an accessibility label for `Image.accessibilityText`; for inline formulas set it on the outer `Text`, because `ImageSpan` does not expose accessibility attributes in ArkUI.
- `sceneToCommands(tex, opts, pxPerEm)` returns device-pixel path data with y growing down for `Path2D` fill and stroke.

## Async rendering and errors

`renderRgbaAsync` runs layout and rasterization on a worker thread and resolves a Promise.
Changing the font set invalidates the generation token, and cancelled tasks reject with a host-local error carrying `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"` and `stage = "host"`.

N-API failures throw structured JS `Error` instances named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, UTF-16 `span`, `byte_span`, `format`, `path` and `details`.
`parseMathwrightError(error)` reads those fields and keeps a legacy `MW:` fallback for older messages.
Status `12` is `io`.

## Toolchain notes

The Rust `.so` stays loaded for the whole process because OpenHarmony emulated TLS crashes on `dlclose`; `dispose()` clears caches only.
The module name `libmathwright_ohos.so` matches N-API name `mathwright_ohos`.
The demo excludes `armeabi-v7a` prebuilt libraries through `buildOption.nativeLib.filter.excludes`.
On x86_64 emulators that require weak intrinsics, build with `-Z build-std-features=compiler-builtins-weak-intrinsics`.
