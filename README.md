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
The project also ships a CLI, bindings for desktop, mobile, web and agents, the `<mathwright-formula>` element, a Playground and bilingual documentation.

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

The first command renders the formula above with the bundled Latin Modern Math.
The last command exports a native Office Math fragment for Word and Office.
Use `--format` for `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml` or `ast-json`, `--font` to load another OpenType MATH font and `--preamble` for bounded TeX macros.
The [CLI guide](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) covers JSON, agent output and verification commands.

## What makes it different

### The font is the layout spec

Mathwright reads axis height, rule thickness, script scaling, delimiter variants and stretchy assembly recipes from the OpenType `MATH` table of the registered font.
It ships no hard-coded glyph metrics and never falls back to system fonts for math.
A missing math glyph is a typed error, while `\text{}` shapes per cluster across an ordered text fallback chain and reports missing coverage as a warning.

### One Scene, every output

Layout stays in `em` units and does not know about pixels, platforms, font files or paths.
SVG, raster, PDF and Canvas backends consume the same Scene and apply their own y flip and paint rules, so every target describes the same formula.
MathML Core serializes from Math IR, and TeX, UnicodeMath and OMML export from Math IR with explicit loss records.

### Determinism is part of the API

The same formula, font bytes, options and layout version produce byte-identical output on every supported host.
The cache key includes the font fingerprint, preamble fingerprint, effective limits and layout version, so a strict request never reuses a looser result.
Layout uses deterministic `f64` arithmetic on one thread, and a missing math glyph fails instead of silently changing the formula.

### Streaming, SSR and selection in one tag

`<mathwright-formula>` draws unfinished TeX and Typst math while chunks arrive.
`appendSource()` lays out every prefix, `getIncomplete()` exposes open constructs, and `finishStreaming()` ends with the strict final render.
The same element can opt into a selectable layer that copies canonical TeX, return deterministic `measurements/1` geometry through `measure()`, and hydrate server-rendered declarative shadow DOM from `@mathwright/wasm/ssr` without an initial WASM or font request.
For Markdown and MDX pages, pre-render formulas at build time with `@mathwright/wasm/ssr` and let the same element hydrate them, as shown in [Markdown and MDX](https://lipen.github.io/mathwright/docs/how-to/markdown-and-mdx/).

### Hosts, not shims

The same Rust core ships as the CLI, Rust facade, C ABI, header-only C++, JVM library, Apple Swift package, Android AAR, OpenHarmony HAR, browser WASM, Node.js addon and stdio MCP server.
Every surface reports structured diagnostics, shared status codes, limits profiles and a versioned `capabilities/1` document.

Mathwright owns the formula layer.
Text exports, MathML, `speech/1` plans and render targets feed document hosts, while page composition, selection, OCR and TTS stay in host layers.

## Platform coverage

| Platform | Artifact | Details |
|---|---|---|
| Rust | `mathwright` facade and workspace crates | crates.io, MSRV 1.88, edition 2024 and optional `svg`, `pdf`, `raster` and `speech` features |
| CLI | `mathwright-cli` with bundled Latin Modern Math | crates.io, 16 commands for rendering, inspection, export, speech, verification, golden snapshots, corpus reports and agent JSON |
| C and C++ | C ABI shared library, generated `mathwright.h` and header-only C++17 wrapper | GitHub Releases for Linux x64 and arm64, Windows x64, macOS x64 and arm64 and OpenHarmony arm64 and x64, plus CMake and pkg-config packages |
| JVM | Java 22+ library over the Foreign Function and Memory API | one JAR for Java and Kotlin with the native library packaged per platform, CI on Linux x64, macOS arm64 and Windows x64 |
| Apple | Swift package with `MathwrightFFI.xcframework` | macOS 12+ and iOS 15+, Swift 5.9 and bundled Latin Modern Math |
| Android | `org.mathwright.android` AAR and optional `mathwright-compose` AAR | API 24+, arm64-v8a and x86_64, Java and Kotlin, `MathBlock`, `MathText`, `MathEditor` and the demo Reader TTS helper |
| OpenHarmony | `mathwright-ohos` HAR with N-API module | ArkTS, arm64-v8a and x86_64 |
| Browser | `@mathwright/wasm` with full, `/slim`, `/element` and `/ssr` entries | the `<mathwright-formula>` element bundles Latin Modern Math and ships TypeScript declarations, streaming and hydration |
| Node.js | `@mathwright/core` native addon and `mathwright` bridge | Node.js 18+, Linux x64 and arm64, macOS x64 and arm64, Windows x64 and five platform packages |
| Desktop | `mathwright-viewer` | eframe desktop application with SVG, PNG and PDF export |
| Agents | `mathwright-mcp` and CLI `--json` | stdio JSON-RPC, `agent-response/1`, path confinement and the `untrusted` profile |

## Pipeline

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/pipeline-light.svg">
  <img src="website/assets/readme/pipeline-light.svg" alt="Mathwright pipeline: seven input formats converge into Math IR, then geometry flows through OpenType MATH layout and Scene to SVG, PDF, PNG and Canvas while semantics export directly from Math IR to MathML Core, TeX, UnicodeMath, OMML and speech/1." width="820">
</picture>
</div>

Frontend adapters stop at one canonical Math IR with shared diagnostics and source spans.
Layout reads OpenType `MATH` data, stores glyph ids, rules and paths in `em` units, and stays independent of format and platform.
Every renderer and exporter consumes that same structure, so an SVG, a PDF and a Canvas frame describe the same geometry.

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/playground/">
  <img src="website/assets/readme/playground.png" alt="Mathwright Playground rendering a formula with source, SVG, PNG, PDF, MathML, IR and Scene panels." width="760">
</a>
</div>

[Open the Playground](https://lipen.github.io/mathwright/playground/) to run the WASM engine without installing anything.
Edit TeX, Typst math, MathML, UnicodeMath, AsciiMath, OMML or AST JSON with syntax highlighting, inspect Math IR, Scene, metrics, warnings and Canvas commands, and export SVG, PNG, PDF or MathML.

The eleven live demos exercise the public web component and fragment API in real pages:

- [Scientific note](https://lipen.github.io/mathwright/demos/article/) pre-renders formulas with declarative shadow DOM and hydrates without an initial WASM or font request.
- [Formula gallery](https://lipen.github.io/mathwright/demos/formulas/) switches notation live while keeping the layout.
- [Quadratic explorer](https://lipen.github.io/mathwright/demos/explorer/) updates formulas and an SVG plot from sliders.
- [Streaming formula](https://lipen.github.io/mathwright/demos/stream/) draws unfinished TeX and Typst chunks without error flashes.
- [Markdown notes](https://lipen.github.io/mathwright/demos/notes/) rebuilds inline and display math while you type.
- [Selectable text](https://lipen.github.io/mathwright/demos/text/) exposes canonical TeX, copyable MathML and a PDF text layer.
- [Source-synced formula](https://lipen.github.io/mathwright/demos/sync/) links rendered symbols to exact TeX spans in both directions.
- [MathML beside the render](https://lipen.github.io/mathwright/demos/mathml/) compares deterministic SVG with native browser MathML and exposes copyable MathML Core.
- [One formula, many formats](https://lipen.github.io/mathwright/demos/formats/) exports one TeX source to canonical TeX, UnicodeMath, OMML and MathML and reports every loss and warning.
- [Display overflow](https://lipen.github.io/mathwright/demos/overflow/) compares horizontal scrolling, scale-to-fit and line breaking for a wide formula inside a resizable column.
- [Breakable inline fragments](https://lipen.github.io/mathwright/demos/inline-fragments/) hands a long inline formula to a small host paragraph engine as fragments, gaps and break priorities.

[Code examples](https://lipen.github.io/mathwright/docs/examples/) map common operations across CLI, Rust, C ABI, WASM, Node.js and OpenHarmony.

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

`svg` and `pdf` are enabled by default, `raster` adds PNG and RGBA output, and `speech` adds the neutral `speech/1` plan and basic English renderer.
For JavaScript, install the native Node.js addon or the browser WASM package.

```sh
npm install @mathwright/core   # Node.js native addon
npm install @mathwright/wasm   # browser WASM
```

See [Choose a package](https://lipen.github.io/mathwright/docs/reference/packages/) for every npm package, Rust crate, release archive and platform host.

### Web component

`@mathwright/wasm/element` provides the `<mathwright-formula>` custom element with a bundled Latin Modern Math font.

- **Text fonts:** `text-font-url` accepts an ordered text font chain for `\text{}` and text commands while the math font stays independent.
- **Preamble:** the request-scoped `preamble` attribute accepts bounded TeX macros.
- **Streaming:** `appendSource()`, `render()`, `getIncomplete()` and `finishStreaming()` draw unfinished TeX and Typst math until the strict final render.
- **Selection:** the opt-in `selectable` layer copies canonical TeX with a configurable `copy` mode.
- **Source sync:** the opt-in `source-sync` mode emits `mathwright-source-hover` and `mathwright-source-pick`, while `getSourceRegions()` and `highlightSource()` link rendered symbols to exact TeX spans.
- **Measurement:** `await formula.measure()` returns deterministic `measurements/1` geometry.
- **Canonical TeX:** `getTeX()` returns canonical TeX.

Import `@mathwright/wasm/element` once from a bundler, or serve the package directory and import `./vendor/mathwright/element.js` on a plain HTML page.

```html
<script type="module">
  import "./vendor/mathwright/element.js";
</script>

<mathwright-formula display selectable source="\int_0^1 x^2\,dx"></mathwright-formula>
```

```js
const formula = document.createElement("mathwright-formula");
formula.display = true;
formula.streaming = true;
document.body.append(formula);

for (const chunk of ["\\f", "rac{a+b", "}{c}"]) {
  formula.appendSource(chunk);
  await formula.render();
}
await formula.finishStreaming();
```

### SSR and browser APIs

- `@mathwright/wasm/ssr` exports `renderFormulaSvg` and `renderFormulaHtml`, which emit SVG, MathML, canonical TeX and declarative shadow DOM in Node so a formula hydrates without a first WASM or font request.
- The full browser API exposes `renderSvgPartial`, `layoutPartial`, `renderRgba` and `renderPdf` with opt-in `pdfText`.
- `@mathwright/wasm/slim` keeps every input format and the SVG, MathML, draw-command and text-export APIs without the PDF and raster backends; `<mathwright-formula>` and `@mathwright/wasm/ssr` use it internally.

### Exports and releases

- WASM, Node and OHOS expose `exportText` for canonical TeX, UnicodeMath and OMML.
- Rust, C ABI, C++, JVM, Android, Apple, WASM, Node, OHOS and CLI expose `inlineFragments` for self-contained breakable inline formula fragments with gaps and break priorities.
- CLI, Node, OHOS, C ABI, C++, JVM, Android and Apple expose the `speech/1` plan with basic English text.
- Custom frontends and renderers link at compile time through `NamedFrontend` and `RenderBackend`.
- Prebuilt C and C++ shared-library archives for Linux x64/arm64, Windows x64, macOS x64/arm64 and OpenHarmony arm64/x64 ship on [GitHub Releases](https://github.com/Lipen/mathwright/releases).
- The same release page carries the Android AAR, Apple Swift XCFramework package and OpenHarmony HAR.

## Outputs

| Output | Use it for | Behavior |
|---|---|---|
| SVG | Docs, SSR and `<img>` embeds | Vector glyph paths in `currentColor` by default or resolved colors with `ColorMode::Resolved` |
| PDF | Print and attachments | Deterministic single-page vector output, path-only by default. `--pdf-text` or `pdfText` adds a Type3 text layer with ToUnicode |
| PNG / RGBA | Thumbnails and native image APIs | Straight sRGB RGBA8 by default with optional premultiplied alpha |
| Draw commands | Canvas, Path2D and ArkTS canvases | `draw-commands/1` with `px` or `em` units, resolved or theme paint, viewport and culling |
| MathML Core | Accessibility and semantic search | Presentation MathML serialized directly from Math IR |
| Speech plan | Screen readers and accessible previews | Neutral `speech/1` tree from Math IR, plus an optional basic English renderer |
| Text export | Copy as TeX, diffs, Office equations and agent workflows | Deterministic TeX, UnicodeMath or OMML export with explicit loss entries |
| Inline fragments | Host-owned paragraph layout | Self-contained fragment paths, metrics, gaps and break priorities in `inline-fragments/1` |

Mathwright lays out one formula at a time.
Opt-in `wrap-width` with `display` breaks a root display row at top-level relations, binary operators and explicit spaces; `wrap-align` selects centered or left-aligned lines, and every host exposes the same options as `wrapWidth`/`wrapAlign`, `wrap_width`/`wrap_align` or `WrapOptions`.
Paragraph composition, equation numbering and document classes stay in the host.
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
AsciiMath is explicit-only and is never selected by `auto`.
[Input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/) · [TeX subset](https://lipen.github.io/mathwright/docs/reference/tex-subset/) · [Typst math subset](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) · [Extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/)

## Agents and automation

The CLI and Rust API expose the same operations, and every `--json` command returns one `agent-response/1` envelope with `ok`, `result`, `diagnostics`, `artifacts` and engine identity.
`capabilities/1` reports public schemas, inputs, outputs, active limits, `default` and `untrusted` profiles, thread model and determinism for the current host.
The `mathwright-mcp` stdio server wraps the same operations, confines path arguments to `MATHWRIGHT_MCP_ROOT` and defaults to the `untrusted` limits profile.
For a compact documentation map for models, see [`llms.txt`](https://lipen.github.io/mathwright/llms.txt).

## Tools and quality

The repository contains more than the engine library.

| Area | Included |
|---|---|
| Interactive | Playground, 11 live demos, gallery specimens and documentation in English and Russian |
| Examples and integrations | Cross-host code examples, the Markdown SSR example with a reusable `remarkMathwright` plugin, C++ CMake and Meson smoke projects and the Android demo app |
| Contracts | Published JSON Schemas for public contracts, `capabilities/1`, `agent-response/1`, `measurements/1`, `fonts/1`, `inline-fragments/1`, `draw-commands/1` and `speech/1` |
| Automation | CLI JSON envelopes, the MCP server, `llms.txt`, SHA-256 artifact metadata, golden snapshots and font subset verification |
| Assurance | Fuzzing, Criterion benchmarks, the Stateright lifecycle model, Kani checks for pure predicates and shared limit probes and Miri checks on selected contract tests |
| Release pipeline | CI on Linux, macOS and Windows plus publication to crates.io, npm, C ABI archives, Android AARs, the Apple package, OpenHarmony HAR and GitHub Releases |

## How Mathwright compares

| Project | Primary job | How Mathwright differs |
|---|---|---|
| MathJax | Broad TeX, MathML and AsciiMath typesetting over browser DOM adapters | Mathwright has no DOM or browser font dependency. It lays out in Rust and emits one Scene to SVG, PDF, PNG, Canvas and MathML. |
| KaTeX | Fast synchronous HTML and CSS rendering for web pages | Mathwright is a native engine with deterministic geometry instead of CSS layout and browser font metrics. |
| Typst | Full document compiler with modern math syntax | Mathwright is the formula layer: one shared IR, seven inputs and many render or export targets for any host. |
| LaTeX and TeX | Full document typesetting and macro ecosystem | Mathwright supports math-mode TeX, a bounded preamble and selected `amsmath` and `mathtools` commands, not document classes or packages. |
| MathML Core | Web standard semantic math markup | Mathwright accepts and emits MathML Core while providing deterministic SVG, PDF, PNG and Canvas geometry. |
| MathLive | Interactive web math editor | MathLive edits expressions. Mathwright lays them out and renders them behind a small embeddable API. |

See the [detailed comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/) for the full trade-offs.

## Documentation

- [Documentation home](https://lipen.github.io/mathwright/docs/) with tutorials, guides, reference and explanations.
- [First formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/) and [CLI reference](https://lipen.github.io/mathwright/docs/reference/cli/) to render, inspect and verify formulas.
- [Live demos](https://lipen.github.io/mathwright/demos/) for the scientific note, formula gallery, quadratic explorer, streaming formula, Markdown notes, selectable text, source sync, MathML comparison and format interchange pages.
- [Code examples](https://lipen.github.io/mathwright/docs/examples/) map one operation across CLI, Rust, C ABI, WASM, Node.js and OpenHarmony.
- [Agent surface](https://lipen.github.io/mathwright/docs/reference/agent-surface/) and [use from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) cover JSON workflows and MCP.
- [Architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/), [determinism and performance](https://lipen.github.io/mathwright/docs/explanation/determinism-and-performance/), [extensions](https://lipen.github.io/mathwright/docs/explanation/extensions/) and [comparison](https://lipen.github.io/mathwright/docs/explanation/comparison/) describe design and tradeoffs.
- [Embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/), [C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/), [C++](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/), [JVM](https://lipen.github.io/mathwright/docs/how-to/embed-in-jvm/), [Apple](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/), [Android](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/), [OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/), [web and Node.js](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/), the [web component](https://lipen.github.io/mathwright/docs/how-to/use-web-component/) and [Markdown and MDX](https://lipen.github.io/mathwright/docs/how-to/markdown-and-mdx/).
- [Use MathML for accessibility and learning platforms](https://lipen.github.io/mathwright/docs/how-to/use-mathml-for-accessibility-and-learning-platforms/) covers no-JavaScript `<math>` fallbacks, screen reader semantics and Moodle, STACK and learning platform notes.

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [Font licenses](fonts/PROVENANCE.md) · [Contributing](https://github.com/Lipen/mathwright/blob/master/CONTRIBUTING.md)

<p align="center"><a href="README.ru.md">Читать по-русски →</a></p>
