# mathwright-svg

Self-contained SVG backend for Mathwright.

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

`SvgOptions` controls coordinate precision, the `<title>` source TeX, ARIA attributes, background color, `currentColor` inheritance and output mode.

See [rendering targets](https://lipen.github.io/mathwright/explanation/rendering-targets/).
