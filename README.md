# Mathwright

**English** | [Русский](README.ru.md)

[![CI](https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Lipen/mathwright/actions/workflows/ci.yml) [![site](https://img.shields.io/badge/site-GitHub%20Pages-2f81f7)](https://lipen.github.io/mathwright/) [![docs.rs](https://img.shields.io/docsrs/mathwright)](https://docs.rs/mathwright) [![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1)](LICENSE-MIT) [![crates.io](https://img.shields.io/crates/v/mathwright.svg)](https://crates.io/crates/mathwright) [![npm](https://img.shields.io/npm/v/%40mathwright%2Fcore.svg)](https://www.npmjs.com/package/@mathwright/core) [![MSRV](https://img.shields.io/badge/MSRV-1.88-orange)](Cargo.toml)

**Rust engine for deterministic math typesetting.**

Mathwright takes TeX, Typst math, MathML Core, UnicodeMath, OMML or AST JSON, builds canonical Math IR, lays out formulas with OpenType MATH into deterministic Scenes for SVG, PDF, PNG and Canvas, and serializes accessible MathML Core from the same Math IR.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/formula-light.svg" alt="Rendered formula: sum of i squared from i equals 1 to n equals n times n plus 1 times 2n plus 1 over 6" width="420">
</picture>

## What you get

| Area | Details |
|---|---|
| Inputs | TeX subset, Typst math, MathML Core, UnicodeMath, OMML and AST JSON lower into one canonical Math IR. |
| Layout | OpenType `MATH` constants, glyph variants and assemblies drive the virtual model, metrics and Scene in `em`. |
| Output | SVG, vector PDF, PNG/RGBA and Canvas commands render one deterministic Scene, while accessible MathML Core is serialized from canonical Math IR. |
| Hosts | Rust, C ABI, Swift/Apple, JVM, Android, CLI/WASI, browser WASM, Node.js, OpenHarmony and MCP expose the same engine and error codes. |
| Determinism | Equal input, options, font bytes and layout version produce byte-identical Scene and PDF output. |
| Strictness | Unsupported syntax returns a structured error with code and byte offset instead of a silently broken formula. |

## Quick start

Build the CLI and render the first formula.
The CLI bundles Latin Modern Math, so no external font is required.
Install the binary with `cargo install mathwright-cli --locked` to use `mathwright` outside the repository.

```sh
cargo build
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg out.svg
cargo run -p mathwright-cli -- render '\sum_{i=1}^{n} i^2' --display --pdf out.pdf
cargo run -p mathwright-cli -- render 'root(3, x)' --format typst-math --display --svg root.svg
cargo run -p mathwright-cli -- parse '\frac{a+b}{c}' --json
```

Pass `--format mathml`, `--format unicodemath`, `--format omml` or `--format ast-json` for the other inputs.
Use `--font fonts/STIXTwoMath-Regular.otf` to switch fonts.
JSON commands use the `agent-response/1` envelope with artifacts, hashes and structured diagnostics.
The thin stdio host `mathwright-mcp` exposes the same operations to MCP clients.
See [Use the CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) and [Use from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) for the full surface.

## Pipeline

```mermaid
flowchart LR
    Inputs["TeX / Typst math / MathML / UnicodeMath / OMML / AST JSON"] --> Frontends["Frontends"]
    Frontends --> IR["Math IR"]
    IR --> Layout["OpenType MATH layout"]
    Layout --> Scene["Scene in em"]
    Layout --> Model["Virtual model and metrics"]
    Scene --> Outputs["SVG / PDF / PNG / Canvas"]
    IR --> MathML["MathML Core"]
```

## How it compares

| Project | Main role | Strengths | Tradeoffs |
|---|---|---|---|
| MathJax | Browser and Node.js DOM-oriented math typesetting | Broad TeX/MathML/AsciiMath support, CHTML/SVG output, speech and Explorer ecosystem | Browser and DOM-adapter based rendering and metrics, much larger JS runtime, deterministic device-independent geometry is not an engine contract |
| KaTeX | Synchronous JavaScript TeX renderer | Very fast web rendering, small API, HTML/CSS and MathML output | Browser CSS and font driven layout, TeX subset, no native hosts or Scene/PDF/PNG pipeline |
| Typst | Rust document compiler with math mode | Modern syntax, integrated document PDF/SVG output | Document compiler rather than a multi-input formula IR and Scene library |
| LaTeX / TeX | Full document typesetting and macro ecosystem | Broadest package and macro coverage, high typographic fidelity | Full document toolchain, not a lightweight embeddable formula kernel, Mathwright is not full LaTeX |
| MathML Core | Web semantic math markup and browser rendering | Standard semantics, accessibility hooks, native browser styling | Browser-dependent layout and fonts, no deterministic cross-platform Scene/PDF/PNG API |
| MathLive | Interactive web math editor | Visual editing, virtual keyboard, LaTeX/MathML editing | Editor UI rather than a layout or rendering backend |

MathJax and KaTeX are stronger for rich DOM-based browser pages, Typst and LaTeX for whole-document authoring, and MathLive for interactive input.
Mathwright targets hosts that need a deterministic formula engine embedded in Rust, native, mobile, C, Node, WASM, CLI or PDF pipelines.
See [How Mathwright compares](https://lipen.github.io/mathwright/docs/explanation/comparison/) for the detailed tradeoffs.

## Rendered output

Every formula below is rendered from TeX by Mathwright with the bundled Latin Modern Math font.

| Rendered output | TeX source |
| --- | --- |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared"></picture> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Rendered formula: binomial coefficient n choose k equals n factorial over k factorial times n minus k factorial"></picture> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses"></picture> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2"></picture> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1"></picture> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v"></picture> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

## Use from Rust

The `mathwright` facade re-exports the parser, font provider, layout engine, Scene types and enabled renderers.
Add it from crates.io with `cargo add mathwright --features raster` or add the dependency to `Cargo.toml`.

```toml
[dependencies]
mathwright = { version = "0.3", features = ["svg", "pdf", "raster"] }
```

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    let data: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
    let font = engine.register_math_font("latin-modern", data)?;
    engine.set_default_math_font(font)?;
    let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
    println!("width = {} em", output.scene.width);
    Ok(())
}
```

## Use from npm

Install the native Node.js package or the browser WASM package.

```sh
npm install @mathwright/core
npm install @mathwright/wasm
```

Render from Node.js with the native addon.

```js
const fs = require("node:fs");
const { MathwrightEngine } = require("@mathwright/core");

const engine = new MathwrightEngine({ cacheEntries: 16 });
const font = fs.readFileSync("fonts/latinmodern-math.otf");
const fontId = engine.registerFont("lm-math", font);
engine.setDefaultMathFont(fontId);

const svg = engine.renderSvg(
  "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
  { display: true },
  32,
);
console.log(svg);
```

`@mathwright/core` is the native Node.js package with prebuilt platform packages for `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` and `win32-x64-msvc`.
The unscoped `mathwright` package is a thin bridge that re-exports `@mathwright/core`.
The browser example for `@mathwright/wasm` lives in [WebAssembly](#webassembly).
See [Publish npm packages](https://lipen.github.io/mathwright/docs/contributing/publish-npm/) for the package matrix and release flow.

## Use from JVM

The JVM host targets Java 22+ with the Foreign Function and Memory API and loads the native library from `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` or the packaged classpath resource.
Build the native library with `cargo build --locked -p mathwright-ffi` and package the host with `cd java && ./gradlew jar`.
Copy `java/build/libs/mathwright-jvm-<version>.jar` into your application as `libs/mathwright-jvm.jar`.
For Gradle add `implementation(files("libs/mathwright-jvm.jar"))`, target JVM 22, and pass `--enable-native-access=ALL-UNNAMED` to the run task.
The public surface is plain Java classes and works from Java and Kotlin.

### Java

```java
import java.nio.file.Files;
import java.nio.file.Path;
import org.mathwright.*;

public final class RenderFormula {
    public static void main(String[] args) throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            byte[] font = Files.readAllBytes(Path.of("fonts/latinmodern-math.otf"));
            int fontId = engine.registerFont("latinmodern", font);
            engine.setDefaultMathFont(fontId);
            String svg = engine.renderSvg(
                    "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
                    LayoutOptions.DISPLAY,
                    new SvgOptions(32.0, 0x000000FF));
            System.out.println(svg);
        }
    }
}
```

### Kotlin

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
            "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
            LayoutOptions.DISPLAY,
            SvgOptions(32.0, 0x000000FF),
        )
        println(svg)
    }
}
```

The JVM slice exposes SVG, RGBA, Canvas commands, parsing, inspection, measurement, validation, limits and capabilities.
See [Embed in JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) for Gradle setup, loading rules and API details.

## Use via C ABI

`mathwright-ffi` builds a static library and shared library with the generated `include/mathwright.h` header.
C, C++ and other FFI hosts share this boundary, including the Swift, Android and JVM wrappers.
Build it with `cargo build --release -p mathwright-ffi`.
Link with `-I include -L target/release -lmathwright_ffi` or use the CMake setup in the C ABI guide.

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    mw_engine_options_t engine_opts = {0};
    engine_opts.struct_size = sizeof(engine_opts);
    engine_opts.abi_version = MW_ABI_VERSION;
    mw_engine_t *engine = mw_engine_create(&engine_opts);
    if (!engine) return 2;

    FILE *file = fopen("fonts/latinmodern-math.otf", "rb");
    if (!file) return 2;
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    rewind(file);
    uint8_t *font = malloc((size_t)size);
    fread(font, 1, (size_t)size, file);
    fclose(file);

    uint32_t font_id = 0;
    if (mw_engine_register_font(engine, "lm-math", font, (size_t)size, &font_id) != MW_OK) {
        fprintf(stderr, "%s\n", mw_last_error());
        return 1;
    }
    mw_engine_set_default_math_font(engine, font_id);

    mw_layout_options_t layout = {0};
    layout.struct_size = sizeof(layout);
    layout.flags = MW_LAYOUT_DISPLAY;
    mw_scene_t *scene = NULL;
    if (mw_engine_layout(engine, "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}", &layout, &scene) != MW_OK) {
        fprintf(stderr, "%s\n", mw_last_error());
        return 1;
    }

    mw_render_options_t render = {0};
    render.struct_size = sizeof(render);
    render.px_per_em = 32.0;
    render.rgba_color = 0x000000FFu;
    char *svg = NULL;
    if (mw_render_svg(scene, &render, &svg) == MW_OK) {
        puts(svg);
        mw_buf_free((uint8_t *)svg, strlen(svg) + 1);
    }

    mw_scene_destroy(scene);
    free(font);
    mw_engine_destroy(engine);
    return 0;
}
```

Buffers returned by the library are released with `mw_buf_free`, and handles use `mw_scene_destroy` and `mw_engine_destroy`.
See [Embed via C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) for option structs, threading, panics and memory rules.

## Use from Apple, Android and OpenHarmony

Each platform wrapper keeps the same engine and error codes behind its native language API.
See the host guides for packaging, loading and limits.

### Apple

Add the extracted package directory as a local Swift package in Xcode or as `.package(path: "../Mathwright")` in `Package.swift`, then add the `Mathwright` product to the target and include `fonts/latinmodern-math.otf` in Copy Bundle Resources.

```swift
import Foundation
import Mathwright

let engine = try MathwrightEngine()
let font = try Data(contentsOf: URL(fileURLWithPath: "fonts/latinmodern-math.otf"))
let fontId = try engine.registerFont(name: "latinmodern", data: font)
try engine.setDefaultMathFont(fontId)

let svg = try engine.renderSvg(
    "\\frac{a+b}{c}",
    layout: .displayStyle,
    options: SvgOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
)
print(svg)
```

See [Embed on Apple](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/) for SwiftPM and XCFramework setup.

### Android

For Gradle copy the release AAR as `libs/mathwright-android.aar` and add `implementation(files("libs/mathwright-android.aar"))` to the app module.

```kotlin
import android.app.Activity
import android.graphics.Bitmap
import android.widget.ImageView
import org.mathwright.android.BitmapHelper
import org.mathwright.android.FontLoader
import org.mathwright.android.LayoutOptions
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RenderOptions

fun renderFormula(activity: Activity, imageView: ImageView) {
    val font = FontLoader.readAsset(activity.assets, "latinmodern-math.otf")
    MathwrightEngine().use { engine ->
        val fontId = engine.registerFont("latinmodern", font)
        engine.setDefaultMathFont(fontId)
        val image = engine.renderRgba(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            RenderOptions(32.0, 0x000000FF),
        )
        val bitmap: Bitmap = BitmapHelper.toBitmap(image)
        imageView.setImageBitmap(bitmap)
    }
}
```

See [Embed on Android](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/) for the AAR and JNI setup.

### OpenHarmony

Add `"mathwright-ohos": "file:../libs/mathwright-ohos.har"` to the module `oh-package.json5` and run `ohpm install`.

```ts
import { MathwrightEngine } from 'mathwright-ohos';

const engine = new MathwrightEngine({ cacheEntries: 256 });
const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
const id = engine.registerFont('lm-math', font);
engine.setDefaultMathFont(id);
const svg = engine.renderSvg('\\frac{a+b}{c}', { display: true }, vp2px(24));
```

See [Embed on OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) for the HAR and ArkTS setup.

## Hosts and integrations

| Surface | Entry point | Details |
|---|---|---|
| Rust | `mathwright` facade, `mathwright-core`, `mathwright-font`, `mathwright-scene` | [Embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) |
| CLI and WASI | `mathwright` binary from `mathwright-cli` | [Use the CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) |
| Browser | `@mathwright/wasm`, interactive [Playground](https://lipen.github.io/mathwright/playground/) | [Render on the web](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) |
| Node.js | `@mathwright/core`, `mathwright`, Node WASM build | [Examples](https://lipen.github.io/mathwright/docs/examples/) |
| C ABI | `include/mathwright.h`, `libmathwright_ffi` | [Embed via C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) |
| JVM | Java 22+ FFM host in `java/` for Java and Kotlin | [Embed in JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) |
| Apple | Swift package with XCFramework in `apple/` | [Embed on Apple](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/) |
| Android | JNI host and AAR in `android/` | [Embed on Android](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/) |
| OpenHarmony | `mathwright-ohos` N-API module and HAR | [Embed on OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) |
| Desktop | `mathwright-viewer` | [Use the desktop viewer](https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/) |
| Agents and MCP | `mathwright-agent`, `mathwright-mcp` | [Agent surface](https://lipen.github.io/mathwright/docs/reference/agent-surface/) |

## Workspace layout

| Area | Crates |
|---|---|
| Core | `mathwright-ir`, `mathwright-input`, `mathwright-font`, `mathwright-model`, `mathwright-core`, `mathwright-scene`, `mathwright-render` |
| Render backends | `mathwright-svg`, `mathwright-pdf`, `mathwright-raster` |
| Hosts and tools | `mathwright`, `mathwright-agent`, `mathwright-ffi`, `mathwright-wasm`, `mathwright-node`, `mathwright-ohos`, `mathwright-cli`, `mathwright-mcp`, `mathwright-viewer` |
| Font tooling | `mathwright-fontgen` |

## WebAssembly

Build the browser package with the same release settings used by CI.

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

Render in a browser with the same WASM package.

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const font = new Uint8Array(
  await (await fetch("fonts/latinmodern-math.otf")).arrayBuffer(),
);
const fontId = engine.registerFont("lm-math", font);
engine.setDefaultMathFont(fontId);
const svg = engine.renderSvg(
  "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
  { display: true },
  32,
);
document.querySelector("#preview").innerHTML = svg;
```

`mathwright-wasm` exposes `MathwrightEngine` with font registration, layout, SVG, RGBA, PDF, MathML and Canvas commands.
The browser bundle stays within the CI gate of 2.5 MiB raw and 900 KiB gzip.
Open the [live Playground](https://lipen.github.io/mathwright/playground/) or run `just web-demo` locally.

<a href="https://lipen.github.io/mathwright/playground/"><img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Mathwright Playground rendering a fraction and radical with SVG output selected" width="760"></a>

## Syntax and strictness

Mathwright targets a practical math-mode subset, not full TeX or Typst.
Mathwright lays out one formula at a time.
Line breaking and inline paragraph composition belong to the host and use `measure` or `layout` metrics.
It supports inputs from TeX, Typst math, MathML Core, UnicodeMath, OMML and AST JSON, with shared limits, diagnostics and source spans.
The TeX subset includes framed backgrounds, cancel variants, middle delimiters, bold italic math, continued and generic fractions and angle bracket aliases.
The default TeX profile also enables selected `amsmath` and `mathtools` commands such as `\coloneqq`, `\mathclap`, `\mathllap`, `\mathrlap`, `\xrightarrow`, `\xleftarrow` and `\xleftrightarrow`.
The Typst math subset version 2 covers fractions, roots, scripts, delimiters, matrices with augmentation and gaps, accents and shells, corner attachments, stretch and mid, cancel options, styles, colors and cramped sizes.
Unsupported TeX commands and Typst constructs return structured errors with byte offsets instead of producing a broken formula.
Macros, TikZ, document generation and arbitrary package loading are intentionally outside the subset.
OMML parses one standalone Office Math XML fragment with namespace handling, DTD rejection and explicit loss reports for Office visual properties.

See [Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/), the [TeX subset](https://lipen.github.io/mathwright/docs/reference/tex-subset/), the [Typst math subset](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) and [Errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/) for the exact rules, loss matrix and error codes.

## Documentation and checks

The full documentation is available in English at [lipen.github.io/mathwright/docs/](https://lipen.github.io/mathwright/docs/) and in Russian at [lipen.github.io/mathwright/ru/docs/](https://lipen.github.io/mathwright/ru/docs/).
It follows Diátaxis and covers tutorials, how-to guides, reference and explanation.
Start with [Your first formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/), the [CLI guide](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) or the [TeX subset reference](https://lipen.github.io/mathwright/docs/reference/tex-subset/).

Local checks and documentation builds are wrapped in Just.

```sh
just check-all
just docs-check
just docs-serve
```

Run `just ci` to trigger CI on `master` and watch the run through the GitHub CLI.

## Status

The project is in active 0.4.0 development.
See [CHANGELOG.md](CHANGELOG.md) for landed changes and [architecture notes](website/src/content/docs/docs/explanation/architecture.mdx) for design details.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
Bundled fonts keep their own licenses, see [fonts/PROVENANCE.md](fonts/PROVENANCE.md).
