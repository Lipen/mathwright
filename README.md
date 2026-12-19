# Mathwright

Cross-platform math formula rendering engine (a TeX subset) written in Rust.

Mathwright parses TeX math into an immutable expression IR and lays it out with the OpenType `MATH` table of registered fonts.
Layout produces a device-independent **Scene v1** display list in `em` units.
Reference backends turn a Scene into SVG, RGBA pixels or canvas draw commands.

## Why

- **Deterministic**: the same TeX input produces a bit-identical Scene on every platform and architecture.
- **Real math fonts**: glyph metrics, size variants, assemblies, italic corrections and constants come from the font's `MATH` table at runtime.
- **Embeddable everywhere**: Rust API, C ABI, OpenHarmony N-API module and a WASM package share one core.
- **Affordable**: a typical formula is a handful of glyph ids and rules in `em`.
- **Scale independent**: a Scene can be cached independently of scale and color.
- **Accessible**: export MathML Core alongside SVG, raster and vector PDF output.

## Workspace layout

```
crates/
  mathwright-core      parser, Expr IR, layout engine, Engine, limits
  mathwright-font      FontSet and MathFontProvider on read-fonts, skrifa, harfrust
  mathwright-scene     Scene v1 schema, postcard and JSON serialization
  mathwright-render    RenderBackend trait and render_scene driver
  mathwright-svg       self-contained SVG backend
  mathwright-raster    tiny-skia raster backend with optional PNG
  mathwright-pdf       path-only vector PDF backend
  mathwright-viewer    desktop viewer and exporter on eframe
  mathwright-ffi       C ABI and generated include/mathwright.h
  mathwright-ohos      OpenHarmony N-API adapter
  mathwright-wasm      WASM adapter on wasm-bindgen
  mathwright-cli       command-line renderer, golden tests, font verification
  mathwright-fontgen   static table generator and test oracle
fonts/                 bundled math fonts with provenance and licenses
tests/corpus/          golden test formulas and error cases
include/               generated C header
docs/                  Diátaxis documentation tree
```

## Quickstart

```sh
cargo build
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' --svg out.svg
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' --display --pdf out.pdf
cargo run -p mathwright-cli -- golden
cargo run -p mathwright-cli -- corpus --parallel
cargo run -p mathwright-cli -- verify-font fonts/latinmodern-math.otf
cargo run -p mathwright-cli -- report --out mathwright-report.html
```

Without `--font` the CLI uses the embedded Latin Modern Math font.
Corpus files live in `tests/corpus` with expected failures in `tests/corpus/errors`.
Golden snapshots live in `tests/corpus/snapshots` and are updated with `mathwright golden --update`.

From Rust:

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

let mut engine = Engine::new();
let data: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf").unwrap());
let font = engine.register_math_font("lm-math", data).unwrap();
engine.set_default_math_font(font).unwrap();
let out = engine.layout(r"\frac{a+b}{c}", LayoutOptions::default()).unwrap();
```

## WebAssembly package

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

The package exposes `MathWrightEngine` with `registerFont`, `layout`, `sceneToCommands`, `renderSvg`, `renderRgba`, `renderPdf` and `renderMathMl`.
Sizes stay within the CI gate of 2.5 MiB raw and 800 KiB gzip.
See `web-demo/README.md` for the interactive playground instructions.

## Desktop viewer

```sh
cargo run -p mathwright-viewer
```

The desktop viewer previews formulas through the raster backend and exports SVG, PNG and vector PDF files.
See `docs/how-to/use-desktop-viewer.md` for controls and headless notes.

## OpenHarmony

`mathwright-ohos` is an N-API module exposing `MathWrightEngine` to ArkTS.
Build both architectures and package the HAR with the demo script.

```sh
cargo install cargo-ohos --locked
export OHOS_SDK_NATIVE="$HOME/OpenHarmony/sdk/20/native"
bash ohos-demo/tools/build-ohos.sh
```

The output is `dist/mathwright-ohos.har` with `arm64-v8a` and `x86_64` libraries.
See `ohos-demo/README.md` for rawfile fonts, PixelMap rendering, ImageSpan baselines and error codes.

## Documentation

Open [the visual landing page](docs/index.md) for rendered examples and capabilities.
Run `just docs-serve` to build and preview the full Zensical documentation site locally.
Run `just docs-check` to build in strict mode and validate all internal links.
Run `just ci` to trigger CI on `master` and watch the new run through the GitHub CLI.
Tutorials, how-to guides, reference and explanation live in `docs/` and follow Diátaxis.
Start with `docs/tutorials/first-formula.md`, the [CLI guide](docs/how-to/use-the-cli.md) and the [verification guide](docs/how-to/verify-rendering.md).
Accessibility MathML is available through `mathwright render 'E = mc^2' --mathml out.mml` or `to_math_ml`.
Subset font verification is available through `mathwright verify-font subset.otf --corpus tests/corpus`.
PDF export, the web playground, the desktop viewer and the HTML corpus report are covered in `docs/`.

## Status

The project is under active development.
See `CHANGELOG.md` for landed changes and `AGENTS.md` for architecture rules and contributor workflow.

## License

Dual-licensed under MIT OR Apache-2.0.
Bundled fonts carry their own licenses, see `fonts/PROVENANCE.md`.
