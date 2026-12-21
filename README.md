# Mathwright

**English** | [Русский](README.ru.md)

[![CI](https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Lipen/mathwright/actions/workflows/ci.yml) [![crates.io](https://img.shields.io/crates/v/mathwright.svg)](https://crates.io/crates/mathwright) [![npm mathwright](https://img.shields.io/npm/v/mathwright.svg)](https://www.npmjs.com/package/mathwright) [![npm @mathwright/core](https://img.shields.io/npm/v/%40mathwright%2Fcore.svg)](https://www.npmjs.com/package/@mathwright/core) [![docs.rs](https://img.shields.io/docsrs/mathwright)](https://docs.rs/mathwright) [![docs](https://img.shields.io/badge/docs-online-2f81f7)](https://lipen.github.io/mathwright/docs/) [![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1)](LICENSE-MIT) [![MSRV](https://img.shields.io/badge/MSRV-1.88-orange)](Cargo.toml)

**Rust engine for deterministic math typesetting.**

Mathwright takes TeX, Typst math, MathML Core, UnicodeMath, OMML or AST JSON, builds canonical Math IR, lays out the formula with OpenType MATH and renders one deterministic result to SVG, PDF, PNG, Canvas commands or accessible MathML.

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
| Output | SVG, vector PDF, PNG/RGBA, Canvas commands and MathML Core are built from the same layout result. |
| Hosts | Rust, C ABI, Swift/Apple, JVM, Android, CLI/WASI, browser WASM, Node.js, OpenHarmony and MCP expose the same engine and error codes. |
| Determinism | Equal input, options, font bytes and layout version produce byte-identical Scene and PDF output. |
| Strictness | Unsupported syntax returns a structured error with code and byte offset instead of a silently broken formula. |

## Quick start

Build the CLI and render the first formula.
The CLI bundles Latin Modern Math, so no external font is required.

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

```sh
npm install @mathwright/core
npm install @mathwright/wasm
```

`@mathwright/core` is the native Node.js package with prebuilt platform packages for `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` and `win32-x64-msvc`.
The unscoped `mathwright` package is a thin bridge that re-exports `@mathwright/core`. `@mathwright/wasm` is the browser WASM package.
See [Publish npm packages](https://lipen.github.io/mathwright/docs/contributing/publish-npm/) for the package matrix and release flow.

## Hosts and integrations

| Surface | Entry point | Details |
|---|---|---|
| Rust | `mathwright` facade, `mathwright-core`, `mathwright-font`, `mathwright-scene` | [Embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) |
| CLI and WASI | `mathwright` binary from `mathwright-cli` | [Use the CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) |
| Browser | `@mathwright/wasm`, interactive [Playground](https://lipen.github.io/mathwright/playground/) | [Render on the web](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) |
| Node.js | `@mathwright/core`, `mathwright`, Node WASM build | [Examples](https://lipen.github.io/mathwright/docs/examples/) |
| C ABI | `include/mathwright.h`, `libmathwright_ffi` | [Embed via C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) |
| JVM | Java 22+ FFM host in `java/` | [Embed in JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) |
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

`mathwright-wasm` exposes `MathwrightEngine` with font registration, layout, SVG, RGBA, PDF, MathML and Canvas commands.
The browser bundle stays within the CI gate of 2.5 MiB raw and 900 KiB gzip.
Open the [live Playground](https://lipen.github.io/mathwright/playground/) or run `just web-demo` locally.

<a href="https://lipen.github.io/mathwright/playground/"><img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Mathwright Playground rendering a fraction and radical with SVG output selected" width="760"></a>

## Syntax and strictness

Mathwright targets a practical math-mode subset, not full TeX or Typst.
It supports inputs from TeX, Typst math, MathML Core, UnicodeMath, OMML and AST JSON, with shared limits, diagnostics and source spans.
The TeX subset includes framed backgrounds, cancel variants, middle delimiters, bold italic math, continued and generic fractions and angle bracket aliases.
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

The project is in active 0.3.0 development.
See [CHANGELOG.md](CHANGELOG.md) for landed changes and [architecture notes](website/src/content/docs/docs/explanation/architecture.mdx) for design details.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
Bundled fonts keep their own licenses, see [fonts/PROVENANCE.md](fonts/PROVENANCE.md).
