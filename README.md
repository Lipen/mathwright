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
  <a href="CHANGELOG.md">Changelog</a><br>
  English | <a href="README.ru.md">Русский</a>
</p>

</div>

**Mathwright** turns math markup into deterministic layout and output.
It parses TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML and AST JSON into one canonical Math IR, lays formulas out from OpenType `MATH` tables, and renders or exports from one Scene.
The engine has no browser, LaTeX or system-font dependency.

## Quick start

Requires Rust 1.88 or newer. The CLI bundles Latin Modern Math.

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

`--format` selects `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml` or `ast-json`.
`--font` loads another OpenType MATH font and `--preamble` accepts bounded TeX macros.
More in the [CLI guide](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/).

## Why Mathwright

- **Font-driven layout:** OpenType `MATH` controls metrics, scripts, fractions, radicals and stretchy delimiters, with no system fallback for math glyphs.
- **One Scene, every target:** the same `em` geometry drives SVG, PDF, PNG/RGBA, Canvas draw commands and MathML Core.
- **Deterministic:** the same formula, font bytes, options and layout version produce byte-identical output on Linux, macOS, Windows, Android, iOS, OpenHarmony and WebAssembly.
- **Safe for untrusted input:** `default` and `untrusted` limits profiles, source spans, structured diagnostics and per-host `capabilities/1`.
- **Document-ready:** streaming and SSR hydration in `<mathwright-formula>`, selectable TeX, source regions, display wrapping, preambles and breakable inline fragments.
- **Extensible:** `NamedFrontend` and `RenderBackend` plugins, with one shared core behind every host.

## Platforms

| Surface | Packages and artifacts |
|---|---|
| Rust | `mathwright` facade, workspace crates, `mathwright-cli`, `mathwright-viewer` |
| C and C++ | C ABI library, `mathwright.h`, C++17 wrapper, CMake and pkg-config packages on [GitHub Releases](https://github.com/Lipen/mathwright/releases) |
| JVM and Apple | Java 22+ JVM library for Java and Kotlin, Swift package for macOS 12+ and iOS 15+ |
| Mobile | Android AARs with Java/Kotlin and Compose `MathBlock`, `MathText`, `MathEditor`, plus OpenHarmony HAR for ArkTS |
| Web | `@mathwright/wasm` with full, `/slim`, `<mathwright-formula>` and Node SSR entries |
| Node.js | `@mathwright/core` native addon with the `mathwright` bridge package |
| Agents | `mathwright-mcp` stdio server and CLI `--json` envelopes |

See [Choose a package](https://lipen.github.io/mathwright/docs/reference/packages/) for every artifact and platform.

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/playground/">
  <img src="website/assets/readme/playground.png" alt="Mathwright Playground rendering a formula with source, SVG, PNG, PDF, MathML, IR and Scene panels." width="760">
</a>
</div>

[Open the Playground](https://lipen.github.io/mathwright/playground/) to run the WASM engine without installing anything.
The [live demos](https://lipen.github.io/mathwright/demos/) show SSR hydration, streaming, selection, source sync, MathML comparison, format interchange, display wrapping and inline fragments.

## Embed

The Rust facade gives direct access to the engine.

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

`svg` and `pdf` are enabled by default, `raster` adds PNG and RGBA, and `speech` adds the `speech/1` plan.
For JavaScript, use `@mathwright/core` in Node.js or `@mathwright/wasm` in the browser:

```html
<script type="module">
  import "@mathwright/wasm/element";
</script>

<mathwright-formula display selectable source="\int_0^1 x^2\,dx"></mathwright-formula>
```

The element bundles Latin Modern Math and supports streaming, selection, source sync, preambles and `measurements/1`.
See [packages](https://lipen.github.io/mathwright/docs/reference/packages/), [web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) and [Markdown and MDX](https://lipen.github.io/mathwright/docs/how-to/markdown-and-mdx/).

## Formats and outputs

| Direction | Formats |
|---|---|
| Input | TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML, AST JSON |
| Render | SVG, PDF, PNG/RGBA, Canvas draw commands |
| Semantics | MathML Core, TeX, UnicodeMath, OMML, `speech/1`, inline fragments |

Display wrapping with `wrap-width` and `wrap-align`, bounded TeX preambles, measurements and source regions are available across hosts.
See [input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/), [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/) and [errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/).

## Agents and automation

Every CLI `--json` command returns an `agent-response/1` envelope with `ok`, `result`, `diagnostics` and `artifacts`.
`capabilities/1` reports schemas, limits, profiles, thread model and determinism for the current host.
`mathwright-mcp` serves the same operations over stdio, confines paths to `MATHWRIGHT_MCP_ROOT` and defaults to the `untrusted` profile.
Models can start from [`llms.txt`](https://lipen.github.io/mathwright/llms.txt).

## Links

- [Documentation](https://lipen.github.io/mathwright/docs/) · [First formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/) · [CLI reference](https://lipen.github.io/mathwright/docs/reference/cli/) · [Code examples](https://lipen.github.io/mathwright/docs/examples/) · [Agent surface](https://lipen.github.io/mathwright/docs/reference/agent-surface/)
- [Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) · [C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) · [C++](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/) · [JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/) · [Apple](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/) · [Android](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/) · [OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) · [Web and Node.js](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) · [Web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) · [Desktop](https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/)
- [Architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/) · [Determinism](https://lipen.github.io/mathwright/docs/explanation/determinism-and-performance/) · [Extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/) · [Rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/) · [Comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/)
- [MathML accessibility](https://lipen.github.io/mathwright/docs/how-to/use-mathml-for-accessibility-and-learning-platforms/) · [Use from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/)

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [Font licenses](fonts/PROVENANCE.md) · [Contributing](https://github.com/Lipen/mathwright/blob/master/CONTRIBUTING.md)
