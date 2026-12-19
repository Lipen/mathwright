# mathwright-pdf

Path-only vector PDF backend for Mathwright.

`PdfBackend` and `render_pdf` emit each formula as filled glyph outlines, rectangles and stroked paths.
The PDF embeds no fonts and no text objects, uses fixed object order and contains no timestamps, so output is deterministic for a given Scene and options.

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

`PdfOptions` controls points per `em`, padding, default color, optional background, fixed page size, document title and coordinate precision.
When `page_size` is `None`, the page exactly wraps the formula plus padding.

See [export PDF](https://lipen.github.io/mathwright/how-to/export-pdf/) and [rendering targets](https://lipen.github.io/mathwright/explanation/rendering-targets/).
