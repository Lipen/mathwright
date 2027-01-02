# Mathwright Android host

Thin Kotlin and Java host for Mathwright over the C ABI through JNI.

The AAR packages `libmathwright_ffi.so` per Android ABI and exposes package `org.mathwright.android`.
The JNI exports live in `crates/mathwright-ffi/src/android_jni.rs`, so `unsafe` stays in the existing FFI crate and the C ABI stays unchanged.
The Android host contains no parser, layout engine or renderer logic.

[Android host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/)

## Requirements

- Minimum Android API 24.
- Compile SDK 36, build tools 36.0.0 and NDK 27.3.13750724.
- Gradle 9.9.4 with Android Gradle Plugin 9.5.3.
- Java 17 for the Android Gradle build.
- Rust targets `aarch64-linux-android` and `x86_64-linux-android`.
- AAR ABIs: `arm64-v8a` for devices and `x86_64` for the emulator.

## Install the Android toolchain

Install the Android command-line tools under `$ANDROID_HOME/cmdline-tools/latest`.
Add the SDK location and tool directories to your shell profile so `android`, `adb` and Gradle find them in new terminals:

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
```

Update the command-line tools to the latest version and install the required SDK packages with the Android CLI:

```sh
android sdk update cmdline-tools/latest
android sdk install platforms/android-36
android sdk install build-tools/36.0.0
android sdk install platform-tools
android sdk install ndk/27.3.13750724
```

Run `android sdk list` to verify the installed packages.

## Build and test

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cd android
./gradlew :mathwright:testDebugUnitTest :mathwright:assembleRelease :mathwright:verifyAar
./gradlew :mathwright-compose:assembleRelease :mathwright-compose:verifyAar
```

The AAR is written to `android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar`.
It contains `classes.jar`, `AndroidManifest.xml`, both JNI libraries, consumer ProGuard rules, `README.md`, licenses and `META-INF/mathwright-version.properties`.
The optional Compose AAR is written to `android/mathwright-compose/build/outputs/aar/mathwright-compose-<version>-release.aar` and carries the same README, licenses and version metadata without JNI libraries.
The native libraries use 16 KB page alignment, the Gradle build cross-compiles `mathwright-ffi` with `--locked --release --features jni`, and host JVM tests use the same crate.

## Add to an app

Copy the release AAR into your module's `libs/` directory as `libs/mathwright-android.aar`.

```kotlin
android {
    compileSdk = 36
    defaultConfig {
        minSdk = 24
    }
}

dependencies {
    implementation(files("libs/mathwright-android.aar"))
}
```

Put an OpenType MATH font under `src/main/assets/fonts/` and read it with `FontLoader.readAsset`.
The demo app in `demos/android/` consumes the external AAR and is organized around four tabs: Gallery, Reader, Playground and About.
Gallery presents static rendered specimens for judging vector glyph quality and layout, Reader demonstrates selectable inline and display formulas with a Listen button that opens a TextToSpeech player sheet and formula actions, Playground is an offline workbench whose display and live inline previews follow the current source and format, and About explains the demo and links to the project.
Its Gradle file points assets at the repository `fonts/` directory, while the AAR itself stays font-free.

## Minimal usage

Kotlin:

```kotlin
import android.app.Activity
import android.widget.ImageView
import org.mathwright.android.FontLoader
import org.mathwright.android.LayoutOptions
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RgbaOptions

fun renderFormula(activity: Activity, imageView: ImageView) {
    val font = FontLoader.readAsset(activity.assets, "latinmodern-math.otf")
    MathwrightEngine().use { engine ->
        val fontId = engine.registerFont("latinmodern", font)
        engine.setDefaultMathFont(fontId)
        val bitmap = engine.renderBitmap(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            RgbaOptions(32.0, 0x000000FF),
        )
        imageView.setImageBitmap(bitmap)
    }
}
```

Java:

```java
byte[] font = FontLoader.readAsset(getAssets(), "latinmodern-math.otf");
try (MathwrightEngine engine = new MathwrightEngine()) {
    int fontId = engine.registerFont("latinmodern", font);
    engine.setDefaultMathFont(fontId);
    Bitmap bitmap = engine.renderBitmap(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new RgbaOptions(32.0, 0x000000FF));
}
```

## API overview

| Area | Surface |
|---|---|
| Engine | `MathwrightEngine`, `EngineOptions`, `registerFont`, `registerTextFont`, default and fallback font methods, `setPreamble`, `limits`, `setLimits`, `limitsProfile`, `capabilities` |
| Parsing | `parse`, `validate`, `inspect`, `measure`, `inlineFragments`, `inlineFragmentsResult` and `sourceRegions` with `InputFormat` defaulting to `InputFormat.TEX` |
| Rendering | `renderBitmap`, `renderRgba`, `renderSvg`, `renderMathml`, `sceneToCommands` and `MathwrightScene` |
| Speech | `speech(input, options)` and `speechResult(...)` return the neutral `speech/1` plan with basic English text; `SpeechHelper` wraps Android `TextToSpeech` and speaks asynchronously without synthesizing its own audio |
| Formula integration | `FormulaSpan` renders a formula into selectable `TextView` paragraphs, `FormulaActions` handles clipboard, PNG/SVG export, share intents and format conversion, and `FormulaExportOptions` configures backgrounds, scale and margins |
| Output helpers | `BitmapHelper`, `RgbaImage`, `FontLoader`, `SceneFormat`, `SceneMetrics`, `FormulaConversion`, `FormulaTextFormat` |
| Lifecycle | `AutoCloseable` engines and scenes, repeated `close()` calls are safe, and a Scene keeps its fonts after the engine closes |

`RequestOptions` carries format, display, wrapWidth, wrapAlign, a request-scoped preamble and limits override without mutating the engine; wrap fields apply only to layout-producing operations.
`sourceRegions(input, options)` returns absolute source regions JSON with UTF-8 byte spans and `em` bounds.
`inlineFragments(input, options)` returns `inline-fragments/1` JSON, and `inlineFragmentsResult` parses it into typed fragments, paths, gaps and break priorities for host paragraph engines.
For host-controlled placeholders, compose `measure` or `Scene.metrics()` with `sceneToCommands` using `DrawUnits.EM` and `DrawPaint.THEME`. See [compose formulas in paragraphs](https://lipen.github.io/mathwright/docs/how-to/compose-formulas-in-paragraphs/).
`mathwright-compose` is an optional Android AAR built on top of the base host.
It provides `MathBlock`, inline `MathText` with shared-baseline vector formulas, `MathEditor` with debounced validation, and shared formula action models without WebView.
The base AAR stays free of Compose dependencies, and the expanded `demos/android` app exercises the Gallery, Reader and Playground tabs, formula actions, `ACTION_PROCESS_TEXT`, `ACTION_SEND` and the Quick Settings tile.
`FormulaSpan.create(engine, source, options, pxPerEm, colorRgba, maxWidthPx, maxHeightPx)` renders a formula and clamps it proportionally to the optional box, while `FormulaActions` bundles conversion, clipboard, PNG/SVG export with `FormulaExportOptions`, share intents and the bundled `MathwrightFileProvider` at `${applicationId}.mathwright.provider`.
`SpeechHelper` owns one `TextToSpeech` instance, parses `speech/1` through `SpeechResult`, queues an utterance until initialization completes, applies `setSpeechRate` and reports start, done and error callbacks on the main thread.
The Reader tab starts without the sheet, and its header Listen button opens the collapsed bottom bar with Play or Pause, the current passage and Settings.
Swipe the bar up or tap Settings to expand the Reader sheet with Previous, Play or Pause, Next, Stop, a speed button that opens a slider dialog with `0.5x`, `1x`, `1.5x` and `2x` presets, spoken-text disclosure and a compact voice row that opens a searchable picker dialog for filtered Android TextToSpeech voices.
Swipe down or tap Collapse to return to the collapsed bar.
After Listen opens the reader, tapping a passage selects it or switches playback there whether the sheet is open or collapsed.
Closing the sheet with Back while playback is stopped returns paragraph interactions to the normal Reader behavior.
Before that, taps do nothing and long-press text selection works as usual.
System Back closes the sheet before leaving the Reader screen, and the active passage is highlighted and scrolled into view while the sheet is open or playback is active.
`SpeechHelper.availableVoices`, `selectedVoice` and `setVoice` expose and apply those engine voices.
`MathText(selectable = true)` wraps prose in `SelectionContainer`.
Compose 1.11 exposes no public selection-copy hook for inline content, so formula placeholders remain actionable through `onFormulaLongClick` while formula actions provide TeX copying.
Long-pressing a Gallery specimen or tapping its Playground icon loads that formula into Playground.
Reader renders inline and display formulas with `MathText` and `MathBlock`, prose selection runs through `SelectionContainer`, and long-press opens `FormulaActionSheet` for formula actions including TeX copy.
Playground defaults to TeX and supports `AUTO`, TeX, UnicodeMath, Typst math and AsciiMath with format-aware examples, a selectable live inline preview tied to the current source, share and export settings, formula actions and a Speak action backed by `SpeechHelper`.
In the demo UI, `AUTO` first uses strict core detection. Plain ambiguous input such as `a + b` or `x^2` stays TeX when TeX, Typst math and UnicodeMath produce the same canonical structure, while linear fractions such as `(a+b)/c` and forms such as `sin(x)` prefer the Typst math interpretation and show `Auto → Typst` next to the selector. The core `auto` contract stays strict.
Playground opens without focusing the editor or raising the keyboard, and switching format replaces an untouched example with the same concept in the new language.
Quick Formula sheet organizes preview, input and selectable parsed output into separate sections, adds a compact Examples button with a rendered formula catalog, moves copy and share actions into the Share menu and keeps only a contextual `Replace with ...` action for `ACTION_PROCESS_TEXT`.
The export settings sheet controls white, paper or transparent background, resolution and margin for PNG and SVG exports, with white as the default background.
The Android demo keeps OMML in the API while hiding it from the primary mobile UI and exposes TeX, UnicodeMath and MathML through progressive disclosure.

`RgbaImage` stores straight RGBA bytes with positive width and height, exact `width * height * 4` length and row-major metadata.
`BitmapHelper.toBitmap` creates an `ARGB_8888` bitmap with the red, green and blue channels in the expected order.

## Errors, limits and threading

- Native failures become checked `MathwrightException` values with the shared `ErrorCode`, specific `code`, `kind`, local UTF-16 `offset` and `span`, UTF-8 `byteSpan`, `stage`, `format`, `path`, `detailsJson`, decoded `details`, `line` and `column`.
- JNI passes structured error fields directly and catches Rust panics as `ErrorCode.INTERNAL`.
- Library load failures and ABI mismatches throw `MathwrightLoadException`.
- Closed or zero handles are rejected, and wrappers reject use after close with `IllegalStateException`.
- Limits keep all 16 fields literal, including zero, and expose `default` and `untrusted` profiles.
- Capabilities return `capabilities/1` with host `android-jni`, outputs `svg`, `rgba`, `canvas-commands`, `mathml`, `tex`, `unicodemath`, `omml`, `speech` and `inline-fragments`, active limits and the shared schemas.
- One engine handle serializes calls, independent engines run in parallel, and rendering makes no network requests or manifest permission requests.

See the [Android host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/) for the full contract and demo setup.
