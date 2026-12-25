# mathwright-font

OpenType MATH font provider for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/styles-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/styles-light.svg">
  <img src="../../website/assets/readme/styles-light.svg" alt="Rendered formula: R to the n maps to C and f hat equals vector v">
</picture>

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
Text fonts have an explicit role and an ordered fallback chain managed with `set_default_text_font`, `add_text_font_fallback`, `set_text_font_fallbacks` and `clear_text_font_fallbacks`.
Shaping falls back per HarfRust cluster when a font returns `.notdef`, reports uncovered clusters as `text_missing_glyph`, and keeps the implicit math fallback only when no text font is selected.
The font set fingerprint covers registered bytes, names, defaults and fallback order so layout caches invalidate automatically.

See [math fonts and layout](https://lipen.github.io/mathwright/docs/explanation/math-fonts-and-layout/) and [verify font subsets](https://lipen.github.io/mathwright/docs/how-to/verify-font-subsets/).
