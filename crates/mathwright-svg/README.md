# mathwright-svg

Self-contained SVG backend for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/integral-light.svg">
  <img src="../../website/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2">
</picture>

`SvgBackend` writes path-only SVG using only `<path>`, `<rect>`, `<title>` and plain attributes.
It emits no `<text>`, `@font-face`, CSS or external references, so viewers cannot substitute glyphs.
Items without an explicit color default to `fill="currentColor"`, and the backend adds `role="img"` and `aria-label` for accessibility.

## Usage

```sh
cargo add mathwright-svg
```

```rust
use mathwright_render::{RenderOptions, render_scene};
use mathwright_svg::{SvgBackend, SvgOptions};

let options = RenderOptions {
    px_per_em: 24.0,
    ..RenderOptions::default()
};
let svg = render_scene(
    &scene,
    &fonts,
    SvgBackend::new(SvgOptions::default()),
    &options,
)?;
```

`SvgOptions` controls coordinate precision, the `<title>` source TeX, ARIA attributes, background color, `ColorMode` and output mode.
`ColorMode::CurrentColor` is the default and emits `currentColor` for items without an explicit color, while `ColorMode::Resolved` uses `RenderOptions.default_color`.

See [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/).
