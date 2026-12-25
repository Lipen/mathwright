# mathwright-render

RenderBackend driver for Mathwright internal Scene v1.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/limit-light.svg">
  <img src="../../website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1">
</picture>

`render_scene` validates a Scene, resolves glyph outlines through `FontSet`, transforms glyph coordinates into target pixel units and dispatches glyphs, rules and paths to a `RenderBackend`. `scene_to_commands` converts a Scene into `draw-commands/1` Canvas commands with y growing down from the top left. Commands carry `schema_version`, `units` (`px` or `em`), `paint` (`resolved` or `theme`), optional `px_per_em`, width, height, ascent and descent, and support viewport translation, clipping and opt-in culling.
Implement `RenderBackend` to target a custom canvas, or use the ready backends in `mathwright-svg`, `mathwright-raster` and `mathwright-pdf`.
`RenderBackend` is the static compile-time plugin contract: implement `begin`, `glyph`, `rule`, `path` and `finish`, then pass the backend to `render_scene`.
The driver validates the Scene and glyph ids before dispatching primitives and transforms glyph outlines into device-pixel units with y pointing up.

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

The driver is deterministic: equal Scene, font set and options produce equal output.
Use the optional `serde` feature to make draw commands serializable for host bridges.

See [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/) and the [Scene format reference](https://lipen.github.io/mathwright/docs/reference/scene-format/).
