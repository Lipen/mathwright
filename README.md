# Mathwright

**English** | [Русский](README.ru.md)

[![CI](https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Lipen/mathwright/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/mathwright.svg)](https://crates.io/crates/mathwright)
[![npm mathwright](https://img.shields.io/npm/v/mathwright.svg)](https://www.npmjs.com/package/mathwright)
[![npm @mathwright/core](https://img.shields.io/npm/v/%40mathwright%2Fcore.svg)](https://www.npmjs.com/package/@mathwright/core)
[![docs.rs](https://img.shields.io/docsrs/mathwright)](https://docs.rs/mathwright)
[![docs](https://img.shields.io/badge/docs-online-2f81f7)](https://lipen.github.io/mathwright/)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1)](LICENSE-MIT)
[![MSRV](https://img.shields.io/badge/MSRV-1.88-orange)](Cargo.toml)

**Math in, deterministic Scene out.**
Mathwright is a Rust engine that turns TeX, AST JSON, MathML Core, UnicodeMath or Typst math into canonical Math IR, lays it out with OpenType MATH into a device-independent **Scene** in `em` units and renders that one Scene to SVG, PNG, vector PDF, Canvas commands and accessible MathML.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/formula-light.svg" alt="Rendered formula: sum of i squared from i equals 1 to n equals n times n plus 1 times 2n plus 1 over 6" width="420">
</picture>

## Why Mathwright

- **Five inputs, one IR**: TeX, AST JSON, MathML Core, UnicodeMath and Typst math share one canonical Math IR and one conformance corpus, with explicit losses and stable errors.
- **Embeddable anywhere**: Rust, C ABI, CLI, WASI, browser WASM, Node.js WASM, Node.js N-API and OpenHarmony N-API share the same engine and error codes.
- **One layout, every target**: layout emits one Scene, and SVG, PNG, vector PDF, Canvas commands and MathML all consume the same result.
- **Real OpenType MATH**: axis height, rule thickness, script scaling, glyph variants, assemblies and italic corrections come from the registered font at runtime.
- **Deterministic by construction**: equal TeX input and fonts produce bit-identical postcard Scene bytes on every platform and architecture.
- **Path-only vector output**: SVG and PDF embed no fonts and no text objects, so viewers cannot substitute glyphs.
- **Small and embeddable**: the core ships as a Rust API, C ABI, WASM package and OpenHarmony N-API module, with the browser bundle under the CI size gate.
- **Accessible by default**: MathML Core is emitted from the expression tree, while SVG carries a title, `role="img"` and `aria-label`.
- **Verified against a corpus**: 218 formulas and 32 expected error cases run through golden Scene and SVG snapshots, pixel goldens, PDF checks and subset font verification.

## Rendered output

Every formula below is a path-only SVG rendered by Mathwright with the bundled Latin Modern Math font.

| Rendered output | TeX source |
| --- | --- |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared"></picture> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Rendered formula: binomial coefficient n choose k equals n factorial over k factorial times n minus k factorial"></picture> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses"></picture> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2"></picture> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1"></picture> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v"></picture> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

## Pipeline

Layout reads the font's OpenType `MATH` table and writes Scene in `em`, while renderers only apply scale, color and backend-specific options.

```mermaid
flowchart LR
    Inputs["TeX, AST JSON, MathML, UnicodeMath, Typst math"] --> Frontends["Input frontends"]
    Frontends --> IR["Canonical Math IR"]
    IR --> Layout["Layout + OpenType MATH"]
    Layout --> Scene["Scene in em"]
    Layout --> Model["Virtual model and metrics"]
    Scene --> SVG["SVG"]
    Scene --> PNG["PNG / RGBA"]
    Scene --> PDF["Vector PDF"]
    Scene --> Commands["Canvas / Path2D"]
    IR --> MathML["MathML Core"]
```

## Quick start

Install a recent Rust toolchain (MSRV 1.88) and run the CLI from the repository root.

```sh
cargo build
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg out.svg
cargo run -p mathwright-cli -- render '\sum_{i=1}^{n} i^2' --display --pdf out.pdf
cargo run -p mathwright-cli -- render '\int_0^1 x^2\,dx' --display --png out.png
cargo run -p mathwright-cli -- render 'E = mc^2' --mathml out.mml
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --inspect
cargo run -p mathwright-cli -- render '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>' --format mathml
cargo run -p mathwright-cli -- render 'root(3, x)' --format typst-math --inspect
cargo run -p mathwright-cli -- parse '\frac{a+b}{c}' --json
cargo run -p mathwright-cli -- inspect '\frac{a+b}{c}' --json --section model,diagnostics
cargo run -p mathwright-cli -- measure '\frac{a+b}{c}' --json --size 24
cargo run -p mathwright-cli -- verify --corpus --json
```

JSON commands use the `agent-response/1` envelope with artifacts, hashes and structured diagnostics.
The thin `mathwright-mcp` stdio host exposes the same operations to MCP clients.
The CLI embeds Latin Modern Math, so the first render needs no external font.
Pass `--font fonts/STIXTwoMath-Regular.otf` to switch to STIX Two Math.
Common checks and demos are wrapped in the Justfile.

```sh
just check-all
just render '\frac{a+b}{c}' out.svg --display
just render '\sum_{i=1}^{n} i^2' out.pdf --display
just report
just web-demo
```

## Use from npm

```sh
npm install mathwright
npm install @mathwright/core
npm install @mathwright/wasm
```

`@mathwright/core` is the native Node.js package with prebuilt platform packages for `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` and `win32-x64-msvc`.
`mathwright` is a thin unscoped bridge that re-exports the same surface.
`@mathwright/wasm` contains the browser WASM package.
See [Publish npm packages](https://lipen.github.io/mathwright/docs/contributing/publish-npm/) for the package matrix and release flow.

## Use from Rust

The facade crate re-exports the parser, font provider, layout engine, Scene types and enabled renderers.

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

## Outputs and adapters

The workspace keeps each surface in its own crate, with layout and font work shared by `mathwright-core` and `mathwright-font`.

| Target | Crate | Entry point |
| --- | --- | --- |
| Input frontends | `mathwright-input` | `Frontend` contract, TeX, AST JSON, MathML, UnicodeMath, Typst math, loss report |
| Node.js N-API | `mathwright-node` crate | npm `@mathwright/core`, platform packages and unscoped bridge `mathwright` |
| Math IR | `mathwright-ir` | `MathIrDocument`, validation, JSON schema |
| Virtual model | `mathwright-model` | `VirtualModel`, font metrics and coverage |
| Scene | `mathwright-scene` | internal layout display list, postcard (`MWSC`) or JSON |
| SVG | `mathwright-svg` | `render_scene` with `SvgBackend`, CLI `--svg` |
| RGBA and PNG | `mathwright-raster` | `RasterBackend`, `encode_png`, CLI `--png` |
| Vector PDF | `mathwright-pdf` | `render_pdf`, CLI `--pdf` |
| Canvas and Path2D | `mathwright-render` | `scene_to_commands`, WASM `sceneToCommands`, C `mw_scene_to_commands` |
| MathML Core | `mathwright-core` | `to_math_ml_document`, CLI `--mathml` |
| Rust API | `mathwright` | thin facade re-exporting core, font, scene and optional render APIs |
| Agent surface | `mathwright-agent` | envelopes, artifacts, hashing and shared operations with optional `svg`, `pdf`, `raster` features |
| C ABI | `mathwright-ffi` | `include/mathwright.h` and `libmathwright_ffi` |
| Browser | `mathwright-wasm` crate | npm `@mathwright/wasm` with `MathwrightEngine` on `wasm-bindgen` |
| OpenHarmony | `mathwright-ohos` | N-API module and HAR staging |
| Desktop | `mathwright-viewer` | eframe viewer with SVG, PNG and PDF export |
| CLI | `mathwright-cli` | `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `verify`, `hash`, `golden`, `corpus`, `report` |
| MCP host | `mathwright-mcp` | thin stdio JSON-RPC adapter over the shared agent operations |
| Font oracle | `mathwright-fontgen` | static table generator and test oracle |

## TeX subset

Mathwright targets math-mode TeX, not a full TeX distribution.
It supports fractions, roots, scripts, limits, stretchy delimiters, accents, matrix and alignment environments, `\text{}` shaping, font styles, colors and sizing.
Unsupported commands return `MathwrightError::Unsupported` with the command name and byte offset instead of producing a broken formula.
Macros, TikZ, numbering and file or URL commands are intentionally outside the subset.
See the [Input formats reference](https://lipen.github.io/mathwright/docs/reference/input-formats/), the [TeX subset reference](https://lipen.github.io/mathwright/docs/reference/tex-subset/) and the [Typst math subset reference](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) for the exact list, loss matrix and error codes.

## Integrations

### WebAssembly

`mathwright-wasm` exposes `MathwrightEngine` with font registration, layout, SVG, RGBA, PDF, MathML and draw commands.

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

The browser bundle stays within the CI gate of 2.5 MiB raw and 800 KiB gzip.
Open the [live Playground](https://lipen.github.io/mathwright/playground/) or run `just web-demo` for the same interactive playground locally.
See [render on the web](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/) for API details.

<a href="https://lipen.github.io/mathwright/playground/"><img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Mathwright Playground rendering a fraction and radical with SVG output selected" width="760"></a>

### Desktop viewer

`cargo run -p mathwright-viewer` opens a live raster preview and exports SVG, PNG and vector PDF files.
See [use the desktop viewer](https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/) for controls and headless notes.

### OpenHarmony

`mathwright-ohos` exposes `MathwrightEngine` to ArkTS through N-API.
Build both architectures and package the HAR with the demo script.

```sh
cargo install cargo-ohos --version 0.3.7 --locked
export OHOS_SDK_NATIVE="$HOME/OpenHarmony/sdk/20/native"
bash ohos-demo/tools/build-ohos.sh
```

The output is `dist/mathwright-ohos.har` with `arm64-v8a` and `x86_64` libraries.
See [embed on OpenHarmony](https://lipen.github.io/mathwright/docs/how-to/embed-on-openharmony/) for rawfile fonts, PixelMap rendering, ImageSpan baselines and error codes.

## Documentation

The full documentation is published at [lipen.github.io/mathwright/docs/](https://lipen.github.io/mathwright/docs/) and is also available in Russian at [lipen.github.io/mathwright/ru/docs/](https://lipen.github.io/mathwright/ru/docs/).
It follows Diátaxis and includes tutorials, how-to guides, reference and explanation.
Start with [Your first formula](https://lipen.github.io/mathwright/docs/tutorials/first-formula/), the [CLI guide](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/) or the [TeX subset reference](https://lipen.github.io/mathwright/docs/reference/tex-subset/).
Local checks and documentation builds are wrapped in Just.

```sh
just docs-serve
just docs-check
just check-all
```

Run `just ci` to trigger CI on `master` and watch the run through the GitHub CLI.

## Status

The project is in active 0.2.0 development.
See [CHANGELOG.md](CHANGELOG.md) for landed changes and [architecture notes](website/src/content/docs/docs/explanation/architecture.mdx) for design details.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
Bundled fonts keep their own licenses, see [fonts/PROVENANCE.md](fonts/PROVENANCE.md).
