# Mathwright

Cross-platform math formula rendering engine (a TeX subset) written in Rust.

Mathwright parses TeX math into an immutable expression IR, lays it out using the OpenType
`MATH` table of registered fonts, and produces a device-independent **Scene v1** display list
that reference backends turn into SVG, RGBA pixels, or canvas draw commands.

## Why

- **Deterministic**: the same TeX input produces a bit-identical Scene on every platform and
  architecture. Layout works in `em` and never depends on pixels, DPI, or platform fonts.
- **Real math fonts**: glyph metrics, size variants, assemblies, italic corrections and
  constants are read at runtime from the font's `MATH` table. No hard-coded font metrics and
  no system font fallback for math glyphs.
- **Embeddable everywhere**: Rust API, C ABI (`md`-style opaque handles), OpenHarmony N-API
  module, and a WASM package share one core.
- **Affordable**: a typical formula is a handful of glyph ids and rules in `em`; the Scene can
  be cached independently of scale and color.

## Workspace layout

```
crates/
  mathwright-core      parser, Expr IR, layout engine, Engine, limits
  mathwright-font      FontSet + MathFontProvider (read-fonts, skrifa, harfrust)
  mathwright-scene     Scene v1 schema, postcard/JSON serialization
  mathwright-render    RenderBackend trait + render_scene driver
  mathwright-svg       self-contained SVG backend
  mathwright-raster    tiny-skia raster backend (optional PNG)
  mathwright-ffi       C ABI + generated include/mathwright.h
  mathwright-ohos      OpenHarmony N-API adapter
  mathwright-wasm      WASM adapter (wasm-bindgen)
  mathwright-cli       command-line renderer, golden tests, font verification
  mathwright-fontgen   static table generator and test oracle
fonts/                 bundled math fonts with provenance and licenses
tests/corpus/          golden test formulas and error cases
include/               generated C header
```

## Quickstart

```sh
cargo build
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' --svg out.svg --font fonts/latinmodern-math.otf
```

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

## Status

The project is under active development. See `CHANGELOG.md` for what landed and
`AGENTS.md` for the architecture rules and contributor workflow.

## License

Dual-licensed under MIT OR Apache-2.0. Bundled fonts carry their own licenses (see
`fonts/PROVENANCE.md`).
