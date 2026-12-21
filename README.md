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

Mathwright turns math notation into geometry.
It lowers TeX, Typst math, MathML Core, UnicodeMath, OMML or AST JSON into one canonical Math IR, lays formulas out with OpenType `MATH`, and emits a deterministic `Scene` for SVG, PDF, PNG and Canvas plus accessible MathML Core from the same IR.

## Why Mathwright

<table>
<tr>
<td width="50%" valign="top">
<strong>Deterministic by construction</strong><br>
Same input, options, font bytes and layout version give byte-identical Scene and PDF output.
Source spans, structured diagnostics, explicit limits and golden tests make the result reproducible.
</td>
<td width="50%" valign="top">
<strong>One layout, every target</strong><br>
SVG, PDF, PNG and Canvas render the same Scene in <code>em</code> units.
MathML Core is serialized from canonical Math IR rather than reconstructed from pixels or a DOM.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>Fonts are yours</strong><br>
OpenType <code>MATH</code> constants, glyph variants, assemblies and metrics come from the font you register.
There is no system fallback for math glyphs and no browser CSS metrics in the layout.
</td>
<td width="50%" valign="top">
<strong>Errors, not broken formulas</strong><br>
Unsupported syntax returns a stable code and byte offset.
Macros, TikZ and document generation are intentionally outside the formula engine instead of being half-supported.
</td>
</tr>
</table>

## One pipeline

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/pipeline-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/pipeline-light.svg" alt="Mathwright pipeline from six input formats through frontend adapters and Math IR to OpenType MATH layout, Scene, SVG, PDF, PNG, Canvas and MathML Core." width="820">
</picture>
</div>

Input syntax stops at the frontend boundary.
Everything after Math IR is format-neutral, so every host runs the same layout rules and the same error contract.

## Quick start

Requires Rust 1.88 or newer.
The CLI embeds Latin Modern Math, so the first render needs no external font.

```sh
cargo install mathwright-cli --locked
mathwright render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg out.svg
mathwright render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' --display --pdf out.pdf
mathwright render 'binom(a, b)' --format typst-math --display --svg binom.svg
mathwright parse '\frac{a+b}{c}' --json
```

Use `--format mathml`, `--format unicodemath`, `--format omml` or `--format ast-json` for other inputs.
Add `--font fonts/STIXTwoMath-Regular.otf` to switch math fonts.
JSON commands return the `agent-response/1` envelope with artifacts, SHA-256 hashes and diagnostics.
See [Use the CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) and [Use from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) for the complete command surface.

## Try it in the browser

<div align="center">
<a href="https://lipen.github.io/mathwright/playground/">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/playground.png">
  <img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Mathwright Playground rendering a formula and exposing source, SVG, PNG, PDF, MathML, IR and Scene tools." width="760">
</picture>
</a>
</div>

The [Playground](https://lipen.github.io/mathwright/playground/) runs the same WASM engine as the docs and shows source, rendered SVG, PNG, PDF, MathML, AST JSON, parsed IR and layout details side by side.

## Gallery

Every formula below is rendered by Mathwright from TeX with the bundled Latin Modern Math font.

<table>
<tr>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared" width="100%">
</picture>
</td>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Rendered formula: binomial coefficient n choose k equals n factorial over k factorial times n minus k factorial" width="100%">
</picture>
</td>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses" width="70%">
</picture>
</td>
</tr>
<tr>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2" width="100%">
</picture>
</td>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1" width="100%">
</picture>
</td>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v" width="100%">
</picture>
</td>
</tr>
</table>

The [Examples](https://lipen.github.io/mathwright/docs/examples/) page lists more rendered specimens and runnable commands across the input formats.

## Embed in your stack

The `mathwright` facade re-exports the input adapters, font provider, layout engine, Scene types and enabled renderers.
Add it with `cargo add mathwright --features raster` or use the facade directly.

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

<table>
<tr>
<th align="left">Surface</th>
<th align="left">Entry point</th>
<th align="left">Guide</th>
</tr>
<tr>
<td>Rust</td>
<td><code>mathwright</code>, <code>mathwright-core</code>, <code>mathwright-font</code>, <code>mathwright-scene</code></td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/">Embed in Rust</a></td>
</tr>
<tr>
<td>CLI and WASI</td>
<td><code>mathwright</code> binary from <code>mathwright-cli</code></td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/use-the-cli/">Use the CLI</a></td>
</tr>
<tr>
<td>Node.js</td>
<td><code>@mathwright/core</code>, <code>mathwright</code>, Node WASM</td>
<td><a href="https://lipen.github.io/mathwright/docs/examples/">Examples</a></td>
</tr>
<tr>
<td>Browser WASM</td>
<td><code>@mathwright/wasm</code>, <a href="https://lipen.github.io/mathwright/playground/">Playground</a></td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/">Render on the web</a></td>
</tr>
<tr>
<td>JVM</td>
<td>Java 22+ FFM host in <code>java/</code> for Java and Kotlin</td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/">Embed in JVM</a></td>
</tr>
<tr>
<td>C ABI and Swift</td>
<td><code>include/mathwright.h</code>, <code>libmathwright_ffi</code>, Swift package</td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/">C ABI</a> · <a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/">Apple</a></td>
</tr>
<tr>
<td>Android and OpenHarmony</td>
<td>JNI AAR and <code>mathwright-ohos</code> N-API HAR</td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-android/">Android</a> · <a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/">OpenHarmony</a></td>
</tr>
<tr>
<td>Desktop and agents</td>
<td><code>mathwright-viewer</code>, <code>mathwright-agent</code>, <code>mathwright-mcp</code></td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/">Viewer</a> · <a href="https://lipen.github.io/mathwright/docs/reference/agent-surface/">Agent surface</a></td>
</tr>
</table>

## Extensions, not TeX parity

TeX is one frontend, not the definition of the engine.
The default TeX profile is a curated Mathwright battery with selected `amsmath` and `mathtools` notation, while `TexExtensions::STRICT` keeps only the base subset.
The internal extension registry describes symbols, templates and layout targets once and binds them to multiple syntaxes.

| Core symbol | TeX | UnicodeMath | Typst math |
|---|---|---|---|
| `≔` | `\coloneqq` | `≔` | `≔` |
| `≕` | `\eqqcolon` | `≕` | `≕` |
| `∷` | `\dblcolon` | `∷` | `∷` |

Mathwright can omit rare package commands, change defaults or add its own layout and semantic primitives when that serves modern usage better.
See [Extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/) for the layered architecture, inline WASM playground and package adapter roadmap.

## How it compares

| Project | Main role | Strengths | Tradeoffs |
|---|---|---|---|
| MathJax | Browser and Node.js DOM-oriented math typesetting | Broad TeX, MathML and AsciiMath coverage, CHTML and SVG output, speech and Explorer ecosystem | Browser and DOM-adapter based rendering and metrics, much larger JS runtime, deterministic device-independent geometry is not an engine contract |
| KaTeX | Synchronous JavaScript TeX renderer | Very fast web rendering, small API, HTML/CSS and MathML output | Browser CSS and font driven layout, TeX subset, no native hosts or Scene, PDF and PNG pipeline |
| Typst | Rust document compiler with math mode | Modern syntax, integrated document PDF and SVG output | Document compiler rather than a multi-input formula IR and Scene library |
| LaTeX / TeX | Full document typesetting and macro ecosystem | Broadest package and macro coverage, high typographic fidelity | Full document toolchain, not a lightweight embeddable formula kernel, Mathwright is not full LaTeX |
| MathML Core | Web semantic math markup and browser rendering | Standard semantics, accessibility hooks, native browser styling | Browser-dependent layout and fonts, no deterministic cross-platform Scene, PDF or PNG API |
| MathLive | Interactive web math editor | Visual editing, virtual keyboard, LaTeX and MathML input | Editor UI rather than a layout or rendering backend |

MathJax and KaTeX are stronger for rich DOM-based browser pages, Typst and LaTeX for whole-document authoring, and MathLive for interactive input.
Mathwright targets hosts that need a deterministic formula engine embedded in Rust, native, mobile, C, Node.js, WASM, CLI or PDF pipelines.
See [How Mathwright compares](https://lipen.github.io/mathwright/docs/explanation/comparison/) for the detailed tradeoffs.

## Strictness and boundaries

- **One formula at a time:** Line breaking, paragraph composition and document numbering belong to the host and use `measure` or `layout` metrics.
- **Six input formats:** TeX, Typst math, MathML Core, UnicodeMath, OMML and AST JSON share limits, diagnostics and source spans.
- **Practical subsets:** The TeX profile includes framed backgrounds, cancel variants, delimiters and selected math-package commands.
- **Versioned Typst and UnicodeMath subsets:** Typst math is `typst-math-subset/3` and UnicodeMath is `unicodemath-subset/2`, including shared relation symbols `≔`, `≕` and `∷`.
- **Structured errors:** Unsupported commands and constructs return a stable code, byte offset and diagnostic details instead of a silently broken formula.
- **Explicit limits:** Input bytes, recursion depth, node count, source-map entries, grid size and output size are bounded on every host.
- **Out of scope by design:** Full TeX macros, `.sty` loading, TikZ, document classes and arbitrary code execution are not part of the engine.

See [Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/), the [TeX subset](https://lipen.github.io/mathwright/docs/reference/tex-subset/), the [Typst math subset](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) and [Errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/) for the exact rules and error codes.

## Documentation and checks

Full documentation lives at [lipen.github.io/mathwright/docs/](https://lipen.github.io/mathwright/docs/) in English and at [lipen.github.io/mathwright/ru/docs/](https://lipen.github.io/mathwright/ru/docs/) in Russian.
Start with [Your first formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/), [Use the CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) or [Architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/).

```sh
just check-all
just docs-check
just docs-serve
```

Run `just ci` to trigger CI on `master` and watch the run through the GitHub CLI.

<details>
<summary><strong>Workspace layout</strong></summary>

| Area | Crates |
|---|---|
| Core | `mathwright-ir`, `mathwright-input`, `mathwright-font`, `mathwright-model`, `mathwright-core`, `mathwright-scene`, `mathwright-render` |
| Render backends | `mathwright-svg`, `mathwright-pdf`, `mathwright-raster` |
| Hosts and tools | `mathwright`, `mathwright-agent`, `mathwright-ffi`, `mathwright-wasm`, `mathwright-node`, `mathwright-ohos`, `mathwright-cli`, `mathwright-mcp`, `mathwright-viewer` |
| Font tooling | `mathwright-fontgen` |

</details>

## Status and license

Current release is `0.4.0`.
See [CHANGELOG.md](CHANGELOG.md) for landed changes and [architecture notes](https://lipen.github.io/mathwright/docs/explanation/architecture/) for design details.
Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
Bundled fonts keep their own licenses, see [fonts/PROVENANCE.md](fonts/PROVENANCE.md).
