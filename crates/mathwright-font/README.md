# mathwright-font

OpenType MATH font provider for Mathwright.

The crate isolates every binary font format detail behind read-fonts, skrifa and harfrust.
It exposes glyph ids, `em` metrics, `MATH` constants, stretchy constructions, shaped text and typed `PathCmd` outlines to layout and renderers.
No system font fallback is used for math glyphs, and a missing glyph is reported as `MissingGlyph`.

## Usage

```sh
cargo add mathwright-font
```

```rust
use std::sync::Arc;
use mathwright_font::FontSet;

let mut fonts = FontSet::new();
let bytes: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
let id = fonts.register_math_font("lm-math", bytes)?;
fonts.set_default_math_font(id)?;
```

Register a text font with `register_text_font` to shape `\text{}` runs in prose fonts such as Noto Sans or a CJK face.
The font set fingerprint covers registered bytes, names and default selections so layout caches invalidate automatically.

See [math fonts and layout](https://lipen.github.io/mathwright/explanation/math-fonts-and-layout/) and [verify font subsets](https://lipen.github.io/mathwright/how-to/verify-font-subsets/).
