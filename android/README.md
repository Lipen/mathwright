# Mathwright Android host

Thin Kotlin/Java host for Mathwright over the C ABI through JNI.

The host packages the C ABI library as `libmathwright_ffi.so` per Android ABI and exposes the public API from package `org.mathwright.android`.
The JNI exports live in `crates/mathwright-ffi/src/android_jni.rs` behind the `jni` feature, so `unsafe` stays inside the existing allowed crate and the C ABI symbols are unchanged.
The host contains no parser, layout engine or renderer logic.

## Supported platforms and toolchain

- Minimum Android API 24.
- Compile SDK 36 with build tools 36.0.0.
- Android NDK 27.3.13750724.
- Gradle 9.9.3 with Android Gradle Plugin 9.5.3.
- Java 17 for the Android Gradle build.
- Rust targets `aarch64-linux-android` and `x86_64-linux-android`.
- ABI first wave: `arm64-v8a` for devices and `x86_64` for the emulator.
- The AAR version is read from the workspace `Cargo.toml`, so `just bump` keeps it in sync.

## Build the AAR and run checks

Install the Rust targets once:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

Build the release AAR without Android Studio:

```sh
cd android
ANDROID_HOME=/path/to/android-sdk ./gradlew --no-daemon --console=plain \
  :mathwright:testDebugUnitTest :mathwright:assembleRelease :mathwright:verifyAar
```

The AAR is written to `android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar`.
It contains `classes.jar`, `AndroidManifest.xml`, `jni/arm64-v8a/libmathwright_ffi.so`, `jni/x86_64/libmathwright_ffi.so`, consumer ProGuard rules, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` and `META-INF/mathwright-version.properties`.
The native libraries are linked with 16 KB page alignment, and the ABI metadata is derived from `include/mathwright.h`.

The Gradle build cross-compiles `mathwright-ffi` with `--locked --release --features jni` using the NDK clang linkers and the same `Cargo.lock` as every other FFI build.
Local unit tests run on the host JVM against a host build of the same crate with the `jni` feature.

Nightly CI runs unit tests, AAR checks and the demo build.
The weekly and manual `Android emulator` workflow runs the emulator smoke on API 30 `default` x86_64 in software TCG mode because standard hosted Linux runners do not expose `/dev/kvm`.
Run the instrumented smoke tests locally on a connected device or emulator:

```sh
cd android
ANDROID_HOME=/path/to/android-sdk ./gradlew --no-daemon --console=plain \
  :mathwright:connectedDebugAndroidTest
```

## Demo module

`android-demo/` is a minimal application that consumes the release AAR as an external file dependency.
It renders one formula from an asset font and converts the result to an Android `Bitmap`.

```sh
cd android && ./gradlew assembleRelease
cd ../android-demo && ./gradlew assembleDebug connectedDebugAndroidTest
```

## Consume the AAR from Gradle

Copy `android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar` into your app module's `libs/` directory as `libs/mathwright-android.aar`.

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

Put the OpenType MATH font under `src/main/assets/fonts/` and read it with `FontLoader.readAsset`.
The `android-demo/app/build.gradle.kts` file points `sourceSets.main.assets` at the repository `fonts/` directory, so the demo APK bundles the font without copying it into the demo sources while the AAR stays font-free.

## Minimal usage

Kotlin:

```kotlin
import android.app.Activity
import android.graphics.Bitmap
import android.widget.ImageView
import org.mathwright.android.FontLoader
import org.mathwright.android.LayoutOptions
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RenderOptions

fun renderFormula(activity: Activity, imageView: ImageView) {
    val font = FontLoader.readAsset(activity.assets, "latinmodern-math.otf")
    MathwrightEngine().use { engine ->
        val fontId = engine.registerFont("latinmodern", font)
        engine.setDefaultMathFont(fontId)
        val bitmap: Bitmap = engine.renderBitmap(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            RenderOptions(32.0, 0x000000FF),
        )
        imageView.setImageBitmap(bitmap)
    }
}
```

Java:

```java
import android.graphics.Bitmap;
import org.mathwright.android.*;

byte[] font = FontLoader.readAsset(getAssets(), "latinmodern-math.otf");
try (MathwrightEngine engine = new MathwrightEngine()) {
    int fontId = engine.registerFont("latinmodern", font);
    engine.setDefaultMathFont(fontId);

    Bitmap bitmap = engine.renderBitmap(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new RenderOptions(32.0, 0x000000FF));
}
```

The public surface is `MathwrightEngine`, `MathwrightScene`, `MathwrightException`, `MathwrightLoadException`, `ErrorCode`, `EngineOptions`, `LayoutOptions`, `RequestOptions`, `InspectOptions`, `RenderOptions`, `SvgOptions`, `RgbaOptions`, `DrawOptions`, `TraceFilter`, `ColorMode`, `DrawPaint`, `DrawUnits`, `LimitsProfile`, `RgbaImage`, `MathmlResult`, `HitTestResult`, `ByteSpan`, `Capabilities`, `Limits`, `SceneMetrics`, `SceneFormat`, `FontLoader` and `BitmapHelper`.
`MathwrightEngine` and `MathwrightScene` implement `AutoCloseable` and repeated `close()` calls are safe.
A Scene keeps its native fonts independent of the engine handle, so it can render after the engine closes.
`setPreamble(String)` compiles and atomically replaces or clears the active TeX preamble, and an invalid preamble keeps the previous state.
`RequestOptions` carries a request-scoped format, display flag, preamble and limits override without mutating the engine.
`registerTextFont`, text fallback methods, `fonts()`, filtered `inspect`, `renderMathml`, `setLimitsProfile`, `limitsForProfile`, `defaultLimits` and `resetLimits` mirror the C ABI operations.
Scene `warningsJson()`, `traceJson()`, `hitTest()` and `selectionRects()` expose the editor trace contract.
Warnings are returned with results and scenes instead of engine-global state.

## Fonts, Bitmap and memory

`registerFont` accepts byte arrays, application files and `AssetManager` assets, and the engine copies the font bytes during registration.
`parse`, `validate`, `inspect` and `measure` take input first plus an `InputFormat` enum value and default to `InputFormat.TEX`.
`renderBitmap` returns an `ARGB_8888` `Bitmap` directly, while `renderRgba` and `BitmapHelper.toBitmap` expose the two-step path.
`RgbaImage` stores straight RGBA bytes with positive width and height, exact `width * height * 4` length and `rowStride`, `pixelFormat`, `colorSpace` and `premultiplied` metadata.
`BitmapHelper.toBitmap` creates an `ARGB_8888` bitmap and maps straight RGBA to Android ARGB ints with the red, green and blue channels in the expected order.
Bundled Latin Modern Math is used as a test and demo asset and is not embedded in the AAR.

## Errors, limits, capabilities and threading

Native failures become checked `MathwrightException` values with the shared numeric status, `ErrorCode`, `kind`, `diagnosticCode`, local UTF-16 `offset` and `span`, UTF-8 `byteSpan`, non-null `stage`, optional `format`, `path`, `detailsJson`, `line`, `column`, `command`, `limitName`, `limit`, `actual`, glyph fields, `context` and native message.
JNI passes structured error fields without message parsing and catches Rust panics as `ErrorCode.INTERNAL`.
Library load failures and ABI version mismatches throw `MathwrightLoadException` with the expected library name and supported ABIs.
Zero or closed handles are rejected by the JNI bridge with clear invalid argument messages, while the public wrappers reject use after close with `IllegalStateException`. `limits()`, `setLimits()` and `clearCache()` call the C ABI directly and keep all 16 `mw_limits_t` fields as literal limits, including zero. `capabilities()` returns the `capabilities/1` JSON document with host `android-jni`, outputs `svg`, `rgba`, `canvas-commands` and `mathml`, thread model, active limits, limits profiles, error and warning registries and an empty deviations list because every C ABI operation is available.
PDF and PNG output are not exposed because the C ABI does not provide those operations.
Calls on one engine handle are synchronized by the wrappers, independent engines can run in parallel and the native engine itself is `Send + Sync`.
Rendering and all host operations make no network requests and the manifest requests no permissions.

See the [Android host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/) for the full contract and limitations.
