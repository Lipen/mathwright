# mathwright-core

Input frontend integration, layout engine and `Engine` facade for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/fraction-root-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/fraction-root-light.svg">
  <img src="../../website/assets/readme/fraction-root-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

This crate parses input into canonical Math IR, lays it out with OpenType MATH through `mathwright-font` and produces a Scene in `em`.
It also owns resource limits, the layout cache, inspection, measurements, verification, capabilities, MathML Core export and deterministic TeX and UnicodeMath text export.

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

`Engine::layout` returns a `LayoutOutput` with the Scene, virtual model, warnings and diagnostics.
The cache key includes the input text, format, display flag, font fingerprint, preamble fingerprint, effective limits and layout version, and `set_limits`, `set_limits_profile` and `reset_limits` clear the cache.
`Engine::compile_preamble` and `Engine::set_preamble` install a bounded TeX preamble, while `RequestOptions` supplies a request-scoped preamble, format, display flag, limits override and inspect filter through `parse_request`, `validate_request`, `inspect_request`, `measure_request` and `layout_request` without mutating the engine.
Limits profiles are `default` and `untrusted`.
`set_limits_profile` selects one and zero limit values remain literal.
Warnings are attached to results and scenes instead of engine-global state.
`Engine::register_frontend` registers a compile-time `NamedFrontend` plugin under a string `FrontendId`; `parse_with_frontend` and `layout_with_frontend` validate its Math IR and include it in `capabilities().inputs` without changing `InputFormat`.
`to_tex_document` and `to_unicode_math_document` export any valid `MathIrDocument` to deterministic single-line text, returning `TextExport` with `text`, `format` and explicit `losses`.
For most applications prefer the [`mathwright`](https://crates.io/crates/mathwright) facade crate.

See [embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) and the [architecture notes](https://lipen.github.io/mathwright/docs/explanation/architecture/).
