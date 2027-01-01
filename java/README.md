# Mathwright JVM host

Thin Java 22+ host for Mathwright over the C ABI.

The adapter uses the Java Foreign Function and Memory API directly, so the library has no JNI glue and no runtime dependencies.
It loads `mathwright-ffi` from `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY`, or the classpath resource packaged by Gradle.
The artifact version is read from the workspace `Cargo.toml`.

[JVM host guide](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/)

## Build and test

```sh
cargo build --locked -p mathwright-ffi
cd java
./gradlew check
```

Pass `-Pmathwright.native.dir=/path/to/dir` when the native library is built outside `target/debug`.
The JAR manifest includes the workspace version and `Mathwright-ABI-Version` derived from `include/mathwright.h`.
The test suite covers version and capabilities, fonts, layout, parse/inspect/measure/validate, SVG, RGBA, Canvas commands, limits, errors, determinism and engine lifecycle.

## Use from Gradle

Build the JAR for the target OS and architecture, then copy `java/build/libs/mathwright-jvm-<version>.jar` into your application's `libs/` directory as `libs/mathwright-jvm.jar`.
The JAR contains the Java API and the native library for the platform that built it.
Kotlin/JVM applications use the same classes directly.

```kotlin
repositories {
    mavenCentral()
}

dependencies {
    implementation(files("libs/mathwright-jvm.jar"))
}

java {
    sourceCompatibility = JavaVersion.VERSION_22
    targetCompatibility = JavaVersion.VERSION_22
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_22)
    }
}
```

Add `--enable-native-access=ALL-UNNAMED` to `jvmArgs` on JDK 24 and newer.
To load a native library outside the JAR, pass `-Dmathwright.native.library=/path/to/libmathwright_ffi.so` or set `MATHWRIGHT_NATIVE_LIBRARY`.

## Minimal usage

Java:

```java
import java.nio.file.Path;
import org.mathwright.*;

try (MathwrightEngine engine = new MathwrightEngine()) {
    int fontId = engine.registerFont("latinmodern", Path.of("fonts/latinmodern-math.otf"));
    engine.setDefaultMathFont(fontId);
    String svg = engine.renderSvg(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new SvgOptions(32.0, 0x000000FF));
    String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
    System.out.println(svg + parsed);
}
```

Kotlin:

```kotlin
import java.nio.file.Files
import java.nio.file.Path
import org.mathwright.LayoutOptions
import org.mathwright.MathwrightEngine
import org.mathwright.SvgOptions

fun main() {
    MathwrightEngine().use { engine ->
        val font = Files.readAllBytes(Path.of("fonts/latinmodern-math.otf"))
        val fontId = engine.registerFont("latinmodern", font)
        engine.setDefaultMathFont(fontId)
        val svg = engine.renderSvg(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            SvgOptions(32.0, 0x000000FF),
        )
        println(svg)
    }
}
```

## API overview

| Area | Surface |
|---|---|
| Engine | `MathwrightEngine`, `EngineOptions`, font registration, text fallback chains, `fonts()`, `setPreamble`, `limits`, `setLimits`, `limitsProfile`, `capabilities` |
| Inputs | `parse`, `validate`, `inspect`, `measure`, `sourceRegions` with `InputFormat` defaulting to `InputFormat.TEX`, `InputFormat.AUTO` opt-in |
| Rendering | `renderSvg`, `renderBitmap`, `renderRgba`, `renderMathml`, `sceneToCommands` and `MathwrightScene` |
| Requests | `RequestOptions`, `LayoutOptions`, `InspectOptions`, `RenderOptions`, `SvgOptions`, `RgbaOptions`, `DrawOptions` |
| Outputs | SVG, RGBA/ARGB bitmap pixels, `draw-commands/1` and MathML Core |

- `RequestOptions` carries request-scoped format, display, wrapWidth, wrapAlign, preamble and limits overrides without mutating the engine. Wrap fields apply only to layout-producing operations.
- `sourceRegions(input, options)` returns absolute source regions JSON with UTF-8 byte spans and `em` bounds.
- For host-controlled placeholders, compose `measure` or `MathwrightScene.metrics()` with `sceneToCommands` using `DrawUnits.EM` and `DrawPaint.THEME`. See [compose formulas in paragraphs](https://lipen.github.io/mathwright/docs/how-to/compose-formulas-in-paragraphs/).
- `registerTextFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage the ordered text fallback chain and `fonts/1` report.
- `MathwrightScene` exposes `warningsJson()` and keeps its native fonts independent of the engine lifecycle.
- `DrawOptions` supports `px` and `em` units with `resolved` and `theme` paint modes, and `SvgOptions` defaults to `currentColor`.
- `limits()`, `setLimits()`, `defaultLimits()`, `resetLimits()`, `setLimitsProfile()` and `limitsForProfile()` expose limits and the `default` and `untrusted` profiles.
- Native failures throw `MathwrightException` with `status()`, `code()`, `kind()`, local UTF-16 `offset()` and `span()`, `byteSpan()`, `stage()`, `format()`, `path()`, `detailsJson()`, decoded `details()`, `line()` and `column()`.
- The public API follows the same C ABI error codes, limits, capabilities and `fonts/1` report as every Mathwright host.

See the [JVM host guide](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) for API details, limits and loading rules.
