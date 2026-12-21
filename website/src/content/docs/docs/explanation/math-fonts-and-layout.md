---
title: "How do math fonts drive layout?"
description: "Mathwright does not ship a table of precomputed TeX metrics."
---

Mathwright does not ship a table of precomputed TeX metrics.
It reads the OpenType `MATH` table of every registered font at runtime and derives box geometry from font data.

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

## Boxes and ink

Layout boxes carry width, ascent, descent and optional ink bounds.
Fractions, radicals, accents and matrix cells center content by ink when ink data exists.
Script anchors use script reach and italic correction where the font provides them.
Coordinates use `em` with y pointing up and the baseline at zero.
Glyph item sizes store the current script scale while outlines remain in font `em`.

## TeX spacing

Inter-atom spacing follows the TeX atom classes and the standard thin, medium and thick math units.
Unary and trailing binary operators are demoted to ordinary atoms before spacing is applied.
The table lives in `crates/mathwright-core/src/layout/mod.rs` and matches KaTeX `spacingData`.

## Text inside formulas

`\text{}` switches to text mode and is shaped with Harfrust using glyph advances, kerning and ligatures.
The default text font is the registered math font unless a host registers a separate text font.
Missing text glyphs become `.notdef` with a warning.

## Missing glyphs

Math glyphs never fall back to another font.
A missing math glyph returns `MissingGlyph`.
Smooth cosmetic gaps such as a missing styled letter use a warning and base style.
This policy keeps output deterministic across machines and prevents subtle silent substitutions.

## Line breaking

Mathwright lays out one formula at a time.
Line breaking and inline paragraph composition belong to the host, which can place formula images or spans using `ascent` and `descent` metrics.
See [the architecture](../architecture/) and [the TeX subset reference](../../reference/tex-subset/) for the surrounding contracts.
