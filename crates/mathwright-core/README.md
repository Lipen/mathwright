# mathwright-core

Layout engine, parsed-input integration, cache and `Engine` facade for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/fraction-root-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/fraction-root-light.svg">
  <img src="../../website/assets/readme/fraction-root-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

The crate turns canonical Math IR into a Scene in `em` using OpenType `MATH` metrics from `mathwright-font`.
It also owns resource limits, the layout cache, inspection, measurements, verification, capabilities, MathML Core serialization and deterministic TeX, UnicodeMath and OMML text export.

## Usage

```sh
cargo add mathwright-core
```

```rust
use std::sync::Arc;
use mathwright_core::{Engine, LayoutOptions};

let mut engine = Engine::new();
let bytes: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
let font = engine.register_math_font("lm-math", bytes)?;
engine.set_default_math_font(font)?;
let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
println!("width = {} em", output.scene.width);
```

## What it provides

- **Layout:** `Engine::layout` returns `LayoutOutput` with the Scene, virtual model, warnings and diagnostics.
- **Partial input:** opt-in `Engine::layout_partial` and `Engine::layout_partial_request` lay out unfinished end-of-input TeX and Typst math with explicit incomplete markers while strict APIs stay unchanged.
- **Requests:** `RequestOptions` carries format, display style, a request-scoped TeX preamble, limits override and inspection filter through `parse_request` and `validate_request`. `LayoutRequestOptions` adds opt-in `WrapOptions` with width and `center` or `left` alignment for `layout_request`, `inspect_request`, `measure_request` and `layout_partial_request`, without mutating the engine.
- **Preamble:** `compile_preamble` and `set_preamble` install bounded TeX macro definitions and operators atomically.
- **Limits and cache:** `default` and `untrusted` profiles, literal limit fields and cache invalidation on limit, font, preamble or layout changes.
- **Frontend plugins:** `register_frontend` adds a compile-time `NamedFrontend` under a string `FrontendId`, and `parse_with_frontend` and `layout_with_frontend` validate its Math IR and expose it in `capabilities().inputs`.
- **Text export:** `to_tex_document`, `to_unicode_math_document` and `to_omml_document` turn any valid `MathIrDocument` into deterministic `TextExport` values with explicit `losses`. OMML output is a standalone Office Math XML fragment for Word and Office.

Warnings are attached to results and Scenes rather than engine-global state.
For most applications prefer the [`mathwright`](https://crates.io/crates/mathwright) facade crate.

See [embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) and [architecture](https://lipen.github.io/mathwright/docs/explanation/architecture/).
