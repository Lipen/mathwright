<div align="center">

<p><strong>English</strong> | <a href="README.ru.md">Русский</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/hero-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/hero-light.svg">
  <img src="website/assets/readme/hero-light.svg" alt="Mathwright: notation in, geometry out." width="880">
</picture>

<p>
  <a href="https://github.com/Lipen/mathwright/actions/workflows/ci.yml"><img src="https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI"></a>
  <a href="https://lipen.github.io/mathwright/"><img src="https://img.shields.io/badge/site-online-2f81f7" alt="Documentation site"></a>
  <a href="https://docs.rs/mathwright"><img src="https://img.shields.io/docsrs/mathwright" alt="docs.rs documentation"></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1" alt="MIT OR Apache-2.0 license"></a>
</p>
<p>
  <a href="https://crates.io/crates/mathwright"><img src="https://img.shields.io/crates/v/mathwright.svg" alt="crates.io version"></a>
  <a href="https://www.npmjs.com/package/@mathwright/core"><img src="https://img.shields.io/npm/v/%40mathwright%2Fcore.svg" alt="@mathwright/core npm version"></a>
  <a href="https://www.npmjs.com/package/@mathwright/wasm"><img src="https://img.shields.io/npm/v/%40mathwright%2Fwasm.svg" alt="@mathwright/wasm npm version"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.88-orange" alt="Minimum supported Rust version 1.88"></a>
</p>

<p>
  <a href="https://lipen.github.io/mathwright/docs/">Documentation</a> ·
  <a href="https://lipen.github.io/mathwright/playground/">Playground</a> ·
  <a href="https://lipen.github.io/mathwright/demos/">Live demos</a> ·
  <a href="https://lipen.github.io/mathwright/docs/examples/">Code examples</a> ·
  <a href="https://lipen.github.io/mathwright/docs/reference/agent-surface/">Agent API</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

**Mathwright** is a deterministic math typesetting and rendering engine written in Rust.
It turns TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML and AST JSON into one canonical Math IR, lays formulas out from the OpenType `MATH` tables in the font you provide, and renders SVG, PDF, PNG, RGBA, Canvas commands or MathML Core.
The same formula, font bytes, options and layout version produce byte-identical output on every platform.

## Quick start

The `mathwright` CLI requires Rust 1.88 or newer and bundles Latin Modern Math.

```sh
cargo install mathwright-cli --locked
mathwright render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' \
  --display --svg out.svg --png out.png --pdf out.pdf --mathml out.mml
mathwright render 'binom(a, b)' --format typst-math --display --svg binom.svg
mathwright parse '\frac{a+b}{c}' --json
mathwright export '\frac{a+b}{c}' --to omml
```

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/formula-light.svg">
  <img src="website/assets/readme/formula-light.svg" alt="Rendered output of the first command: sum of i squared from 1 to n equals n times n plus 1 times 2n plus 1 over 6" width="360">
</picture>
</div>

The first command renders the formula above with the bundled Latin Modern Math.
The last command exports a native Office Math fragment for Word and Office.
Use `--format` for `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml` or `ast-json`, `--font` to load another OpenType MATH font and `--preamble` for bounded TeX macros.
The [CLI guide](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) covers JSON, agent output and verification commands.

## Why Mathwright

- **Typography from the font.** Axis height, rule thickness, script scaling, delimiter variants and stretchy assemblies come from the OpenType `MATH` table of the registered font. Math glyphs stay strict while `\text{}` follows ordered text fallback chains.
- **Deterministic by construction.** The same formula, font bytes, options and layout version produce identical output on every host. Cache keys include the font, preamble, effective limits and layout version.
- **One layout, every output.** SVG, path-only or searchable PDF, PNG/RGBA, Canvas commands and MathML Core share one Scene. Math IR also exports to TeX, UnicodeMath and OMML with explicit loss records.
- **Embed anywhere.** The same Rust core ships as the CLI, Rust facade, C and C++ libraries, JVM library, Apple package, Android library, OpenHarmony module, browser WASM, Node.js addon and MCP server with shared limits, structured errors and capabilities.

Mathwright owns the formula layer. Text exports, MathML, `speech/1` plans and render targets feed document hosts, while page composition, selection, OCR and TTS stay in host layers.

## Pipeline

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/pipeline-light.svg">
  <img src="website/assets/readme/pipeline-light.svg" alt="Mathwright pipeline from input formats through frontend adapters and Math IR to OpenType MATH layout, Scene, SVG, PDF, PNG, Canvas and MathML Core." width="820">
</picture>
</div>

Frontend adapters stop at one canonical Math IR.
Layout is font-driven and format-neutral, and one Scene feeds every renderer and exporter.

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/playground/">
  <img src="website/assets/readme/playground.png" alt="Mathwright Playground rendering a formula with source, SVG, PNG, PDF, MathML, IR and Scene panels." width="760">
</a>
</div>

[Open the Playground](https://lipen.github.io/mathwright/playground/) to run the same WASM engine in a browser without installation.
Edit TeX, Typst math, MathML, UnicodeMath, AsciiMath, OMML or AST JSON with syntax highlighting, inspect Math IR, Scene, metrics, warnings and Canvas commands, and export SVG, PNG, PDF or MathML.
[Live demos](https://lipen.github.io/mathwright/demos/) show `<mathwright-formula>` pages, and [code examples](https://lipen.github.io/mathwright/docs/examples/) map common operations across CLI, Rust, C ABI, WASM, Node.js and OpenHarmony.

### Gallery

Rendered from TeX with bundled Latin Modern Math.
Click any render to open it in the [Playground](https://lipen.github.io/mathwright/playground/).

| Render | TeX source |
|---|---|
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cfrac%7Ba%2Bb%7D%7Bc%7D%20%3D%20%5Csqrt%7Bx%5E2%20%2B%20y%5E2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/fraction-root-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/fraction-root-light.svg"><img src="website/assets/readme/fraction-root-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared" width="220"></picture></a> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cbinom%7Bn%7D%7Bk%7D%20%3D%20%5Cfrac%7Bn!%7D%7Bk!(n-k)!%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/binomial-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/binomial-light.svg"><img src="website/assets/readme/binomial-light.svg" alt="Rendered formula: binomial coefficient n choose k equals n factorial over k factorial times n minus k factorial" width="220"></picture></a> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cbegin%7Bpmatrix%7D%20a%20%26%20b%20%5C%5C%20c%20%26%20d%20%5Cend%7Bpmatrix%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/matrix-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/matrix-light.svg"><img src="website/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses" width="150"></picture></a> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cint_0%5E%5Cinfty%20e%5E%7B-x%5E2%7D%5C%2Cdx%20%3D%20%5Cfrac%7B%5Csqrt%7B%5Cpi%7D%7D%7B2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/integral-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/integral-light.svg"><img src="website/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2" width="220"></picture></a> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Clim_%7Bx%20%5Cto%200%7D%20%5Cfrac%7B%5Csin%20x%7D%7Bx%7D%20%3D%201"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/limit-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/limit-light.svg"><img src="website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1" width="220"></picture></a> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cmathbb%7BR%7D%5En%20%5Cto%20%5Cmathbb%7BC%7D%2C%20%5Cquad%20%5Cwidehat%7Bf%7D%20%3D%20%5Cvec%7Bv%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/styles-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/styles-light.svg"><img src="website/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v" width="220"></picture></a> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

## Embed

<p>
  <a href="https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/"><img src="website/assets/readme/badges/en/rust.svg" alt="Rust"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/use-the-cli/"><img src="website/assets/readme/badges/en/cli.svg" alt="CLI"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/"><img src="website/assets/readme/badges/en/c-abi.svg" alt="C ABI"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/"><img src="website/assets/readme/badges/en/cpp.svg" alt="C++"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/"><img src="website/assets/readme/badges/en/desktop.svg" alt="Desktop"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/"><img src="website/assets/readme/badges/en/browser.svg" alt="Browser"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/#use-from-nodejs"><img src="website/assets/readme/badges/en/node.svg" alt="Node.js"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/"><img src="website/assets/readme/badges/en/jvm.svg" alt="JVM"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/"><img src="website/assets/readme/badges/en/apple.svg" alt="Apple"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-android/"><img src="website/assets/readme/badges/en/android.svg" alt="Android"></a>
  <a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/"><img src="website/assets/readme/badges/en/openharmony.svg" alt="OpenHarmony"></a>
  <a href="https://lipen.github.io/mathwright/docs/reference/agent-surface/"><img src="website/assets/readme/badges/en/agents.svg" alt="Agents and MCP"></a>
</p>

The Rust facade gives direct access to the engine, and every other host wraps the same core.

```toml
[dependencies]
mathwright = { version = "0.10", features = ["svg", "pdf", "raster"] }
```

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions, RenderOptions, SvgBackend, SvgOptions, render_scene};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    let font = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
    let font_id = engine.register_math_font("latin-modern", font)?;
    engine.set_default_math_font(font_id)?;

    let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
    let svg = render_scene(
        &output.scene,
        engine.fonts(),
        SvgBackend::new(SvgOptions::default()),
        &RenderOptions { px_per_em: 24.0, ..RenderOptions::default() },
    )?;
    std::fs::write("formula.svg", svg)?;
    Ok(())
}
```

`svg` and `pdf` are enabled by default, `raster` adds PNG and RGBA output, and `speech` adds the neutral `speech/1` plan and basic English renderer.
For JavaScript, install the native Node.js addon or the browser WASM package.

```sh
npm install @mathwright/core   # Node.js native addon
npm install @mathwright/wasm   # browser WASM
```

The `@mathwright/wasm/element` subpath provides the `<mathwright-formula>` custom element with a request-scoped `preamble` attribute for bounded TeX macros, a canonical `getTeX()` method, a `streaming` mode that renders unfinished TeX and Typst math chunks until `finishStreaming()` performs the strict final render, and an opt-in `selectable` layer for copying canonical TeX by dragging over the formula.
The `@mathwright/wasm/ssr` subpath renders SVG, MathML, canonical TeX and declarative shadow DOM in Node so the element hydrates without an initial WASM request.
WASM, Node and OHOS expose `exportText` for canonical TeX, UnicodeMath and OMML, and CLI, Node and OHOS expose the `speech/1` plan with basic English text.
Custom frontends and renderers can link at compile time through `NamedFrontend` and `RenderBackend`.
Prebuilt C and C++ shared-library archives for Linux x64/arm64, Windows x64, macOS x64/arm64 and OpenHarmony arm64/x64, plus the Android AAR, Apple Swift XCFramework package and OpenHarmony HAR, ship on [GitHub Releases](https://github.com/Lipen/mathwright/releases).

## Outputs

| Output | Use it for | Behavior |
|---|---|---|
| SVG | Docs, SSR and `<img>` embeds | Vector glyph paths in `currentColor` by default or resolved colors with `ColorMode::Resolved` |
| PDF | Print and attachments | Deterministic single-page vector output, path-only by default. `--pdf-text` adds a Type3 text layer with ToUnicode |
| PNG / RGBA | Thumbnails and native image APIs | Straight sRGB RGBA8 by default with optional premultiplied alpha |
| Draw commands | Canvas, Path2D and ArkTS canvases | `draw-commands/1` with `px` or `em` units, resolved or theme paint, viewport and culling |
| MathML Core | Accessibility and semantic search | Presentation MathML serialized directly from Math IR |
| Speech plan | Screen readers and accessible previews | Neutral `speech/1` tree from Math IR, plus an optional basic English renderer |
| Text export | Copy as TeX, diffs, Office equations and agent workflows | Deterministic TeX, UnicodeMath or OMML export with explicit loss entries |

Mathwright lays out one formula at a time.
Line breaking, page composition, equation numbering and document classes stay in the host.
See [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/), the [PDF guide](https://lipen.github.io/mathwright/docs/how-to/export-pdf/) and [errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/).

## Input formats

| Format | Version | Highlights |
|---|---|---|
| TeX | `tex/1` | Practical math subset with fractions, roots, scripts, matrices, integrals, limits, accents, stretchy delimiters, `\text{}`, colors, cancel, framing and bounded preamble macros |
| Typst math | `typst-math/1` | Fractions, roots, scripts, matrices, cases, accents, cancel, text and styles |
| MathML Core | `mathml/1` | Presentation MathML subset with loss-aware import and export |
| UnicodeMath | `unicodemath/1` | Compact notation with Unicode math symbols and ASCII-compatible aliases |
| AsciiMath | `asciimath/1` | MathJax and ASCIIMathML core subset with fractions, roots, scripts, matrices, accents and commands |
| OMML | `omml/1` | Standalone Word and Office `oMath` and `oMathPara` XML fragments |
| AST JSON | `ast-json/1` | Strict versioned envelope around canonical Math IR nodes for programmatic inputs |

All frontends share diagnostics, source spans, resource limits and the same Math IR.
[Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/) · [TeX subset](https://lipen.github.io/mathwright/docs/reference/tex-subset/) · [Typst math subset](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) · [Extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/)

## How Mathwright compares

MathJax and KaTeX render math inside web pages, while Typst is a full document compiler.
Mathwright is a Rust layout and rendering engine that embeds in browsers, servers and native apps, computes one deterministic Scene and exports it to every target.
See the [detailed comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/) for MathJax, KaTeX, Typst, LaTeX, MathML Core and MathLive.

## Documentation

- [Documentation home](https://lipen.github.io/mathwright/docs/) with tutorials, guides, reference and explanations.
- [First formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/) and [CLI reference](https://lipen.github.io/mathwright/docs/reference/cli/) to render, inspect and verify formulas.
- [Code examples](https://lipen.github.io/mathwright/docs/examples/) map one operation across CLI, Rust, C ABI, WASM, Node.js and OpenHarmony.
- [Agent surface](https://lipen.github.io/mathwright/docs/reference/agent-surface/) and [use from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) cover JSON workflows and MCP.
- [Architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/), [determinism and performance](https://lipen.github.io/mathwright/docs/explanation/determinism-and-performance/), [extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/) and [comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/) describe design and tradeoffs.
- [Embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/), [C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/), [C++](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/), [JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/), [Apple](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/), [Android](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/), [OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/), [web and Node.js](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) and the [web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/).

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [Font licenses](fonts/PROVENANCE.md)
