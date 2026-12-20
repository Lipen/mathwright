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

## Minimal usage

```java
import java.nio.file.Files;
import java.nio.file.Path;
import org.mathwright.*;

try (MathwrightEngine engine = new MathwrightEngine()) {
    byte[] font = Files.readAllBytes(Path.of("fonts/latinmodern-math.otf"));
    int fontId = engine.registerFont("latinmodern", font);
    engine.setDefaultMathFont(fontId);
    String svg = engine.renderSvg("\\frac{a+b}{c}");
    System.out.println(svg);
}
```

Java 24 and newer may require `--enable-native-access=ALL-UNNAMED` to suppress restricted native-access warnings.
The public API follows the C ABI error codes, limits and capabilities and does not claim PDF or PNG output in this first slice.

See the [JVM host guide](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) for API details, limits and loading rules.
