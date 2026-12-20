# mathwright-raster

tiny-skia raster backend for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

`RasterBackend` renders Scene v1 into an RGBA buffer with anti-aliasing and enforces explicit pixel limits.
Output is straight RGBA by default or premultiplied RGBA when requested for OpenHarmony `PixelMap` interop.
The optional `png` feature enables `encode_png`.

## Usage

```sh
cargo add mathwright-raster --features png
```

```rust
use mathwright_raster::{RasterBackend, RasterOptions, encode_png};
use mathwright_render::{RenderOptions, render_scene};

let options = RenderOptions {
    px_per_em: 24.0,
    ..RenderOptions::default()
};
let image = render_scene(
    &scene,
    &fonts,
    RasterBackend::new(RasterOptions::default()),
    &options,
)?;
let png = encode_png(&image)?;
```

`RasterOptions` accepts explicit width and height in pixels, a premultiplied flag, maximum dimension, maximum pixel count and maximum font size.
Rendering scale comes from `RenderOptions::px_per_em`.

See [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/).
