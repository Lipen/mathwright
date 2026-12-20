---
title: "Input formats reference"
description: "Mathwright parses five input formats into one canonical MathIrDocument."
---

Mathwright parses five input formats into one canonical `MathIrDocument`.
Every frontend implements the `Frontend` trait from `mathwright-input`.
The trait lives in a crate that depends only on `mathwright-ir` and serialization libraries.
Frontends never read fonts, layout, Scene or platforms.

## Format registry

| Format id | Status | Entry point | Notes |
|---|---|---|---|
| `tex` | Supported | `TexFrontend` | Reference input and conformance baseline |
| `ast-json` | Supported | `AstJsonFrontend` | Stable programmatic envelope around Math IR nodes |
| `mathml` | Supported | `MathMlFrontend` | Presentation MathML Core subset |
| `unicodemath` | Supported | `UnicodeMathFrontend` | Compact UnicodeMath and ASCII-compatible subset |
| `typst-math` | Supported | `TypstMathFrontend` | Typst math mode subset |
| `auto` | Explicit mode | `parse_auto` | Detects a format and reports the selected format |
| `omml` | Planned on demand | none | Not part of the public support matrix |

Format selection is explicit in Rust through `InputFormat` and in the CLI through `--format`.
Auto detection is available only as the explicit `auto` mode.
Ambiguous auto input returns the stable error code `auto_format_ambiguous` instead of guessing.

Auto detection uses these rules.

| Input shape | Selected format |
|---|---|
| Starts with `<math` or `<?xml` | `mathml` |
| Starts with `{` | `ast-json` |
| Starts and ends with a dollar-sign pair | `typst-math` |
| Starts with a supported Typst function call such as `sqrt(...)` or `root(...)` | `typst-math` |
| Contains a backslash control sequence | `tex` |
| Contains a UnicodeMath marker such as `√`, `■`, `∑`, `∫`, `²` or Greek letters | `unicodemath` |
| Anything else | `auto_format_ambiguous` |

## Frontend contract

`ParsedInput` contains the following fields.

- `format` reports the selected format.
- `document` is the validated canonical `MathIrDocument`.
- `diagnostics` contains structured diagnostics including loss warnings.
- `source_map` mirrors the document source map.
- `losses` contains the explicit `Loss` report.

Each frontend advertises a `FrontendCapabilities` value with supported versions, supported constructs, known unsupported constructs, unknown attribute policy, loss code vocabulary, default input byte limit and default depth limit.

`ParseOptions` currently carries the root `display` flag.
`InputLimits` enforces input bytes, parser recursion depth, IR node count, IR depth, source map entries and grid dimensions.
Frontends never allocate unbounded structures beyond these limits.

## Diagnostic and loss model

All frontend errors carry a stable `code`, a human message, an optional source `span`, an optional structured `path` and the selected `format`.
TeX syntax errors use `parse` and `unsupported`, matching the core error codes.
Other formats use format-specific codes such as `ast_json_unknown_field`, `mathml_unknown_attribute`, `unicodemath_ambiguous` or `typst_unknown_name`.
Byte offsets refer to the original input buffer.
AST JSON and MathML paths use slash-separated JSON Pointer or element paths.

Loss classes are fixed by the contract.

| Class | Meaning |
|---|---|
| `unsupported_construct` | Construct cannot be represented and is rejected |
| `dropped_attribute` | Recognized attribute is not represented in Math IR |
| `approximated_hint` | Hint or alias is replaced by a neutral approximation |
| `defaulted_style` | Missing style receives a deterministic default |
| `text_fallback` | Construct is reduced to text with an explicit warning |
| `extension_ignored` | Unknown extension is ignored according to format rules |

Unsupported constructs are errors by default.
A lossy approximation is allowed only with an explicit `Loss` entry and a warning diagnostic.
Each loss becomes a warning with stage `input`, severity `warning` and the input format id.

## TeX subset

The TeX frontend supports the practical subset documented in [the TeX subset reference](../tex-subset/).
Unknown commands and environments return `MathwrightError::Unsupported` with the command name and byte offset.
TeX macros, packages, file input and TeX programming primitives are explicitly unsupported.
The internal TeX parser AST stays private to the `mathwright-input` crate and never becomes public Math IR.

## AST JSON

AST JSON is a programmatic input, not an authoring syntax.
It wraps canonical Math IR nodes with an explicit input schema version.

```json
{
  "input_schema": "ast-json/1",
  "display": false,
  "expression": {
    "id": 0,
    "kind": { "type": "row", "children": [] }
  },
  "source_map": [],
  "diagnostics": [],
  "metadata": { "display": false },
  "extensions": {}
}
```

The envelope supports `input_schema`, optional `display`, required `expression`, optional `source_map`, optional `diagnostics`, optional `metadata` and optional `extensions`.
The input schema version `ast-json/1` is independent of the Math IR schema version `math-ir/1`.
All canonical Math IR semantic node kinds are accepted.
Node `presentation`, `span` and `extensions` fields are optional when omitted.
Unknown fields at the envelope, node, presentation, span or kind level return `ast_json_unknown_field` with a JSON path unless they live inside `extensions`.
Unsupported envelope versions return `ast_json_unsupported_version`.
Malformed JSON returns `ast_json_syntax` with a byte offset.

## MathML Core subset

The MathML frontend accepts presentation MathML Core elements and converts them into neutral Math IR nodes and presentation hints.
It does not implement CSS, JavaScript, DOM events, external resources, DTD entities or content MathML.

| Element | Mapping |
|---|---|
| `math` | Root `Row`, `display` metadata and root presentation hints |
| `mrow` | `Row`, fenced patterns become `Fenced`, `Grid` or binomial `Fraction` |
| `mi` | `Identifier`, multi-character normal `mi` becomes `OperatorName` |
| `mn` | `Number` |
| `mo` | `Operator`, `LargeOperator` or `Delimiter` |
| `mtext` | `Text` |
| `mspace` | `Space` |
| `mfrac` | `Fraction`, `linethickness="0"` sets `bar` to false |
| `msqrt` | `Radical` without degree |
| `mroot` | `Radical` with degree |
| `msup`, `msub`, `msubsup` | `Scripts` with auto side placement |
| `munder`, `mover`, `munderover` | `Scripts`, `Over`, `Under` or `Accent` depending on base and attributes |
| `mtable`, `mtr`, `mtd` | `Grid` with matrix, array, cases or aligned kinds |
| `semantics`, `annotation` | `Group` with preserved `mathml.annotation` extension |
| `mstyle` | `SizeMode`, `Color` or `Style` |
| `mphantom` | `Phantom` |
| `mpadded` | `Smash` when zero height or depth attributes are present |
| `menclose` | `Frame` for `box`, `Strike` for `updiagonalstrike` |

Supported attributes are `mathvariant`, `displaystyle`, `scriptlevel`, `stretchy`, `symmetric`, `largeop`, `movablelimits`, `accent`, `accentunder`, `linethickness`, `columnalign`, `rowalign`, `fence`, `separator`, `lspace`, `rspace`, `form`, `width`, `height`, `depth`, `notation`, `encoding`, `display`, `mathcolor` and `xmlns`.
Unknown elements return `mathml_unknown_element`.
Unknown attributes return `mathml_unknown_attribute`.
Malformed XML, unknown entities and unsupported declarations return stable `mathml_*` codes with byte offsets.
Named line thicknesses return `approx_hint`, ignored row alignment or operator metadata return `dropped_attribute`.

## UnicodeMath subset

UnicodeMath is a compact input for chats, notes and model output.
The supported subset is documented below and is intentionally smaller than full UnicodeMath.

| Construct | Syntax | Math IR |
|---|---|---|
| ASCII letters | `x`, `abc` | Single-letter identifiers in italic, split unless a function name |
| Greek letters | `α`, `π` | Identifiers with normal variant |
| Digits | `1`, `2` | One `Number` node per digit |
| Binary and relation operators | `+`, `−`, `-`, `=`, `≤`, `→`, `×`, `·` | `Operator` with neutral role |
| ASCII aliases | `<=`, `>=`, `!=`, `->`, `<-`, `=>`, `*` | Normalized symbol plus `approx_hint` loss |
| Grouping | `{a+b}` | Invisible grouping `Row` |
| Fractions | `{a+b}/c`, `a/b` | `Fraction` with bar, operands wrapped as rows |
| Scripts | `x_i^2`, `x^{n+1}`, `x₁²`, `x⁰⁻¹` | `Scripts`, Unicode superscript and subscript digits normalize to ASCII |
| Radicals | `√x`, `√(x+1)`, `√[3]{x}` | `Radical`, parenthesized radicand consumes grouping parentheses |
| Fences | `(a+b)`, `[a+b]`, `|x|` | `Fenced` with auto delimiters |
| Large operators | `∑`, `∏`, `∐`, `∫`, `∬`, `∭`, `∮` | `LargeOperator` |
| Function and limit words | `sin`, `cos`, `log`, `lim`, `max`, `det` and friends | `OperatorName` |
| Matrices | `■(a&b@c&d)` | `Grid` with `Matrix { left: '(', right: ')' }` |

`/` binds tighter than additive operators.
Chained fractions such as `a/b/c` return `unicodemath_ambiguous` and require explicit braces.
Division by `/` with an empty numerator or denominator returns `unicodemath_missing_operand`.
Unclosed braces, brackets, parentheses and matrices return `unicodemath_unclosed`.
TeX control sequences are rejected with `unicodemath_unsupported` and require explicit `--format tex`.
Unknown characters return `unicodemath_unknown_character` with a byte offset.
ASCII alias normalization emits `approx_hint` losses in the loss report and warning diagnostics.

## Typst math subset

Typst math is a closed subset of Typst math mode parsed directly into canonical Math IR without invoking the Typst compiler.
The format id is `typst-math` and the subset version is `typst-math-subset/1`.
It accepts an optional single outer `$...$` pair, where spaces inside the pair select display mode, and supports fractions, roots, scripts, primes, delimiters, matrices, vectors, cases, accents, braces, styles, sizes, text runs and aligned equations.
Option literals use the Typst `#` form such as `#true`, `#none`, `#left` and `#("[", "]")`.
Unsupported Typst constructs fail with stable `typst_*` codes instead of silent loss.
See the [Typst math subset reference](../typst-math-subset/) for the complete function, option, symbol and error tables.

## Loss matrix

| Format | Loss class | Code | Trigger |
|---|---|---|---|
| `tex` | none | none | Unsupported constructs are hard errors |
| `ast-json` | none | none | Unknown fields are hard errors outside extensions |
| `mathml` | `approximated_hint` | `approx_hint` | Named `linethickness`, root `mathvariant` |
| `mathml` | `dropped_attribute` | `dropped_attribute` | `rowalign`, cell spans, unused `<mo>` hints |
| `unicodemath` | `approximated_hint` | `approx_hint` | ASCII aliases `<=`, `>=`, `!=`, `->`, `<-`, `=>` and `*` |
| `typst-math` | none | none | Unsupported constructs and options are hard errors |

## Conformance corpus and error corpus

The shared conformance corpus lives in `crates/mathwright-input/tests/conformance.rs`.
Each case links TeX, AST JSON, MathML and UnicodeMath inputs, compares normalized semantic trees and checks expected loss classes.
Typst math cases are checked against TeX reference cases in the same corpus.
Normalization flattens single-child rows and ignores source spans, document metadata and extension maps.
The error corpus checks stable codes, stages, byte offsets and structured paths for every frontend.
Property tests feed arbitrary bytes to every frontend and verify that errors never panic and parsed documents always validate.
Fuzz targets `fuzz_parse`, `fuzz_parse_ast_json`, `fuzz_parse_mathml`, `fuzz_parse_unicodemath` and `fuzz_parse_typst_math` mirror the same contract.

## Limits

| Limit | Default | Applies to |
|---|---|---|
| `max_input_bytes` | 4096 | Raw input check before format parsing |
| `max_recursion_depth` | 64 | TeX parser recursion |
| `max_nodes` | 16384 | IR node count after parsing |
| `max_depth` | 64 | IR tree depth and XML, UnicodeMath or Typst nesting |
| `max_source_map_entries` | 4096 | Source map size |
| `max_grid_rows` | 128 | Grid rows |
| `max_grid_columns` | 128 | Grid columns |

Limit failures return code `resource_limit` with the limit name and configured value in structured details.
Hosts may lower limits through `Limits` in core and `InputLimits` in direct frontend calls.
