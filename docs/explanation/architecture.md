# Architecture

Mathwright separates typography from pixels.
TeX becomes an expression tree, the tree becomes a display list, and backends turn the display list into SVG or pixels.

```mermaid
flowchart LR
  Tex[TeX string] --> Parser[mathwright-core parser]
  Parser --> Expr[Expr IR]
  Expr --> Layout[Layout engine + LRU]
  Fonts[FontSet + MATH provider] --> Layout
  Layout --> Scene[Scene display list in em]
  Scene --> Svg[SVG backend]
  Scene --> Raster[tiny-skia raster backend]
  Scene --> Pdf[vector PDF backend]
  Scene --> Commands[sceneToCommands for Canvas]
  Expr --> MathML[MathML Core]
  Scene --> Serialize[postcard / JSON]
```

## Why a Scene in `em`

SVG and raster output both need glyph ids, rule rectangles and path geometry.
Scaling at render time keeps the layout cache independent of pixel size.
Color is stored only when an item overrides it, so recoloring a whole formula requires only a render option.
A Scene is deterministic because layout is a pure function of the TeX string, display mode, font fingerprint and `LAYOUT_VERSION`.

## Font layer

`mathwright-font` wraps `read-fonts` and `skrifa` for table access, cmap lookup, glyph outlines and OpenType `MATH` constants.
`harfrust` shapes text runs for `\text{}` and styles.
The provider exposes cmap, metrics and instructions to layout without leaking font crate types into core.

Styled letters map to Unicode plane-1 mathematical alphanumerics before glyph lookup.
When a font lacks a styled target, the vocabulary layer falls back to plain letters rather than substituting another font.

## Parser and limits

The parser is a hand-written recursive descent tokenizer with byte offsets on every diagnostic.
It produces an expression tree with explicit nodes for fractions, radicals, scripts, delimiters, environments, accents, styling and coloring.
Limits are checked during parsing and layout to bound depth, node count, input size and Scene item count.

## Layout

Layout traverses the expression tree and consults `MATH` constants for axis height, rule thickness, script scale and spacing.
Script nesting selects `ScriptPercentScaleDown` and `ScriptScriptPercentScaleDown` from the font.
Stretchy delimiters choose a discrete size variant when one is large enough, otherwise they assemble parts.
Radicals use the `MATH` radical rule thickness and vertical gap.
Environment cells are laid out independently and combined into columns, then placed according to alignment and stretchy delimiters.

## Backends

The SVG backend emits only `<path>`, `<rect>` and `<svg>` elements and never uses `<text>`.
Glyph outlines are converted to cubic or quadratic path strings with a cached `em` outline.
The raster backend rasterizes the same paths with tiny-skia and anti-aliases shapes before blending.
The pixel golden test fixes anti-aliasing and scanline behavior so refactors remain visually stable.
The PDF backend writes the same outline, rule and stroked path geometry into a path-only PDF content stream with a hand-built xref table.
Its output embeds no fonts, so formula geometry is independent of viewer font availability.

## Adapters

The C ABI, WASM and OHOS adapters are thin wrappers over the Rust engine.
They share error codes, limits and Scene semantics while adapting ownership and memory rules to each host.
The OHOS adapter adds ArkTS types, rawfile loading and PNG data URI helpers.
The web playground and desktop viewer exercise the same Scene and backend APIs for manual and automated verification.
