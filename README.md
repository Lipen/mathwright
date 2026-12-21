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
Six input formats -> canonical Math IR -> OpenType `MATH` layout -> one `Scene` -> SVG, PDF, PNG, Canvas and accessible MathML.

## Why Mathwright

<table>
<tr>
<td width="50%" valign="top">
<strong>Deterministic output</strong><br>
Same input, options, font bytes and layout version give byte-identical Scene and PDF output.
</td>
<td width="50%" valign="top">
<strong>One layout, every target</strong><br>
SVG, PDF, PNG and Canvas render the same Scene in <code>em</code> units.
MathML is serialized from Math IR.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>OpenType MATH, explicit fonts</strong><br>
Metrics, variants and assemblies come from the registered font with no system fallback.
</td>
<td width="50%" valign="top">
<strong>Errors and limits</strong><br>
Unsupported syntax returns a stable code and byte offset.
Resource limits are explicit on every host.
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
mathwright render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg out.svg
mathwright render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' --display --pdf out.pdf
mathwright render 'binom(a, b)' --format typst-math --display --svg binom.svg
mathwright parse '\frac{a+b}{c}' --json
```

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

[Playground](https://lipen.github.io/mathwright/playground/) runs in the browser without installation and exposes live source, preview, IR, metrics and exports.

## Gallery

Rendered from TeX with bundled Latin Modern Math.
Sources are under each formula.

<table>
<tr>
<td align="center" width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared" width="85%">
</picture>
<br><sub><code>\frac{a+b}{c} = \sqrt{x^2 + y^2}</code></sub>
</td>
<td align="center" width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Rendered formula: binomial coefficient n choose k equals n factorial over k factorial times n minus k factorial" width="85%">
</picture>
<br><sub><code>\binom{n}{k} = \frac{n!}{k!(n-k)!}</code></sub>
</td>
</tr>
<tr>
<td align="center" width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses" width="55%">
</picture>
<br><sub><code>\begin{pmatrix} a &amp; b \\ c &amp; d \end{pmatrix}</code></sub>
</td>
<td align="center" width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2" width="85%">
</picture>
<br><sub><code>\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}</code></sub>
</td>
</tr>
<tr>
<td align="center" width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1" width="85%">
</picture>
<br><sub><code>\lim_{x \to 0} \frac{\sin x}{x} = 1</code></sub>
</td>
<td align="center" width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v" width="85%">
</picture>
<br><sub><code>\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}</code></sub>
</td>
</tr>
</table>

More specimens and runnable commands: [Examples](https://lipen.github.io/mathwright/docs/examples/).

## Embed

The snippet below uses the Rust facade.
C ABI, JVM, Swift, Android, OpenHarmony, Node.js, browser WASM and MCP wrap the same engine.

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
<td><code>mathwright</code> facade and workspace crates</td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/">Embed in Rust</a></td>
</tr>
<tr>
<td>CLI and WASI</td>
<td><code>mathwright</code></td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/use-the-cli/">CLI</a></td>
</tr>
<tr>
<td>Node.js and browser</td>
<td><code>@mathwright/core</code>, <code>@mathwright/wasm</code></td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/">Web</a></td>
</tr>
<tr>
<td>JVM</td>
<td>Java 22+ FFM host</td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/">JVM</a></td>
</tr>
<tr>
<td>C ABI and Swift</td>
<td><code>include/mathwright.h</code>, Swift package</td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/">C ABI</a> · <a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/">Apple</a></td>
</tr>
<tr>
<td>Android and OpenHarmony</td>
<td>JNI AAR, N-API HAR</td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-android/">Android</a> · <a href="https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/">OpenHarmony</a></td>
</tr>
<tr>
<td>Desktop and agents</td>
<td><code>mathwright-viewer</code>, <code>mathwright-mcp</code></td>
<td><a href="https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/">Viewer</a> · <a href="https://lipen.github.io/mathwright/docs/reference/agent-surface/">MCP</a></td>
</tr>
</table>

## Extensions

TeX is one frontend.
The default TeX profile is a curated `amsmath`/`mathtools` battery, and `TexExtensions::STRICT` keeps the base subset.
Not a LaTeX parity project: rare package commands stay unsupported.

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

## Boundaries

What the engine guarantees and what stays outside its scope.

- One formula at a time: line breaking and paragraph layout stay with the host.
- TeX, Typst math, MathML Core, UnicodeMath, OMML and AST JSON share limits, diagnostics and source spans.
- Typst math `typst-math-subset/3` and UnicodeMath `unicodemath-subset/2` include `≔`, `≕` and `∷`.
- Unsupported syntax returns a stable error code and byte offset.
- TeX macros, `.sty` loading, TikZ, document classes and arbitrary code execution are out of scope.

[Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/) · [Errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/)

## Docs and checks

Docs follow Diátaxis and cover tutorials, guides, reference and explanation.

[English](https://lipen.github.io/mathwright/docs/) · [Русский](https://lipen.github.io/mathwright/ru/docs/) · [Architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/)

```sh
just check-all
just docs-check
```

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [font licenses](fonts/PROVENANCE.md)
