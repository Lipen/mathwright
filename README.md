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
  <a href="https://crates.io/crates/mathwright"><img src="https://img.shields.io/crates/v/mathwright.svg" alt="crates.io version"></a>
  <a href="https://www.npmjs.com/package/@mathwright/core"><img src="https://img.shields.io/npm/v/%40mathwright%2Fcore.svg" alt="@mathwright/core npm version"></a>
  <a href="https://www.npmjs.com/package/@mathwright/wasm"><img src="https://img.shields.io/npm/v/%40mathwright%2Fwasm.svg" alt="@mathwright/wasm npm version"></a>
</p>

<p>
  <a href="https://lipen.github.io/mathwright/docs/">Documentation</a> ·
  <a href="https://lipen.github.io/mathwright/playground/">Playground</a> ·
  <a href="https://lipen.github.io/mathwright/demos/">Live demos</a><br>
  <a href="https://lipen.github.io/mathwright/docs/examples/">Code examples</a> ·
  <a href="https://lipen.github.io/mathwright/docs/reference/agent-surface/">Agent API</a> ·
  <a href="https://github.com/Lipen/mathwright/blob/master/CHANGELOG.md">Changelog</a>
</p>

</div>

**Mathwright** turns math markup into deterministic layout and output.
It parses TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML and AST JSON into one canonical Math IR, lays formulas out from OpenType `MATH` tables, and renders or exports from one Scene.
The engine has no browser, LaTeX or system-font dependency.
The neutral `speech/1` plan is designed for screen readers and voice assistants.

## Quick start

Requires Rust 1.88 or newer.
The CLI bundles Latin Modern Math.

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

- **One pipeline:** every input format lowers to Math IR, OpenType `MATH` layout gives one `em` Scene, and SVG, PDF, PNG, Canvas, MathML and `speech/1` consume that Scene.
- **Deterministic and strict:** the same input, font bytes and options produce byte-identical output across hosts, and math glyphs never fall back to system fonts.
- **Documents:** streaming and SSR in `<mathwright-formula>`, selectable TeX in the element, opt-in PDF text mode, source regions, display wrapping, bounded preambles, inline fragments, limits profiles and structured diagnostics.

## Platforms and integrations

| Surface | Packages and artifacts |
|---|---|
| Rust | `mathwright` facade and workspace crates |
| CLI | `mathwright-cli` with bundled Latin Modern Math |
| Desktop | `mathwright-viewer` native app |
| C | C ABI library, `mathwright.h`, CMake and pkg-config packages on [GitHub Releases](https://github.com/Lipen/mathwright/releases) |
| C++ | Header-only C++17 `mathwright.hpp` wrapper in the C ABI archives |
| JVM | Java 22+ library for Java and Kotlin |
| Apple | Swift package for macOS 12+ and iOS 15+ |
| Android | AARs with Java/Kotlin and Compose `MathBlock`, `MathText`, `MathEditor` |
| OpenHarmony | `mathwright-ohos` HAR with N-API bindings for ArkTS |
| Web | `@mathwright/wasm` with full, `/slim`, `<mathwright-formula>` and Node SSR entries |
| Node.js | `@mathwright/core` native addon with the `mathwright` bridge package |
| Agents | `mathwright-mcp` stdio server and CLI `--json` envelopes |

Every artifact and platform is listed in [packages](https://lipen.github.io/mathwright/docs/reference/packages/).

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/playground/">
  <img src="website/assets/readme/playground.png" alt="Mathwright Playground rendering a formula with source, SVG, PNG, PDF, MathML, IR and Scene panels." width="760">
</a>
</div>

[Open the Playground](https://lipen.github.io/mathwright/playground/) to run the WASM engine without installing anything.
The [live demos](https://lipen.github.io/mathwright/demos/) show SSR hydration, streaming, selection, source sync, MathML comparison, format interchange, display wrapping and inline fragments.

## Embed

```toml
[dependencies]
mathwright = { version = "0.13", features = ["svg", "pdf", "raster"] }
```

The facade does not bundle a math font.
The repository ships `fonts/latinmodern-math.otf`.

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions, RenderOptions, SvgBackend, SvgOptions, render_scene};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    let font = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
    let id = engine.register_math_font("latin-modern", font)?;
    engine.set_default_math_font(id)?;
    let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
    let opts = RenderOptions { px_per_em: 24.0, ..Default::default() };
    let svg = render_scene(
        &output.scene,
        engine.fonts(),
        SvgBackend::new(SvgOptions::default()),
        &opts,
    )?;
    std::fs::write("formula.svg", svg)?;
    Ok(())
}
```

`svg` and `pdf` are enabled by default, `raster` adds PNG and RGBA, and `speech` adds the `speech/1` plan.
In the browser:

```html
<script type="module">
  import "@mathwright/wasm/element";
</script>

<mathwright-formula display selectable source="\int_0^1 x^2\,dx"></mathwright-formula>
```

See [packages](https://lipen.github.io/mathwright/docs/reference/packages/), [web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) and [Markdown and MDX](https://lipen.github.io/mathwright/docs/how-to/markdown-and-mdx/).

## Agents

Every CLI `--json` command returns an `agent-response/1` envelope, and `mathwright-mcp` serves the same operations over stdio.
`capabilities/1` reports schemas, limits and profiles for the current host.
Models can start from [`llms.txt`](https://lipen.github.io/mathwright/llms.txt).

MIT OR Apache-2.0 · [Font licenses](https://github.com/Lipen/mathwright/blob/master/fonts/PROVENANCE.md) · [Contributing](https://github.com/Lipen/mathwright/blob/master/CONTRIBUTING.md)
