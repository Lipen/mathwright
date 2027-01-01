---
title: "Embed Mathwright in an Android application"
description: "Use the Mathwright Android AAR with Kotlin or Java over the C ABI through JNI, Bitmap conversion and AssetManager fonts."
---

The Android host is a thin Kotlin/Java wrapper around the Mathwright C ABI.
It packages `libmathwright_ffi.so` for Android ABIs and exposes the public API from package `org.mathwright.android`.
The JNI exports live in `crates/mathwright-ffi/src/android_jni.rs` behind the `jni` feature, so the host reuses the existing allowed `unsafe` crate and keeps the C ABI symbols unchanged.
The parser, layout engine and renderer live in the Rust core behind the C ABI.
See [native hosts versus the web renderer](../../explanation/platform-adapters/) for the mobile mockups and native embedding boundary.

## Requirements and supported ABIs

- Minimum Android API 24 with compile SDK 36 and build tools 36.0.0.
- Android NDK 27.3.13750724.
- Gradle 9.9.4 and Android Gradle Plugin 9.5.3.
- Java 17 for the Gradle build, and no runtime Java dependencies beyond the Android platform.
- Rust targets `aarch64-linux-android` and `x86_64-linux-android`.
- Supported ABIs: `arm64-v8a` for devices and `x86_64` for the emulator.
- The AAR version is read from the workspace `Cargo.toml`, so `just bump` updates the Gradle artifact version automatically.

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

## Build the AAR without Android Studio

Install the Rust targets once:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

Build the release AAR, run the local unit tests and verify the archive:

```sh
cd android
./gradlew :mathwright:testDebugUnitTest :mathwright:assembleRelease :mathwright:verifyAar
```

The Gradle build compiles `mathwright-ffi` with `--locked --release --features jni` using the NDK clang linkers and the same `Cargo.lock` as every other FFI build.
The archive is written to `android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar` with both ABIs.
It contains `classes.jar`, `AndroidManifest.xml`, `jni/arm64-v8a/libmathwright_ffi.so`, `jni/x86_64/libmathwright_ffi.so`, consumer ProGuard rules, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` and `META-INF/mathwright-version.properties`.
The optional Compose AAR at `android/mathwright-compose/build/outputs/aar/mathwright-compose-<version>-release.aar` contains `classes.jar`, `AndroidManifest.xml`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` and `META-INF/mathwright-version.properties` without JNI libraries.
Release AARs are attached to GitHub Releases and can also be built locally. `tools/check_android_aar.py` verifies the archive entries, class list, ELF machine types, JNI symbols, version metadata and the absence of permission requests. `tools/check_android_surface.py` keeps `ErrorCode`, `NativeBridge` and the Rust JNI exports aligned with `include/mathwright.h`.

`demos/android/` is the reference application that consumes the release AARs as external file dependencies. It is organized into four tabs: Gallery presents static rendered specimens for judging vector glyph quality and layout, Reader demonstrates selectable `MathText` paragraphs whose header Listen button opens a collapsed bottom sheet that expands into a `TextToSpeech` player and voice settings, plus formula actions, Playground is an offline workbench with display and live inline `MathText` previews, TeX-first format-aware examples, export settings and formula actions, and About explains the demo and links to the project. See [Compose formulas inside paragraphs](../compose-formulas-in-paragraphs/) for the metric rules. Paragraph taps drive the reader only after Listen opens it.

```sh
cd android && ./gradlew :mathwright:assembleRelease :mathwright-compose:assembleRelease
cd ../demos/android && ./gradlew assembleDebug
```

## Add the AAR to an Android app

Copy the release AAR into your app module's `libs/` directory.

```sh
mkdir -p app/libs
cp android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar \
  app/libs/mathwright-android.aar
```

Add it as a file dependency and keep `minSdk` at 24 or newer.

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

The AAR carries its own manifest and JNI libraries for `arm64-v8a` and `x86_64`.
Put `latinmodern-math.otf` under `app/src/main/assets/fonts/` and read it with `FontLoader.readAsset`.
The demo app attaches the repository `fonts/` directory through `sourceSets.main.assets`, so its APK bundles the font while the AAR stays font-free.

## Use the API

### Kotlin

Kotlin is the primary Android integration path and calls the same Java API in `org.mathwright.android`.

```kotlin
import android.app.Activity
import android.graphics.Bitmap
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
        val bitmap: Bitmap = engine.renderBitmap(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            RgbaOptions(32.0, 0x000000FF),
        )
        imageView.setImageBitmap(bitmap)
    }
}
```

### Java

```java
import android.graphics.Bitmap;
import org.mathwright.android.*;

byte[] font = FontLoader.readAsset(getAssets(), "latinmodern-math.otf");
try (MathwrightEngine engine = new MathwrightEngine()) {
    int fontId = engine.registerFont("latinmodern", font);
    engine.setDefaultMathFont(fontId);

    String svg = engine.renderSvg(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new SvgOptions(32.0, 0x000000FF));
    Bitmap bitmap = engine.renderBitmap(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new RgbaOptions(32.0, 0x000000FF));
    String commands = engine.sceneToCommands("\\frac{a+b}{c}");

    String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
    String validated = engine.validate("\\frac{a+b}{c}", InputFormat.AUTO);
    String inspected = engine.inspect("\\frac{a+b}{c}", InputFormat.TEX, true);
    String measured = engine.measure("\\frac{a+b}{c}", InputFormat.TEX, true);
    String speech = engine.speech("\\frac{a+b}{c}", RequestOptions.DEFAULT);
    Capabilities capabilities = engine.capabilities();
}
```

`speech(input, options)` returns `{ text, document, warnings }` where `document` is the neutral [`speech/1`](../../reference/schemas/) plan and `text` is basic English reference speech.
It does not synthesize audio or choose a voice; the host passes the text to `TextToSpeech` or consumes `document` with its own speech engine.
`speechResult(input, options)` returns the typed `SpeechResult`, and `SpeechHelper` owns one Android `TextToSpeech` instance, queues utterances until initialization completes, lists engine voices through `availableVoices`, selects them with `setVoice`, applies `setSpeechRate` and reports callbacks on the main thread.

`MathwrightEngine` and `MathwrightScene` implement `AutoCloseable`, and repeated `close()` calls are safe.
Closed engines and scenes reject further use with `IllegalStateException`.
`setPreamble(String)` compiles and atomically replaces the engine-scoped TeX preamble, while request options carry request-scoped preambles and optional display `wrapWidth`/`wrapAlign` for layout-producing calls only. An empty string clears it and embedded NUL bytes fail with `ErrorCode.INVALID_ARGUMENT`.
A Scene holds its own native fonts, so it keeps rendering after the engine is closed. `layout` returns an owned `MathwrightScene` with `metrics`, `itemCount`, `serialize`, `warningsJson`, `renderSvg`, `renderRgba` and `toCommands`. `renderSvg`, `renderRgba`, `renderBitmap` and `sceneToCommands` are convenience methods over a TeX layout. `parse`, `validate`, `inspect` and `measure` accept `RequestOptions`, `inspect` has an `InspectOptions` overload for filtering, all default to `InputFormat.TEX`, and `InputFormat.AUTO` selects auto-detection.
`addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage text fallback and the `fonts/1` report.
The public types also include `EngineOptions`, `Limits`, `LimitsProfile`, `RequestOptions`, `InspectOptions`, `SceneMetrics`, `SceneFormat`, `MathwrightException`, `MathwrightLoadException`, `FontLoader` and `BitmapHelper`.
`FormulaSpan` draws a formula in a selectable `TextView`, with `FormulaSpan.create(...)` laying out, clamping and rendering the bitmap for a text size.
`FormulaActions` provides conversion, clipboard, PNG/SVG export, share intents and chooser helpers, while `FormulaExportOptions` configures background, resolution and margin. The AAR manifest declares the `MathwrightFileProvider` at `${applicationId}.mathwright.provider` used for image sharing.

## Compose components and formula actions

`mathwright-compose` is an optional AAR that depends on the base Android host and provides `MathBlock`, inline `MathText` and `MathEditor`.
Formulas are drawn as Compose paths from `draw-commands/1`, so they remain vector-sharp in light, dark and dynamic themes without WebView.
The base AAR still has no Compose dependency.
The expanded `demos/android/` app consumes both AARs and is organized around four roles: Gallery presents static rendered specimens, Reader demonstrates inline and display formulas with selectable `MathText` prose and a header Listen button that opens a collapsed bottom sheet expanding into TextToSpeech playback and voice settings, plus formula actions, Playground is an offline workbench that connects the editor to display and live inline previews, format-aware examples, export settings and formula actions, and About explains the demo and links to the project.
Long-pressing a Gallery specimen or tapping its Playground icon loads that formula into Playground, while Reader renders inline and display formulas with prose selection through `MathText(selectable = true)` and opens read-aloud playback from a collapsed bottom sheet with passage navigation, a slider speed dialog with quick presets, a searchable Android TextToSpeech voice picker dialog and Back handling that closes the sheet first. Long-pressing a formula opens `FormulaActionSheet`, and paragraph taps switch passages only after Listen opens the reader. Closing the sheet with Back while playback is stopped returns taps and text selection to normal.
Playground defaults to TeX, opens without focusing the editor or raising the keyboard, and replaces an untouched example with the same concept when the input format changes.
The compact Quick Formula converter is reached from `ACTION_SEND`, `ACTION_PROCESS_TEXT` and the Quick Settings tile, while Playground shares PNG, SVG, TeX, UnicodeMath and MathML directly and exposes the same actions from long-press menus.

The demo app also receives formulas from other apps through `ACTION_PROCESS_TEXT` and `ACTION_SEND`, offers a Quick Settings converter tile and shares PNG, SVG or TeX results through Android's share sheet.
Its compact format policy keeps TeX as the primary text format, leaves UnicodeMath and MathML behind progressive disclosure, keeps OMML in the host API but out of the primary mobile UI and uses PNG as the primary image share format.
External input is parsed with request-scoped `untrusted` limits and the app makes no network requests.

## Fonts and Bitmap conversion

`FontLoader.readAsset(AssetManager, String)` reads a font from application assets, `FontLoader.readFile(File)` and `FontLoader.readPath(String)` read application files, and `registerFont` also accepts byte arrays.
The engine copies font bytes during registration, so callers can release their buffers afterwards.
A missing asset or file path fails with `IOException`, while an unknown font id or malformed font table returns `ErrorCode.FONT`. A missing math glyph returns `ErrorCode.MISSING_GLYPH`.
Latin Modern Math is packaged as an asset in the instrumented tests and the demo application, not inside the AAR.

Mathwright raster output is straight RGBA in `RgbaImage`, with positive width and height and exact `width * height * 4` bytes.
`BitmapHelper.toBitmap` creates an `ARGB_8888` bitmap and maps each pixel to `(alpha << 24) | (red << 16) | (green << 8) | blue`, and `renderBitmap` calls it directly.
An instrumented test checks the red and blue channel order with constant-color pixels and with a red formula render.

## Errors, limits, capabilities and threads

Native failures become checked `MathwrightException` values with `status`, `code`, `stage`, spans, optional `format`, `path`, a details map, `line`, `column` and native message.
The numeric codes run from invalid argument 1 through frontend 11 and io 12, with no shared cancelled code.
JNI passes structured error fields without message parsing.
JNI entry points catch Rust panics and translate them to `ErrorCode.INTERNAL`, and zero or closed handles are rejected with clear invalid argument messages.
Library load failures, version mismatches and ABI mismatches throw `MathwrightLoadException` with the expected library name and supported ABIs.

```java
Limits active = engine.limits();
Limits tight = active.withMaxInputBytes(4);
engine.setLimits(tight);
engine.clearCache();
```

`engine.limits()` reads the native snapshot of all 16 `mw_limits_t` fields, `setLimits()` replaces them and clears the layout cache, and every field is literal including zero. `defaultLimits()`, `resetLimits()`, `setLimitsProfile(LimitsProfile)` and `limitsForProfile(LimitsProfile)` expose defaults and named profiles. `capabilities()` returns the [`capabilities/1`](../../reference/schemas/) JSON document with host `android-jni`, outputs, active limits, limits profiles, thread model and the determinism flag.
Every shared C ABI call available to the host is exposed on Android.
The Android host exposes SVG, RGBA, `draw-commands/1`, fonts, Scene, MathML, canonical text exports and `speech/1` output.
The wrappers synchronize calls on one engine handle, independent engines can run in parallel, and the native engine is `Send + Sync`.
The host makes no network requests and the AAR manifest requests no permissions.

## Tests and CI

Local JVM unit tests cover capabilities, fonts, layout, Scene serialization and lifecycle, parse/inspect/measure/validate, SVG, RGBA, Canvas commands, limits, cache control, invalid handles, invalid UTF-8, unsupported commands, missing glyphs, multiple engines and determinism.
The host JNI library is built with `cargo build --locked -p mathwright-ffi --features jni` for these tests.
Instrumented tests run on an Android emulator and cover AAR and native library loading, fonts from bytes, `AssetManager` and files, Bitmap channel order, absence of network permission, lifecycle, errors and deterministic results.
Nightly CI runs the unit tests, release AAR build, AAR and surface checkers and the demo build.
The weekly and manual Android emulator workflow runs instrumented smoke tests on `x86_64` using API 30 `default` in software TCG mode because standard hosted Linux runners do not expose `/dev/kvm`.
Both `arm64-v8a` and `x86_64` libraries are cross-built, linked with 16 KB page alignment and verified inside the AAR, and the emulator smoke validates the Java API, JNI loading and Bitmap channels end to end.

See the [C API reference](../../reference/c-api/) and [platform adapters](../../explanation/platform-adapters/) for the shared contract.
