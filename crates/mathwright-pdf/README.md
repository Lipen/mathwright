# mathwright-pdf

Vector PDF backend for Mathwright with path-only default and opt-in text layer.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/formula-light.svg">
  <img src="../../website/assets/readme/formula-light.svg" alt="Rendered formula: sum of i squared from i equals 1 to n equals n times n plus 1 times 2n plus 1 over 6">
</picture>

`PdfBackend` and `render_pdf` emit each formula as filled glyph outlines, rectangles and stroked paths by default.
The default PDF embeds no fonts and no text objects, uses fixed object order and contains no timestamps, so output is deterministic for a given Scene and options.
With `PdfTextMode::Text`, the backend emits Type3 fonts and ToUnicode from `Scene.text_runs` for browser selection, copy and search without embedding font programs.

## Usage

```sh
cargo add mathwright-pdf
```

```rust
use mathwright_pdf::{PdfOptions, render_pdf};

let options = PdfOptions {
    pt_per_em: 24.0,
    ..PdfOptions::default()
};
let pdf = render_pdf(&scene, &fonts, &options)?;
```

`PdfOptions` controls points per `em`, padding, default color, optional background, fixed page size, document title, coordinate precision and PDF text mode.
When `page_size` is `None`, the page exactly wraps the formula plus padding.

See [export PDF](https://lipen.github.io/mathwright/docs/how-to/export-pdf/) and [rendering targets](https://lipen.github.io/mathwright/docs/explanation/rendering-targets/).
