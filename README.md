<div align="center">

<a href="https://lipen.github.io/mathwright/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/hero-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/hero-light.png">
    <img src="website/assets/readme/hero-light.png" alt="Mathwright banner: Typeset once, render anywhere, with a rendered Gaussian integral" width="860">
  </picture>
</a>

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
  <a href="https://lipen.github.io/mathwright/demos/">Live demos</a><br>
  <a href="https://lipen.github.io/mathwright/docs/examples/">Code examples</a> ·
  <a href="https://lipen.github.io/mathwright/docs/reference/agent-surface/">Agent API</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

**Mathwright** is a deterministic math layout and interchange runtime written in Rust.
It parses TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML and AST JSON into one canonical Math IR, lays formulas out from the OpenType `MATH` tables in the font you provide, and renders SVG, PDF, PNG, RGBA and Canvas draw commands from one Scene.
The same Math IR exports MathML Core, TeX, UnicodeMath, OMML and a neutral `speech/1` plan.
The engine needs no browser, LaTeX installation, system fonts or platform font metrics.
The same formula, font bytes, options and layout version produce byte-identical output on Linux, macOS, Windows, Android, iOS, OpenHarmony and WebAssembly.

## Quick start

The `mathwright` CLI requires Rust 1.88 or newer and bundles Latin Modern Math.
For a zero-install tour, open the [Playground](https://lipen.github.io/mathwright/playground/) or pick one of the [live demos](https://lipen.github.io/mathwright/demos/).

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

The first command renders the formula above with the bundled Latin Modern Math, and the last exports a native Office Math fragment.
Use `--format` for `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml` or `ast-json`, `--font` for another OpenType MATH font and `--preamble` for bounded TeX macros.
The [CLI guide](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) covers JSON, agent output and verification commands.

## Features

- **Font-driven layout:** Mathwright reads axis height, rule thickness, script scaling, delimiter variants and stretchy assembly from OpenType `MATH` data, never falls back to system fonts for math, reports missing math glyphs as typed errors and shapes `\text{}` across an ordered fallback chain.
- **One Scene, many outputs:** layout stays in `em` units and feeds SVG, PDF, PNG and RGBA raster, Canvas draw commands and MathML Core, while TeX, UnicodeMath, OMML and `speech/1` export from the same Math IR with explicit losses.
- **Document integration:** `<mathwright-formula>` streams unfinished TeX and Typst math, exposes deterministic `measurements/1` and source regions, offers a selectable TeX layer and hydrates server-rendered declarative shadow DOM from `@mathwright/wasm/ssr`.
- **Deterministic and bounded:** one-thread `f64` layout gives byte-identical Scenes, the cache key covers font, preamble, limits and layout version, named `default` and `untrusted` limits profiles bound untrusted input, and every host reports structured diagnostics with source spans and `capabilities/1`.
- **Extensible:** custom `NamedFrontend` and `RenderBackend` plugins, engine-scoped or request-scoped TeX preambles, opt-in display wrapping, and breakable `inline-fragments/1` with explicit `\nobreak` and `\allowbreak` controls.

## Platforms

- **Rust and tools:** the `mathwright` facade and modular workspace crates, `mathwright-cli` with bundled Latin Modern Math, `mathwright-viewer` and `mathwright-mcp`.
- **Native hosts:** C ABI and header-only C++17 libraries with CMake and pkg-config packages, a Java 22+ JVM library for Java and Kotlin, an Apple Swift package, Android base and Compose AARs with `MathBlock`, `MathText` and `MathEditor`, and an OpenHarmony HAR for ArkTS.
- **Web and Node.js:** `@mathwright/wasm` with full, `/slim`, `<mathwright-formula>` and Node SSR entries, plus `@mathwright/core` with the `mathwright` bridge for Node.js.
- See [Choose a package](https://lipen.github.io/mathwright/docs/reference/packages/) for every artifact, platform and release archive.

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/playground/">
  <img src="website/assets/readme/playground.png" alt="Mathwright Playground rendering a formula with source, SVG, PNG, PDF, MathML, IR and Scene panels." width="760">
</a>
</div>

[Open the Playground](https://lipen.github.io/mathwright/playground/) to run the WASM engine without installing anything and inspect Math IR, Scene, metrics, warnings and Canvas commands.
The [live demos](https://lipen.github.io/mathwright/demos/) cover SSR hydration, streaming, selection, source sync, MathML comparison, format interchange, display wrapping and breakable inline fragments.

## Embed

The Rust facade gives direct access to the engine, and every other host wraps the same core.

```toml
[dependencies]
mathwright = { version = "0.13", features = ["svg", "pdf", "raster"] }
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

`svg` and `pdf` are enabled by default, `raster` adds PNG and RGBA output, and `speech` adds the `speech/1` plan and basic English renderer.
For JavaScript, install `@mathwright/core` for Node.js or `@mathwright/wasm` for the browser.

```html
<script type="module">
  import "@mathwright/wasm/element";
</script>

<mathwright-formula display selectable source="\int_0^1 x^2\,dx"></mathwright-formula>
```

The element bundles Latin Modern Math and supports streaming, selection, source sync, request-scoped preambles and `measurements/1`.
See [packages](https://lipen.github.io/mathwright/docs/reference/packages/), [web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) and [Markdown and MDX](https://lipen.github.io/mathwright/docs/how-to/markdown-and-mdx/) for host APIs, SSR and framework integration.

## Outputs

| Output | What it provides |
|---|---|
| SVG | Vector glyph paths in `currentColor` or resolved colors through `ColorMode::Resolved` |
| PDF | Deterministic single-page vector output, path-only by default, with an opt-in Type3 text layer and `ToUnicode` |
| PNG / RGBA | Straight sRGB RGBA8 output with optional premultiplied alpha |
| Draw commands | `draw-commands/1` for Canvas and Path2D with `px` or `em` units, viewport and culling |
| MathML Core | Presentation MathML serialized from Math IR for accessibility and semantic search |
| Speech plan | Neutral `speech/1` tree from Math IR with an optional basic English renderer |
| Text export | Deterministic TeX, UnicodeMath or OMML with explicit loss entries |
| Inline fragments | `inline-fragments/1` paths, metrics, gaps and break priorities for host paragraph layout |

Mathwright lays out one formula at a time.
Opt-in `wrap-width` with `display` breaks a root display row at top-level relations, binary operators and explicit spaces, while `wrap-align` selects centered or left-aligned lines.
Paragraph composition, equation numbering and document classes stay in the host.
See [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/), the [PDF guide](https://lipen.github.io/mathwright/docs/how-to/export-pdf/) and [errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/).

## Input formats

| Format | Version | Highlights |
|---|---|---|
| TeX | `tex/1` | Fractions, roots, scripts, matrices, integrals, limits, accents, stretchy delimiters, `\text{}`, colors, cancel, framing and bounded preamble macros |
| Typst math | `typst-math/1` | Fractions, roots, scripts, matrices, cases, accents, cancel, text and styles |
| MathML Core | `mathml/1` | Presentation MathML subset with loss-aware import and export |
| UnicodeMath | `unicodemath/1` | Compact notation with Unicode math symbols and ASCII-compatible aliases |
| AsciiMath | `asciimath/1` | MathJax and ASCIIMathML core subset with fractions, roots, scripts, matrices, accents and commands |
| OMML | `omml/1` | Standalone Word and Office `oMath` and `oMathPara` XML fragments |
| AST JSON | `ast-json/1` | Strict versioned envelope around canonical Math IR nodes for programmatic inputs |

AsciiMath is explicit-only and is never selected by `auto`.
[Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/) · [TeX subset](https://lipen.github.io/mathwright/docs/reference/tex-subset/) · [Typst math subset](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/)

## Agents and automation

The CLI and Rust API expose the same operations, and every `--json` command returns one `agent-response/1` envelope with `ok`, `result`, `diagnostics`, `artifacts` and engine identity.
`capabilities/1` reports public schemas, inputs, outputs, active limits, `default` and `untrusted` profiles, thread model and determinism for the current host.
The `mathwright-mcp` stdio server wraps the same operations, confines path arguments to `MATHWRIGHT_MCP_ROOT` and defaults to the `untrusted` limits profile.
For a compact documentation map for models, see [`llms.txt`](https://lipen.github.io/mathwright/llms.txt).

## Documentation

- [Documentation](https://lipen.github.io/mathwright/docs/), [first formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/), [CLI reference](https://lipen.github.io/mathwright/docs/reference/cli/), [code examples](https://lipen.github.io/mathwright/docs/examples/) and [agent surface](https://lipen.github.io/mathwright/docs/reference/agent-surface/).
- Embed guides for [Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/), [C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/), [C++](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/), [JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/), [Apple](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/), [Android](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/), [OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/), [web and Node.js](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/), [web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) and [desktop viewer](https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/).
- [Architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/), [determinism and performance](https://lipen.github.io/mathwright/docs/explanation/determinism-and-performance/), [extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/), [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/) and [comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/).
- [MathML for accessibility](https://lipen.github.io/mathwright/docs/how-to/use-mathml-for-accessibility-and-learning-platforms/) and [use from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/).

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [Font licenses](fonts/PROVENANCE.md) · [Contributing](https://github.com/Lipen/mathwright/blob/master/CONTRIBUTING.md)

<p align="center"><a href="README.ru.md">Читать по-русски →</a></p>
