---
title: "Embed Mathwright in a JVM application"
description: "Use the Java 22+ Mathwright host from Java or Kotlin over the C ABI through the Foreign Function and Memory API."
---

The JVM host is a thin Java 22+ wrapper around the Mathwright C ABI.
It uses the Java Foreign Function and Memory API (`java.lang.foreign`) directly and adds no JNI glue, no JNA dependency and no Java-side parser or layout engine.
The public surface is plain Java classes, so Kotlin/JVM applications use the same jar and API directly without another wrapper.

## Requirements and supported platforms

- JDK 22 or newer, because the FFM API is final starting with JDK 22.
- A 64-bit platform with a native `mathwright-ffi` shared library.
- CI builds and runs the smoke suite on Linux x64, macOS arm64 and Windows x64.

The Java package is `org.mathwright` and the Gradle project lives in `java/`.
The artifact version is read from the workspace `Cargo.toml`.

## Build the native library and JAR

Build the C ABI library from the repository root, then run the JVM checks:

```sh
cargo build --locked -p mathwright-ffi
cd java
./gradlew check
./gradlew jar
```

`./gradlew check` runs the dependency-free smoke suite against the real native library. `./gradlew jar` writes `java/build/libs/mathwright-jvm-<version>.jar` with the Java classes, the platform native library, licenses and `java/README.md`.
The first slice is distributed as a local or CI artifact and is not published to Maven Central.

If the native library is built outside `target/debug`, pass its directory explicitly:

```sh
cd java
./gradlew check -Pmathwright.native.dir=/path/to/native/library/dir
```

## Use from Gradle

Build the JAR for the target OS and architecture first.
Copy `java/build/libs/mathwright-jvm-<version>.jar` into your application's `libs/` directory as `libs/mathwright-jvm.jar`.
The jar contains the Java API and the native library for the platform that built it.

For a Java application use this `build.gradle.kts` setup.

```kotlin
import org.gradle.api.tasks.JavaExec
import org.gradle.api.tasks.compile.JavaCompile

plugins {
    application
}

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

tasks.withType<JavaCompile>().configureEach {
    options.release.set(22)
}

application {
    mainClass.set("org.example.Main")
}

tasks.named<JavaExec>("run") {
    jvmArgs("--enable-native-access=ALL-UNNAMED")
}
```

For a Kotlin/JVM application use the Kotlin plugin and target JVM 22.

```kotlin
import org.gradle.api.tasks.JavaExec
import org.gradle.api.tasks.compile.JavaCompile
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm") version "2.2.10"
    application
}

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

tasks.withType<JavaCompile>().configureEach {
    options.release.set(22)
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_22)
    }
}

application {
    mainClass.set("MainKt")
}

tasks.named<JavaExec>("run") {
    jvmArgs("--enable-native-access=ALL-UNNAMED")
}
```

`--enable-native-access=ALL-UNNAMED` keeps FFM calls quiet on JDK 24 and newer and is harmless on JDK 22.
To load a native library from another directory, add `-Dmathwright.native.library=/path/to/libmathwright_ffi.so` to the same `jvmArgs` call or set `MATHWRIGHT_NATIVE_LIBRARY`.
Build the jar on each target OS and architecture when you want the classpath resource to be available.

## Native library loading

The loader resolves the native library in this order:

1. the `mathwright.native.library` system property;
2. the `MATHWRIGHT_NATIVE_LIBRARY` environment variable;
3. the classpath resource `org/mathwright/native/<platform>/<library>` packaged by Gradle.

The platform id uses normalized OS and architecture names such as `linux-x86_64`, `macos-aarch64` and `windows-x86_64`.
The library filename is `libmathwright_ffi.so`, `libmathwright_ffi.dylib` or `mathwright_ffi.dll`.
If loading fails, `MathwrightLoadException` reports the platform, every searched path and the underlying cause.
An unsupported OS or architecture, a missing explicit path or a missing classpath resource is never hidden as a parse error.

Java 24 and newer may require the JVM flag `--enable-native-access=ALL-UNNAMED` to suppress restricted native-access warnings.
The Gradle smoke task already passes this flag.

## Use the API

### Java

```java
import java.nio.file.Files;
import java.nio.file.Path;
import org.mathwright.*;

try (MathwrightEngine engine = new MathwrightEngine()) {
    byte[] font = Files.readAllBytes(Path.of("fonts/latinmodern-math.otf"));
    int fontId = engine.registerFont("latinmodern", font);
    engine.setDefaultMathFont(fontId);

    String svg = engine.renderSvg(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new SvgOptions(32.0, 0x000000FF));
    RgbaImage image = engine.renderRgba(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            RgbaOptions.DEFAULT);
    String commands = engine.sceneToCommands("\\frac{a+b}{c}");

    String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
    String validated = engine.validate("\\frac{a+b}{c}", InputFormat.AUTO);
    String inspected = engine.inspect("\\frac{a+b}{c}", InputFormat.TEX, true);
    String measured = engine.measure("\\frac{a+b}{c}", InputFormat.TEX, true);
    String capabilities = engine.capabilities();
}
```

### Kotlin

Kotlin/JVM calls the same classes without a separate wrapper.
`AutoCloseable.use` closes the native engine after the block.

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

Kotlin does not require checked exception declarations for `MathwrightException`.
Catch it explicitly when you need to inspect `code()`, `kind()`, `diagnosticCode()`, `offset()`, `stage()`, `format()`, `path()` or `detailsJson()`.

`MathwrightEngine` and `MathwrightScene` implement `AutoCloseable`. `registerFont` copies the font bytes into the native engine, and `setDefaultMathFont` selects the default math font. `registerFont(name, Path)` reads font files directly. `renderSvg`, `renderRgba` and `sceneToCommands` lay out TeX through `mw_engine_layout_input`; the format-neutral `parse`, `validate`, `inspect` and `measure` methods take input first plus an `InputFormat` enum value and default to `InputFormat.TEX`, while `InputFormat.AUTO` selects auto-detection. `layout` returns an owned `MathwrightScene` with `metrics`, `itemCount`, `serialize`, `renderSvg`, `renderRgba` and `toCommands`. `setPreamble(String)` compiles and atomically replaces the active TeX preamble on one engine, while an empty string clears it and an invalid preamble keeps the previous state and throws `MathwrightException` with `ErrorCode.FRONTEND`.
A Scene keeps the native library loaded until the Scene is closed, even if the engine was closed first.

## Errors, limits and capabilities

Native failures become checked `MathwrightException` instances read from the structured native error snapshot: numeric C ABI status, `ErrorCode`, `kind`, `diagnosticCode`, nullable `offset`, non-null `stage`, optional `format`, `path`, `detailsJson` and the native message.
The numeric codes match the C ABI: invalid argument 1, parse 2, unsupported 3, missing glyph 4, font 5, resource limit 6, Scene 7, render 8, internal 9, IR 10, frontend 11, cancelled 12 and io 13. `null` Java arguments are rejected before the native call, while malformed input formats, invalid layout options and rendering options are validated by the native layer and reported with the shared codes.
Offsets and stages come from the native snapshot, not from parsing the message text.

```java
Limits active = engine.limits(); // native-backed snapshot of all 16 fields
Limits tight = active.withMaxInputBytes(4);
engine.setLimits(tight);
engine.clearCache();
```

`engine.limits()` reads the active limits from the C ABI, and `engine.setLimits()` replaces them and clears the layout cache.
Every field in `mw_limits_t` is literal, including zero, so a zero field rejects matching work instead of selecting a default.
This differs from `mw_engine_options_t.max_cache_entries`, where zero keeps the default cache size. `new MathwrightEngine(new EngineOptions(17))` is the creation-time way to set the cache size.

`capabilities()` returns the raw [`capabilities/1`](../../reference/schemas/) JSON document from the `c-abi` host, including input formats, outputs, active limits, thread model and explicit deviations.
The C ABI currently exposes layout for TeX and format-neutral JSON operations; PDF and PNG rendering are not part of this JVM host slice.
No JNI or JNA transport is included; a future transport can keep the same public Java API.

## Tests and C ABI alignment

The smoke suite covers loader resolution and failure reporting, version and capabilities, font registration and layout, Scene metrics and serialization, parse/inspect/measure/validate, SVG, RGBA and Canvas commands, limits, clear cache, invalid UTF-8, unsupported commands, parse errors, missing glyphs, repeated close, multiple engines, determinism and RGBA channel order.
CI also runs `tools/check_jvm_surface.py`, which compares `ErrorCode.java` with `include/mathwright.h` statuses and checks that every generated C function is bound by `NativeBinding.java`.

See [C API reference](../../reference/c-api/) and [platform adapters](../../explanation/platform-adapters/) for the shared contract.
