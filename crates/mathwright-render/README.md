# mathwright-render

Render backend driver and draw-command conversion for Mathwright internal Scene v1.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/limit-light.svg">
  <img src="../../website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1">
</picture>

`render_scene` validates a Scene, resolves glyph outlines through `FontSet`, transforms them into target pixel units with y pointing up and dispatches glyphs, rules and paths to a `RenderBackend`.
`scene_to_commands` converts the same Scene into `draw-commands/1` Canvas commands with y growing down from the top left.

## Usage

```sh
cargo add mathwright-render
```

```rust
use mathwright_render::{DrawCommands, RenderOptions, scene_to_commands};

let options = RenderOptions {
    px_per_em: 24.0,
    ..RenderOptions::default()
};
let commands: DrawCommands = scene_to_commands(&scene, &fonts, &options)?;
```

## Draw commands and plugins

- `draw-commands/1` carries `schema_version`, `units` (`px` or `em`), `paint` (`resolved` or `theme`), width, height, ascent and descent.
- `px` mode outputs device pixels with y down, while `em` mode keeps root `em` units and omits `px_per_em` so hosts can scale without new layout.
- Options support viewport translation, clipping and opt-in culling, with deterministic six-decimal numbers.
- Implement `RenderBackend` with `begin`, `glyph`, `rule`, `path` and `finish` for a custom canvas, then pass it to `render_scene`.
- The optional `serde` feature makes draw commands serializable for host bridges.

For ready backends use `mathwright-svg`, `mathwright-raster` and `mathwright-pdf`.

See [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/) and [Scene format](https://lipen.github.io/mathwright/docs/reference/scene-format/).
