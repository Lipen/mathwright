# mathwright-model

Public virtual model, block geometry and font report contract for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/styles-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/styles-light.svg">
  <img src="../../website/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v">
</picture>

`VirtualModel` describes layout blocks, their geometry in `em`, ink bounds and optional `scene_bindings` to Scene items and groups without exposing glyph ids, pixels or the Scene payload.
`FontsReport` is the `fonts/1` report with roles, metrics, requested coverage and text fallback positions.
Both types validate their invariants and support JSON serialization for inspection and tooling.

## Usage

```sh
cargo add mathwright-model
```

```rust
use mathwright_model::VirtualModel;

let model = VirtualModel::from_json(json)?;
model.validate()?;
let pretty = model.to_json_pretty()?;
```

The virtual model schema version is `math-model/1`, and the font report uses `fonts/1`.
`Measurements.baseline` equals `ascent`, so model blocks carry width, ascent, descent, ink bounds and bindings without a duplicate baseline field.

See [math fonts and layout](https://lipen.github.io/mathwright/docs/explanation/math-fonts-and-layout/) and [surfaces](https://lipen.github.io/mathwright/docs/reference/surfaces/).
