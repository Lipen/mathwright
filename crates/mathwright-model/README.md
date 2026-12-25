# mathwright-model

Public virtual model, block geometry and font metrics contract for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/styles-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/styles-light.svg">
  <img src="../../website/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v">
</picture>

`VirtualModel` describes layout blocks, their geometry in `em`, ink bounds and optional `scene_bindings`/`scene_group_bindings` to Scene items and groups without exposing glyph ids, pixels or the internal Scene.
Blocks do not carry a separate baseline field because `Measurements.baseline` equals `ascent` and scene-space baselines live in `trace/1`.
`FontMetricsReport` reports detailed public font capabilities and coverage independently of rendering backends, while `FontsReport` provides the compact `fonts/1` roles and text fallback view.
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

The model schema version is `math-model/1`, the detailed font metrics report is `font-metrics/1` and the compact font report is `fonts/1`.

See [math fonts and layout](https://lipen.github.io/mathwright/docs/explanation/math-fonts-and-layout/) and the [surfaces reference](https://lipen.github.io/mathwright/docs/reference/surfaces/).
