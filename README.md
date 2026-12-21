<div align="center">

<p><strong>English</strong> | <a href="README.ru.md">Русский</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/hero-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/hero-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/hero-light.svg" alt="Mathwright: notation in, geometry out." width="880">
</picture>

<p>
  <a href="https://github.com/Lipen/mathwright/actions/workflows/ci.yml"><img src="https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI"></a>
  <a href="https://lipen.github.io/mathwright/"><img src="https://img.shields.io/badge/site-GitHub%20Pages-2f81f7" alt="site"></a>
  <a href="https://docs.rs/mathwright"><img src="https://img.shields.io/docsrs/mathwright" alt="docs.rs"></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1" alt="license"></a>
  <a href="https://crates.io/crates/mathwright"><img src="https://img.shields.io/crates/v/mathwright.svg" alt="crates.io"></a>
  <a href="https://www.npmjs.com/package/@mathwright/core"><img src="https://img.shields.io/npm/v/%40mathwright%2Fcore.svg" alt="npm"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.88-orange" alt="MSRV"></a>
</p>

<p>
  <a href="https://lipen.github.io/mathwright/docs/">Documentation</a> · <a href="https://lipen.github.io/mathwright/playground/">Playground</a> · <a href="https://lipen.github.io/mathwright/docs/explanation/extensions/">Extensions</a> · <a href="https://lipen.github.io/mathwright/docs/explanation/comparison/">Comparison</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

Deterministic math typesetting in Rust.
Mathwright takes TeX, Typst math, MathML Core, UnicodeMath, OMML or AST JSON, lowers it to one canonical Math IR, and lays it out with OpenType `MATH` tables from the font you register.
It runs as a compiled engine with no DOM or browser dependency and produces one deterministic `Scene` for SVG, PDF, PNG, Canvas and accessible MathML.

<p align="center">
  <strong>6</strong> input formats · <strong>5</strong> outputs · <strong>12</strong> host surfaces · <strong>1</strong> deterministic Scene
</p>

<p align="center">
<a href="#why-mathwright">Why</a> · <a href="#pipeline">Pipeline</a> · <a href="#quick-start">Quick start</a> · <a href="#playground">Playground</a> · <a href="#gallery">Gallery</a> · <a href="#embed">Embed</a> · <a href="#extensions">Extensions</a> · <a href="#comparison">Comparison</a> · <a href="#quality">Quality</a> · <a href="#boundaries">Boundaries</a>
</p>

## Why Mathwright

<table>
<tr>
<td width="50%" valign="top">
<strong>Deterministic by construction</strong><br>
Same input, options, font bytes and layout version give byte-identical Scene and PDF output across every host.
</td>
<td width="50%" valign="top">
<strong>OpenType MATH, explicit fonts</strong><br>
Metrics, variants and assemblies come from the registered font, with no system fallback and structured <code>MissingGlyph</code> errors.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>Six inputs, one Math IR</strong><br>
TeX, Typst math, MathML Core, UnicodeMath, OMML and AST JSON share diagnostics, source spans and resource limits.
</td>
<td width="50%" valign="top">
<strong>One Scene, every target</strong><br>
SVG, PDF, PNG and Canvas paint the same Scene in <code>em</code> units, and MathML Core is serialized from Math IR.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>Embed anywhere</strong><br>
Rust, C ABI, C++, JVM, Swift, Android, OpenHarmony, Node.js, WASM, CLI and MCP wrap one engine with shared errors and limits.
</td>
<td width="50%" valign="top">
<strong>Fast and predictable</strong><br>
Ordinary layouts take tens of microseconds and cache hits stay near sixty nanoseconds in sample baselines, while every host enforces explicit limits.
</td>
</tr>
</table>

## Pipeline

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/pipeline-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/pipeline-light.svg" alt="Mathwright pipeline from six input formats through frontend adapters and Math IR to OpenType MATH layout, Scene, SVG, PDF, PNG, Canvas and MathML Core." width="820">
</picture>
</div>

Input syntax stops at the frontend boundary.
Everything after Math IR is format-neutral.

## Quick start

The `mathwright` CLI requires Rust 1.88+ and bundles Latin Modern Math.

```sh
cargo install mathwright-cli --locked
mathwright render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' --display --svg out.svg --png out.png --pdf out.pdf --mathml out.mml
mathwright render 'binom(a, b)' --format typst-math --display --svg binom.svg
mathwright parse '\frac{a+b}{c}' --json
```

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/formula-light.svg" alt="Rendered output of the first command: sum of i squared from 1 to n equals n times n plus 1 times 2n plus 1 over 6" width="360">
</picture>
</div>

First command output, rendered with the bundled Latin Modern Math.
From code: `cargo add mathwright --features svg,pdf,raster` for Rust, `npm install @mathwright/core` for Node.js and `npm install @mathwright/wasm` for browsers.
Other inputs: `--format mathml`, `unicodemath`, `omml`, `ast-json`.
Other fonts: `--font fonts/STIXTwoMath-Regular.otf`.
See [CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) and [agent surface](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/).

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/playground/">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/playground.png">
  <img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Mathwright Playground rendering a formula with source, SVG, PNG, PDF, MathML, IR and Scene panels." width="760">
</picture>
</a>
</div>

[Open the Playground](https://lipen.github.io/mathwright/playground/) in the browser.
It runs the same WASM engine without installation.

- Live editor for TeX, Typst math, MathML, UnicodeMath, OMML and AST JSON.
- Inspect Math IR, Scene, metrics, errors and Canvas commands.
- Export SVG, PNG, PDF and MathML.

## Gallery

Rendered from TeX with bundled Latin Modern Math.
Click any render to open it in [Playground](https://lipen.github.io/mathwright/playground/).

| Render | TeX source |
|---|---|
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cfrac%7Ba%2Bb%7D%7Bc%7D%20%3D%20%5Csqrt%7Bx%5E2%20%2B%20y%5E2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg"><source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg"><img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared" width="220"></picture></a> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cbinom%7Bn%7D%7Bk%7D%20%3D%20%5Cfrac%7Bn!%7D%7Bk!(n-k)!%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg"><source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg"><img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Rendered formula: binomial coefficient n choose k equals n factorial over k factorial times n minus k factorial" width="220"></picture></a> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cbegin%7Bpmatrix%7D%20a%20%26%20b%20%5C%5C%20c%20%26%20d%20%5Cend%7Bpmatrix%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg"><source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg"><img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses" width="150"></picture></a> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cint_0%5E%5Cinfty%20e%5E%7B-x%5E2%7D%5C%2Cdx%20%3D%20%5Cfrac%7B%5Csqrt%7B%5Cpi%7D%7D%7B2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg"><source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-light.svg"><img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2" width="220"></picture></a> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Clim_%7Bx%20%5Cto%200%7D%20%5Cfrac%7B%5Csin%20x%7D%7Bx%7D%20%3D%201"><picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg"><source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-light.svg"><img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1" width="220"></picture></a> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cmathbb%7BR%7D%5En%20%5Cto%20%5Cmathbb%7BC%7D%2C%20%5Cquad%20%5Cwidehat%7Bf%7D%20%3D%20%5Cvec%7Bv%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg"><source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-light.svg"><img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v" width="220"></picture></a> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

More specimens and runnable commands: [Examples](https://lipen.github.io/mathwright/docs/examples/).

## Embed

The snippet below uses the Rust facade.
C ABI, C++, JVM, Swift, Android, OpenHarmony, Node.js, browser WASM and MCP wrap the same engine.

```toml
[dependencies]
mathwright = { version = "0.4", features = ["svg", "pdf", "raster"] }
```

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    let font = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
    let font_id = engine.register_math_font("latin-modern", font)?;
    engine.set_default_math_font(font_id)?;

    let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
    println!("width = {} em", output.scene.width);
    Ok(())
}
```

| Surface | Entry point | Guide |
|---|---|---|
| Rust | `mathwright` facade and workspace crates | [Embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) |
| CLI and WASI | `mathwright` | [CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) |
| Browser and bundlers | `@mathwright/wasm` | [Web](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) |
| Node.js, Electron, server | `@mathwright/core` | [Node.js](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/#use-from-nodejs) |
| JVM | Java 22+ FFM host | [JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) |
| C ABI | `include/mathwright.h` | [C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) |
| C++ | `cpp/include/mathwright.hpp`, CMake config and Meson recipe | [C ABI and C++](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) |
| Apple (Swift) | `apple/` Swift package with XCFramework over C ABI | [Apple](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/) |
| Android | JNI AAR | [Android](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/) |
| OpenHarmony | N-API HAR | [OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) |
| Desktop viewer | `mathwright-viewer` | [Viewer](https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/) |
| Agents and MCP | `mathwright-mcp` | [MCP](https://lipen.github.io/mathwright/docs/reference/agent-surface/) |

## Extensions

> **Batteries, not LaTeX parity:** the default TeX profile is a curated `amsmath`/`mathtools` battery.
> `TexExtensions::STRICT` keeps the base subset, and rare package commands stay unsupported.

One core symbol can be bound to several frontends:

| Core symbol | TeX | UnicodeMath | Typst math |
|---|---|---|---|
| `≔` | `\coloneqq` | `≔` | `≔` |
| `≕` | `\eqqcolon` | `≕` | `≕` |
| `∷` | `\dblcolon` | `∷` | `∷` |

[Extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/) · [TeX subset](https://lipen.github.io/mathwright/docs/reference/tex-subset/)

## Comparison

Each card lists the other tool's strength, its limit and Mathwright's corresponding choice.

<table>
<tr>
<td width="50%" valign="top">
<strong>MathJax</strong><br>
<strong>Has:</strong> browser and Node.js DOM math, broad TeX and MathML.<br>
<strong>Limit:</strong> DOM-adapter metrics, large JS runtime.<br>
<strong>MW:</strong> no-DOM Rust layout, deterministic Scene, native and PDF targets.
</td>
<td width="50%" valign="top">
<strong>KaTeX</strong><br>
<strong>Has:</strong> fast synchronous TeX in the browser.<br>
<strong>Limit:</strong> CSS and font driven layout, no native or Scene pipeline.<br>
<strong>MW:</strong> OpenType MATH from registered fonts, one Scene for web, native, PDF and PNG.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>Typst</strong><br>
<strong>Has:</strong> document compiler with integrated math.<br>
<strong>Limit:</strong> document tool, not a multi-input formula kernel.<br>
<strong>MW:</strong> six inputs to Math IR to embeddable Scene, document layout stays with the host.
</td>
<td width="50%" valign="top">
<strong>LaTeX / TeX</strong><br>
<strong>Has:</strong> full documents, macros and packages.<br>
<strong>Limit:</strong> full toolchain and macro model, not an embeddable formula engine.<br>
<strong>MW:</strong> curated math subset and batteries with structured unsupported errors.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>MathML Core</strong><br>
<strong>Has:</strong> standard semantics in browsers.<br>
<strong>Limit:</strong> browser-dependent layout and fonts.<br>
<strong>MW:</strong> MathML serialized from Math IR while geometry lives in deterministic Scene.
</td>
<td width="50%" valign="top">
<strong>MathLive</strong><br>
<strong>Has:</strong> interactive formula editor UI.<br>
<strong>Limit:</strong> editor, not a layout or rendering backend.<br>
<strong>MW:</strong> headless layout and rendering engine behind your editor UI.
</td>
</tr>
</table>

MathJax remains stronger for rich DOM pages.
Mathwright targets deterministic formula pipelines.
[Detailed comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/)

## Quality

Output stability is part of the API, so every change runs through layered checks.

| Gate | What it protects |
|---|---|
| Golden corpus | Scene JSON and SVG snapshots for every corpus formula |
| Pixel goldens | Raster anti-aliasing and blending within the golden pixel tolerance |
| Determinism hashes | Equal aggregate Scene SHA-256 across native, qemu and WASI builds |
| Fuzzing | Parsers, layout, fonts and Scene serialization never panic on arbitrary input |
| Model and formal checks | Stateright engine lifecycle, Kani limit predicates and Miri contract tests |
| Lint and supply chain | `clippy -D warnings`, denied `unwrap_used`/`expect_used`, rustdoc and `cargo deny` |

Sample `--quick` baselines on a development x86_64 machine: 16.8 µs for a quadratic layout and 61.2 ns for a cache hit.
[Verification](https://lipen.github.io/mathwright/docs/how-to/verify-rendering/) · [Determinism and performance](https://lipen.github.io/mathwright/docs/explanation/determinism-and-performance/) · [Benchmark baselines](https://github.com/Lipen/mathwright/blob/master/crates/mathwright-core/benches/baselines.md)

## Boundaries

> **Design boundary:** Mathwright lays out one formula at a time.
> Line breaking, paragraph layout and document classes stay with the host.

- TeX, Typst math, MathML Core, UnicodeMath, OMML and AST JSON share limits, diagnostics and source spans.
- Typst math `typst-math-subset/3` and UnicodeMath `unicodemath-subset/2` include `≔`, `≕` and `∷`.
- Unsupported syntax returns a stable error code and byte offset.
- TeX macros, `.sty` loading, TikZ, document classes and arbitrary code execution are out of scope.
- SVG and PDF outputs are path-only, so selectable text, embedded fonts and tagged PDF structure are out of scope today.

[Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/) · [Errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/)

## Docs and checks

Docs follow Diátaxis and cover tutorials, guides, reference and explanation.

| I need to... | Start here |
|---|---|
| Try formulas in the browser | [Playground](https://lipen.github.io/mathwright/playground/) |
| Render the first formula | [First formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/) |
| Use the CLI or agent API | [CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) · [Agent surface](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) |
| Embed in a host | [Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) · [C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) · [JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) · [Node.js](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) |
| Check supported syntax | [Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/) · [TeX subset](https://lipen.github.io/mathwright/docs/reference/tex-subset/) · [Typst math](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) |
| Understand internals | [Architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/) · [Extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/) · [Comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/) |

Local checks:

```sh
just check-all
just docs-check
```

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [font licenses](fonts/PROVENANCE.md)
