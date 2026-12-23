# Mathwright JVM host

Thin Java 22+ host for Mathwright over the C ABI.

The adapter uses the Java Foreign Function and Memory API directly, so the library has no JNI glue and no runtime dependencies.
It loads the native `mathwright-ffi` shared library from `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` or the classpath resource packaged by Gradle.
The artifact version is read from the workspace `Cargo.toml`.

## Build and test

Build the C ABI library from the repository root:

```sh
cargo build --locked -p mathwright-ffi
```

Then run the JVM smoke suite:

```sh
cd java
./gradlew check
```

Pass `-Pmathwright.native.dir=/path/to/dir` when the native library is built outside `target/debug`.
The tests cover version and capabilities, font registration, layout, parse/inspect/measure/validate, SVG, RGBA, Canvas commands, limits, errors, determinism and engine lifecycle.
The JAR manifest includes the workspace version and the `Mathwright-ABI-Version` derived from `include/mathwright.h`.
The supported CI matrix is Linux x64, macOS arm64 and Windows x64.

## Use from Gradle

Build the JAR for the target OS and architecture, then copy `java/build/libs/mathwright-jvm-<version>.jar` into your application's `libs/` directory as `libs/mathwright-jvm.jar`.
The jar contains the Java API and the native library for the platform that built it.
Kotlin/JVM applications use the same jar and Java classes directly.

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

Add `--enable-native-access=ALL-UNNAMED` to the application `jvmArgs` on JDK 24 and newer.
To load a native library outside the jar, pass `-Dmathwright.native.library=/path/to/libmathwright_ffi.so` or set `MATHWRIGHT_NATIVE_LIBRARY`.

## Minimal usage

Java usage:

```java
import java.nio.file.Files;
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

Kotlin usage:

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

Java 24 and newer may require `--enable-native-access=ALL-UNNAMED` to suppress restricted native-access warnings.
`parse`, `validate`, `inspect` and `measure` take input first plus an `InputFormat` enum value and default to `InputFormat.TEX`.
`setPreamble(String)` compiles and atomically replaces or clears the active TeX preamble, and an invalid preamble keeps the previous state.
`registerTextFont(name, bytes|Path)` registers a text font, `layoutInput(InputFormat, input, options)` lays out any input format, `renderMathml` returns MathML Core, and `takeWarningsJson` returns warnings from the last layout call.
`defaultLimits()` and `resetLimits()` expose compiled defaults and reset an engine without recreating it.
`registerFont(name, Path)` reads font files directly, while `registerFont(name, byte[])` keeps the in-memory path.
Native failures throw `MathwrightException` with `code()`, `status()`, `kind()`, `diagnosticCode()`, `offset()`, `stage()`, `format()`, `path()`, `detailsJson()` and the native message read from the structured C ABI snapshot.
The public API follows the C ABI error codes, limits and capabilities and does not claim PDF or PNG output in this first slice.

See the [JVM host guide](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) for API details, limits and loading rules.
