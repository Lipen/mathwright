---
title: "How to subset a math font and verify it"
description: "Bundled fonts are shipped unmodified."
---

Bundled fonts are shipped unmodified.
Hosts that want a smaller payload can subset a font with FontTools and verify the result against the golden corpus.

## License rule first

Latin Modern Math uses the GUST Font License and STIX Two Math uses the SIL Open Font License with Reserved Font Name "TM Math".
For STIX Two Math, the Open Font License forbids using the Reserved Font Name "TM Math" in a modified font. For Latin Modern Math, the GUST Font License requests renaming a modified font but does not legally require it, so use a distinct name such as `MathwrightLM-Subset`.
Rename the font family and full name in the `name` table using the reserved-name rule of the license.
Use a name such as `MathwrightLM-Subset`.
The verification step below checks layout behavior, not licensing.

## Subset with retained glyph ids

Scene glyph items store glyph ids.
Use `--retain-gids` so glyph ids match the full font and Scenes remain byte-identical.
Include combining accents and the plane-1 math alphabets, because stretchy accents and styled letters live there.

```sh
pyftsubset fonts/latinmodern-math.otf \
  --output-file=/tmp/mathwrightlm-Subset.otf \
  --retain-gids \
  --layout-features='*' \
  --glyph-names \
  --notdef-outline \
  --recommended-glyphs \
  --unicodes='U+0020-007E,U+00A0-024F,U+0300-036F,U+0370-03FF,U+2000-206F,U+20D0-20FF,U+2100-214F,U+2190-21FF,U+2200-22FF,U+2300-23FF,U+27C0-27EF,U+2A00-2AFF,U+1D400-1D7FF'
```

This subset keeps Latin, Greek, punctuation, combining accents, letterlike symbols, arrows, operators, delimiters, braces and all mathematical alphanumerics.

## Verify against the full font

`verify-font --corpus` lays out every top-level corpus formula with both fonts and compares postcard Scene bytes.

```sh
cargo run -p mathwright-cli -- verify-font /tmp/mathwrightlm-Subset.otf \
  --corpus tests/corpus --reference fonts/latinmodern-math.otf --json
```

The command exits with code 0 only when every formula matches.
The JSON report includes `subset_check.formulas`, `subset_check.matching` and `subset_check.mismatching`.
A mismatch means the subset dropped a glyph that layout needs, such as an accent attachment or a delimiter variant.

## What to include in a custom range?

- All ASCII literals, digits and punctuation used by your content.
- Greek blocks `U+0370-03FF`.
- Combining marks `U+0300-036F` and `U+20D0-20FF` for accents and vectors.
- Letterlike symbols `U+2100-214F` for `\mathbb`, `\ell`, `\hbar` and `\Re`.
- Arrows `U+2190-21FF` and operators `U+2200-22FF` and `U+2A00-2AFF`.
- Braces `U+2300-23FF` for `\overbrace` and `\underbrace`.
- Mathematical alphanumerics `U+1D400-1D7FF` for styled letters and digits.

## Verify the subset directly

```sh
cargo run -p mathwright-cli -- verify-font /tmp/mathwrightlm-Subset.otf
```

The report lists glyph count, plane-1 style coverage, `MATH` constants and vertical and horizontal constructions.

## Limits of this approach

`pyftsubset` keeps unknown tables such as `MATH` when glyph closure retains their glyphs.
Always rerun `verify-font --corpus` after changing the Unicode ranges or upgrading FontTools.
Subsets are a host optimization that keeps formula delivery compact.
