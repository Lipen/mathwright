# mathwright-core

Input frontend integration, layout engine and `Engine` facade for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/quadratic-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/quadratic-light.svg">
  <img src="../../website/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

This crate parses input into canonical Math IR, lays it out with OpenType MATH through `mathwright-font` and produces a Scene in `em`.
It also owns resource limits, the layout cache, inspection, measurements, verification, capabilities and MathML Core export.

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

`Engine::layout` returns a `LayoutOutput` with the Scene and warnings.
The cache key includes the input text, display flag, font fingerprint, TeX preamble fingerprint and layout version, and `set_limits` clears the cache.
`Engine::compile_preamble` and `Engine::set_preamble` install a bounded TeX preamble, while `layout_with_preamble`, `parse_with_preamble`, `inspect_with_preamble` and `measure_with_preamble` accept an explicit preamble without mutating the engine. Installing a preamble equal to the active one is a no-op that preserves the layout cache.
`Engine::register_frontend` registers a compile-time `NamedFrontend` plugin under a string `FrontendId`; `parse_with_frontend` and `layout_with_frontend` validate its Math IR and include it in `capabilities().inputs` without changing `InputFormat`.
For most applications prefer the [`mathwright`](https://crates.io/crates/mathwright) facade crate.

See [embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) and the [architecture notes](https://lipen.github.io/mathwright/docs/explanation/architecture/).
