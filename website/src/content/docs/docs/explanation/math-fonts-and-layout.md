---
title: "How do math fonts drive layout?"
description: "Mathwright reads OpenType MATH data at runtime and uses explicit math and text font roles with a deterministic text fallback chain."
---

Mathwright does not ship a table of precomputed TeX metrics.
It reads the OpenType `MATH` table of every registered math font at runtime and derives box geometry from font data.
The core never searches system fonts and never loads fonts by itself.

## Why runtime MATH data?

Precomputed metric tables bake one font into the engine.
Runtime `MATH` access lets a host switch between Latin Modern Math, STIX Two Math or a custom subset without recompiling layout rules.
It also makes new fonts usable as soon as they contain valid `MATH`, `cmap` and outline tables.

## Constants in `em`

OpenType `MATH` constants are stored in font design units.
For example `AxisHeight`, `FractionRuleThickness`, `ScriptPercentScaleDown` and `RadicalRuleThickness` live in `MathConstants`.
Dividing by `unitsPerEm` turns design units into `em`, while percentage constants such as `ScriptPercentScaleDown` are divided by `100`.
Layout code only sees `em` values through `MathFontProvider::constant`.

## Glyph selection

Style mappings convert ASCII letters and digits to Unicode plane-1 mathematical alphanumerics.
Letterlike exceptions such as `\ell`, `\hbar` and `\mathbb{R}` use their dedicated code points.
The vocabulary layer returns `None` when a styled glyph is missing and layout falls back to the base style with a warning instead of looking for a system font.

Stretchy delimiters and radicals consult `MathVariants`.
Layout selects the first discrete variant tall enough for the target size and falls back to a `GlyphAssembly` when the variants are too small.
Assembly parts keep connector lengths and extender flags so extenders can repeat around the middle while connector overlaps keep joints tight.
A missing assembly or variant falls back to a scaled base glyph from the same font with a warning.

## Math and text font roles

Every registered font has a role, either `math` or `text`.
A math font must contain a valid `MATH` table, while a text font is shaped through HarfRust and does not need `MATH`.
`registerFont` or `register_math_font` registers a math font and `registerTextFont` or `register_text_font` registers a text font.
`setDefaultMathFont` selects the math font used for math layout, and `setDefaultTextFont` selects the primary font used by `\text{}`.
Explicit text selection accepts only text-role fonts.
`setDefaultTextFont` removes the selected font from the explicit fallback chain and preserves the order of the remaining chain.
`addTextFontFallback` appends a text font at the end of the chain when it is not already present.
`setTextFontFallbacks` replaces the chain with an explicit ordered list and rejects unknown ids, math fonts, duplicates and the current default text font.
`clearTextFontFallbacks` clears the chain.
Chain order is part of the font fingerprint and layout cache key, so any fallback change invalidates stale layout entries.
The `max_fonts` and `max_font_bytes` limits bound font registration and the chain.

## Text inside formulas

`\text{}` switches to text mode and is shaped with HarfRust using glyph advances, kerning and ligatures.
The string is segmented into HarfRust clusters under the primary text font.
A cluster whose shaping returns glyph id `0` is tried with the next font in the chain, preserving positions, kerning and ligatures within covered clusters.
Fallback works per cluster rather than per code point, so combining marks and composed characters are not split across fonts.
If no chain font covers a cluster, layout uses `.notdef` from the first available text font and emits a `text_missing_glyph` warning.
That warning carries the cluster code point, context `\text{}` and details with the cluster text and tried font ids, so a host can suggest which font to register.
The implicit fallback of `\text{}` to the math font applies only when no text font is selected.
An empty `\text{}` returns an empty box without warnings.
Each scene glyph item stores the selected font id, so text runs, PDF text extraction and reverse mapping keep working across a mixed chain.

## Missing glyphs

Math glyphs never fall back to the text chain or to another font.
A missing math glyph returns a fatal `MissingGlyph` error with font, glyph and context in its `details`.
Smooth cosmetic gaps such as a missing styled letter use a warning and base style.
`text_missing_glyph` is a layout warning for text and does not weaken the strict math-glyph rule.
This policy keeps output deterministic across machines and prevents subtle silent substitutions.

## Font introspection reports

One versioned report describes registered fonts without rendering.

- `fonts/1` is the font introspection report returned by `Engine::fonts_report()`, host `fonts()`, `mw_engine_fonts_json` and the `fonts` section of `inspect`.
  It contains `default_math_font_id`, `default_text_font_id`, the ordered `text_font_fallbacks` list and one entry per font with `id`, `name`, `role`, `has_math_table`, `fingerprint`, `units_per_em`, `glyph_count`, `code_point_count`, `variant_count`, `assembly_count`, `math_constants`, `coverage`, `in_text_fallback_chain` and `fallback_position`.
  Fields that do not apply to a font, such as `variant_count`, `assembly_count`, `math_constants` and `fallback_position`, are `null` instead of meaningless zero counts and empty math constants.

The report keeps deterministic order by font id and exposes enough information for a host to verify licenses, coverage and fallback order.

## Boxes and ink

Layout boxes carry width, ascent, descent and optional ink bounds.
Fractions, radicals, accents and matrix cells center content by ink when ink data exists.
Script anchors use script reach and italic correction where the font provides them.
Coordinates use `em` with y pointing up and the baseline at zero.
Glyph item sizes store the current script scale while outlines remain in font `em`.
Public `measurements/1` exposes `baseline` equal to `ascent` and populated `ink_bounds`.

## TeX spacing

Inter-atom spacing follows the TeX atom classes and the standard thin, medium and thick math units.
Unary and trailing binary operators are demoted to ordinary atoms before spacing is applied.
The table lives in `crates/mathwright-core/src/layout/mod.rs` and matches the standard TeX atom-spacing table.

## Line breaking

Mathwright lays out one formula at a time.
Opt-in `wrap-width` breaks only a root display row, greedily at top-level relations, binary operators and explicit spaces, and returns one multi-line Scene for every renderer. Wrapped lines are centered by default, with `wrap-align` selecting left alignment.
Inline paragraph composition still belongs to the host, which can place formula images or spans using `ascent` and `descent` metrics from `measurements/1`.
See [Compose formulas inside paragraphs](../../how-to/compose-formulas-in-paragraphs/) for web, Android, Apple, OpenHarmony and SkParagraph recipes.
See [the architecture](../architecture/) and the [TeX reference](../../reference/tex-subset/) for the surrounding contracts.
