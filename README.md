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
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.88-orange" alt="Minimum supported Rust version 1.88"></a>
</p>

<p>
  <a href="https://lipen.github.io/mathwright/docs/">Documentation</a> · <a href="https://lipen.github.io/mathwright/playground/">Playground</a> · <a href="https://lipen.github.io/mathwright/docs/explanation/extensions/">Extensions</a> · <a href="https://lipen.github.io/mathwright/docs/explanation/comparison/">Comparison</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

Mathwright is a deterministic math typesetting engine written in Rust.
It turns TeX, Typst math, MathML Core, UnicodeMath, OMML and AST JSON into one canonical Math IR, lays formulas out with OpenType `MATH` tables from the font you provide, and renders the result as SVG, PDF, PNG, Canvas commands or MathML Core.
Every host gets the same layout, the same structured errors and byte-identical output.

<p align="center">
<a href="#why-mathwright">Why</a> · <a href="#pipeline">Pipeline</a> · <a href="#quick-start">Quick start</a> · <a href="#playground">Playground</a> · <a href="#gallery">Gallery</a> · <a href="#embed">Embed</a> · <a href="#input-formats">Input formats</a> · <a href="#comparison">Comparison</a> · <a href="#scope">Scope</a> · <a href="#documentation">Documentation</a>
</p>

## Why Mathwright?

<table>
<tr>
<td width="50%" valign="top">
<strong>Typeset like a publisher</strong><br>
Metrics, variants and stretchy assemblies come from OpenType <code>MATH</code> tables in the font you register, with no CSS approximation and no system fallback.
</td>
<td width="50%" valign="top">
<strong>Deterministic by design</strong><br>
Same input, options, font bytes and layout version produce byte-identical <code>Scene</code> and PDF files on every platform, ready for caching and regression tests.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>One engine, every target</strong><br>
SVG, PDF, PNG and Canvas paint the same Scene in <code>em</code> units, and MathML Core is exported from Math IR for accessibility and search.
</td>
<td width="50%" valign="top">
<strong>Runs where your app runs</strong><br>
A compiled Rust core powers the CLI, Rust, C and C++, JVM, Swift, Android, OpenHarmony, Node.js, browser WASM and MCP hosts with explicit limits and structured errors.
</td>
</tr>
</table>

## Pipeline

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/pipeline-light.svg">
  <img src="website/assets/readme/pipeline-light.svg" alt="Mathwright pipeline from input formats through frontend adapters and Math IR to OpenType MATH layout, Scene, SVG, PDF, PNG, Canvas and MathML Core." width="820">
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
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/formula-light.svg">
  <img src="website/assets/readme/formula-light.svg" alt="Rendered output of the first command: sum of i squared from 1 to n equals n times n plus 1 times 2n plus 1 over 6" width="360">
</picture>
</div>

Output of the first command, rendered with the bundled Latin Modern Math.

- Inputs: `--format mathml`, `unicodemath`, `omml`, `ast-json`
- Fonts: `--font fonts/STIXTwoMath-Regular.otf`
- Preamble macros: `--preamble preamble.tex` with `\newcommand`, `\def` and `\DeclareMathOperator`, and engine-scoped `setPreamble` in every host API
- Guides: [CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) and [agent surface](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/)

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/playground/">
  <img src="website/assets/readme/playground.png" alt="Mathwright Playground rendering a formula with source, SVG, PNG, PDF, MathML, IR and Scene panels." width="760">
</a>
</div>

[Open the Playground](https://lipen.github.io/mathwright/playground/) in the browser.
It runs the same WASM engine without installation.

- Syntax-highlighted live editor for TeX, Typst math, MathML, UnicodeMath, OMML and AST JSON.
- Inspect Math IR, Scene, metrics, errors and Canvas commands.
- Export SVG, PNG, PDF and MathML.

## Gallery

Rendered from TeX with bundled Latin Modern Math.
Click any render to open it in [Playground](https://lipen.github.io/mathwright/playground/).

| Render | TeX source |
|---|---|
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cfrac%7Ba%2Bb%7D%7Bc%7D%20%3D%20%5Csqrt%7Bx%5E2%20%2B%20y%5E2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/fraction-root-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/fraction-root-light.svg"><img src="website/assets/readme/fraction-root-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared" width="220"></picture></a> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cbinom%7Bn%7D%7Bk%7D%20%3D%20%5Cfrac%7Bn!%7D%7Bk!(n-k)!%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/binomial-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/binomial-light.svg"><img src="website/assets/readme/binomial-light.svg" alt="Rendered formula: binomial coefficient n choose k equals n factorial over k factorial times n minus k factorial" width="220"></picture></a> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cbegin%7Bpmatrix%7D%20a%20%26%20b%20%5C%5C%20c%20%26%20d%20%5Cend%7Bpmatrix%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/matrix-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/matrix-light.svg"><img src="website/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses" width="150"></picture></a> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cint_0%5E%5Cinfty%20e%5E%7B-x%5E2%7D%5C%2Cdx%20%3D%20%5Cfrac%7B%5Csqrt%7B%5Cpi%7D%7D%7B2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/integral-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/integral-light.svg"><img src="website/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2" width="220"></picture></a> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Clim_%7Bx%20%5Cto%200%7D%20%5Cfrac%7B%5Csin%20x%7D%7Bx%7D%20%3D%201"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/limit-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/limit-light.svg"><img src="website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1" width="220"></picture></a> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <a href="https://lipen.github.io/mathwright/playground/?format=tex&amp;source=%5Cmathbb%7BR%7D%5En%20%5Cto%20%5Cmathbb%7BC%7D%2C%20%5Cquad%20%5Cwidehat%7Bf%7D%20%3D%20%5Cvec%7Bv%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/styles-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/styles-light.svg"><img src="website/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v" width="220"></picture></a> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

More live examples and runnable commands: [Examples](https://lipen.github.io/mathwright/examples/) and [code examples](https://lipen.github.io/mathwright/docs/examples/).

## Embed

The Rust facade exposes the engine directly.
Every other host wraps the same engine with the same errors and limits:
Custom input formats and render backends can be linked as compile-time Rust plugins through `NamedFrontend` and `RenderBackend`.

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

```toml
[dependencies]
mathwright = { version = "0.6", features = ["svg", "pdf", "raster"] }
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

The `svg` and `pdf` features are enabled by default, and `raster` adds PNG and RGBA output.
Install the JavaScript packages with `npm install @mathwright/core` for Node.js or `npm install @mathwright/wasm` for browsers.
The `@mathwright/wasm/element` subpath adds a declarative `<mathwright-formula>` custom element for plain HTML and framework-agnostic pages.
The element accepts a request-scoped `preamble` attribute for bounded TeX macros. The `@mathwright/wasm/ssr` subpath renders SVG and declarative shadow DOM markup in Node, and the browser element hydrates it without an initial WASM request.
Prebuilt C and C++ shared-library archives are published on GitHub Releases for Linux x64/arm64, Windows x64, macOS x64/arm64 and OpenHarmony arm64/x64.
GitHub Releases also include the Android AAR, the Apple Swift XCFramework package zip and the OpenHarmony HAR.

## Input formats

| Format | What is supported? |
|---|---|
| TeX | Practical math-mode subset covering fractions, roots, scripts, matrices, integrals, limits, accents, stretchy delimiters, `\text{}`, colors, cancel and framing |
| Typst math | Fractions, roots, superscripts and subscripts, matrices, cases, accents, cancel, text and styles |
| MathML Core | Presentation MathML subset for interchange and accessible semantics |
| UnicodeMath | Compact Unicode math notation and ASCII-compatible subset |
| OMML | Word and Office formula XML fragments |
| AST JSON | Versioned programmatic envelope around canonical Math IR |

All frontends share diagnostics, source spans, resource limits and the same Math IR.

[Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/) · [TeX](https://lipen.github.io/mathwright/docs/reference/tex-subset/) · [Typst math](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) · [Extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/)

## Comparison

| Tool | Where it shines | **Mathwright** |
|---|---|---|
| **MathJax** | Rich browser and Node.js DOM typesetting with broad TeX and MathML coverage | **Mathwright** moves the engine out of the DOM, with compiled Rust layout, deterministic scenes and native or PDF output |
| **KaTeX** | Fast, lightweight TeX for web pages | **Mathwright** pairs font-accurate OpenType MATH geometry with one Scene for web, native, PDF and PNG |
| **Typst** | Full document compiler with modern math syntax | **Mathwright** is the focused formula kernel you embed in your own app, with six input formats and a deterministic Scene |
| **LaTeX / TeX** | Full documents, unrestricted macros and packages | **Mathwright** gives you a practical formula subset with bounded TeX preamble macros, structured errors and predictable output instead of a full toolchain |
| **MathML Core** | Semantic math in browsers, with layout left to the browser | **Mathwright** reads and writes MathML while computing geometry itself in a deterministic Scene |
| **MathLive** | Interactive formula editor UI | **Mathwright** is the headless layout and rendering engine you can put behind it |

**MathJax** remains the strongest choice for rich DOM pages.
**Mathwright** is built for deterministic formula pipelines and predictable embedding outside the browser.

[Detailed comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/)

## Scope

Mathwright lays out one formula at a time.
Line breaking, paragraph layout, equation numbering and document classes stay with the host.

- SVG and PDF outputs are path-only by default, with no embedded fonts or tagged PDF structure; opt-in `--pdf-text` adds a Type3 text layer with ToUnicode and ActualText for PDF extraction.
- MathML Core is serialized from Math IR for accessibility and semantic search.
- Deterministic TeX and UnicodeMath text export supports copy-as-TeX, diffs and agent workflows with explicit loss entries for approximated syntax.
- Text font fallback chains shape `\text{}` per cluster while math glyphs remain strict.
- Inline `measurements/1` exposes baseline and ink bounds in `em` for host layout.
- Draw commands support `px` and `em` units plus resolved and theme-aware paint for scalable, recolourable UI rendering.
- Unsupported syntax returns a stable error code and byte offset.
- Resource limits are explicit on every host with `default` and `untrusted` profiles plus request-scoped overrides.
- Arbitrary TeX programming, package loading, TikZ and code execution are out of scope; bounded preamble macros are supported separately from formulas.

[Errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/)

## Documentation

Docs follow Diátaxis and cover tutorials, guides, reference and explanation.

| What do you need? | Start here |
|---|---|
| Try formulas in the browser | [Playground](https://lipen.github.io/mathwright/playground/) |
| Render the first formula | [First formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/) |
| Use the CLI or agent API | [CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) · [Agent surface](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) |
| Embed in a host | [Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) · [C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) · [C++](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/) · [JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) · [Node.js](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) · [Web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) |
| Check supported syntax | [Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/) · [TeX](https://lipen.github.io/mathwright/docs/reference/tex-subset/) · [Typst math](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) |
| Compare approaches | [Comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/) |
| Verify output and determinism | [Verify rendering](https://lipen.github.io/mathwright/docs/how-to/verify-rendering/) · [Determinism and performance](https://lipen.github.io/mathwright/docs/explanation/determinism-and-performance/) |
| Understand internals | [Architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/) · [Extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/) |

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [font licenses](fonts/PROVENANCE.md)
