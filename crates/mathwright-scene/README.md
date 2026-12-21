# mathwright-scene

Scene v1, the device-independent math layout contract for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/formula-light.svg" alt="Rendered formula: sum of i squared from i equals 1 to n equals n times n plus 1 times 2n plus 1 over 6">
</picture>

A `Scene` is the only contract between layout and render backends.
It stores glyph ids, rules and vector paths in `em` units of the base font size with the baseline at `y = 0` and the y axis pointing up.
Layout never depends on scale or color, because backends choose `px_per_em` and substitute a default color wherever an item has no explicit color.
Serialization is versioned and append-only.

## Usage

```sh
cargo add mathwright-scene
```

```rust
use mathwright_scene::{SceneFormat, deserialize, serialize};

let bytes = serialize(&scene, SceneFormat::Postcard)?;
let decoded = deserialize(&bytes)?;
```

The postcard wire format starts with the `MWSC` magic and a little-endian schema version.
JSON serialization is available for golden tests and debugging.
Deserialization validates schema invariants and upgrades version 1 payloads on decode.
Disable the default `serde` feature when only in-memory Scene types are needed.

See the [Scene format reference](https://lipen.github.io/mathwright/docs/reference/scene-format/).
