# mathwright-fontgen

Independent JSON oracle generator for OpenType math fonts.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v">
</picture>

The generator reads a font directly through read-fonts and skrifa and emits raw `MATH` constants, glyph metrics, variants, assemblies and sample outlines in `em`.
It intentionally does not depend on `mathwright-font`, so it serves as an independent oracle in tests.

## CLI

```sh
cargo run -p mathwright-fontgen -- --font fonts/latinmodern-math.otf --output target/oracle.json
```

Without `--output` the JSON is printed to stdout.
The binary is named `mathwright-fontgen` and exits with code 2 on font or serialization errors.

## Library

```rust
use mathwright_fontgen::{generate_file, to_json};

let oracle = generate_file(std::path::Path::new("fonts/latinmodern-math.otf"))?;
let json = to_json(&oracle)?;
```

Use `generate` when font bytes are already in memory as an `Arc<[u8]>`.

See [verify font subsets](https://lipen.github.io/mathwright/docs/how-to/verify-font-subsets/) and the [surfaces reference](https://lipen.github.io/mathwright/docs/reference/surfaces/).
