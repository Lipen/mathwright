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
The cache key includes the input text, display flag, font fingerprint, extension registry fingerprint and layout version, and `set_limits` clears the cache.
`Engine::register_extension_pack` and `Engine::set_extension_packs` accept validated in-memory `mathwright-extension-pack/1` packs, and registry changes clear cached layouts.
For most applications prefer the [`mathwright`](https://crates.io/crates/mathwright) facade crate.

See [embed in Rust](https://lipen.github.io/mathwright/docs/how-to/embed-in-rust/) and the [architecture notes](https://lipen.github.io/mathwright/docs/explanation/architecture/).
