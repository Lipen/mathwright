---
title: Input formats reference
description: Compare TeX, Typst math, MathML Core, UnicodeMath and AST JSON inputs.
---

Mathwright parses five input formats into one canonical `MathIrDocument`.
Every frontend implements the `Frontend` trait from `mathwright-input` and never reads fonts, layout, Scene or platforms.

| Format | Format id | Entry point | Notes |
| --- | --- | --- | --- |
| TeX subset | `tex` | `TexFrontend` | Reference input and conformance baseline |
| Typst math subset | `typst-math` | `TypstMathFrontend` | Closed Typst math mode subset |
| AST JSON | `ast-json` | `AstJsonFrontend` | Versioned programmatic envelope |
| MathML Core | `mathml` | `MathMlFrontend` | Presentation MathML subset |
| UnicodeMath | `unicodemath` | `UnicodeMathFrontend` | Compact UnicodeMath and ASCII aliases |

Format selection is explicit in Rust through `InputFormat` and in the CLI through `--format`.
Explicit `auto` detection recognizes unambiguous markers and returns `auto_format_ambiguous` instead of guessing when two formats are plausible.

## Error contract

Frontend errors carry a stable `code`, a human message, an optional source `span`, an optional structured `path` and the selected `format`.
Byte offsets refer to the original input buffer.

| Code example | Meaning |
| --- | --- |
| `parse` | TeX syntax error |
| `unsupported` | TeX command outside the supported subset |
| `typst_unknown_name` | Unknown Typst function or symbol name |
| `typst_invalid_option` | Unsupported or invalid Typst option value |
| `resource_limit` | Input exceeded an active limit |

## Next step

The complete reference, including TeX and Typst math symbol tables, error details and loss matrices, moves into this section during the content migration.
