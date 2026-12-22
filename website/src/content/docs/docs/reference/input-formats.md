---
title: "Input formats reference"
description: "Mathwright parses six input formats into one canonical MathIrDocument."
---

Mathwright parses six input formats into one canonical [`MathIrDocument`](../schemas/).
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
| `omml` | Supported | `OmmlFrontend` | Standalone OMML XML fragment subset `omml-subset/1` |
| `auto` | Explicit mode | `parse_auto` | Detects a format and reports the selected format |

`omml` also accepts the aliases `omml-xml` and `ooxml-math`.
Format selection is explicit in Rust through `InputFormat` and in the CLI through `--format`.
Auto detection is available only as the explicit `auto` mode.
Ambiguous auto input returns the stable error code `auto_format_ambiguous` instead of guessing.

Auto detection uses these rules.

| Input shape | Selected format |
|---|---|
| Starts with an `oMath` or `oMathPara` root in the OOXML Math namespace, after an optional XML declaration, comments or processing instructions | `omml` |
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
- `source_map` mirrors every IR node that carries a source span.
- `losses` contains the explicit `Loss` report.

Each frontend advertises a `FrontendCapabilities` value with supported versions, supported constructs, known unsupported constructs, unknown attribute policy, loss code vocabulary, default input byte limit and default depth limit.

`ParseOptions` currently carries the root `display` flag.
`InputLimits` enforces input bytes, parser recursion depth, IR node count, IR depth, source map entries and grid dimensions.
Frontends never allocate unbounded structures beyond these limits.

## Diagnostic and loss model

All frontend errors carry a stable `code`, a human message, an optional source `span`, an optional structured `path` and the selected `format`.
TeX syntax errors use `parse`, `invalid_argument` and `unsupported`, matching the core error codes.
Other formats use format-specific codes such as `ast_json_unknown_field`, `mathml_unknown_attribute`, `unicodemath_ambiguous`, `typst_unknown_name` or `omml_unsupported`.
Byte offsets refer to the original input buffer.
AST JSON, MathML and OMML paths use slash-separated JSON Pointer or element paths.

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

## TeX

The TeX frontend supports the practical subset documented in [the TeX reference](../tex-subset/).
Unknown commands and environments return `MathwrightError::Unsupported` with the command name and byte offset.
New TeX constructs preserve source spans in Math IR and source map entries.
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
The input schema version `ast-json/1` is independent of the Math IR schema version [`math-ir/1`](../schemas/).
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
| `mfrac` | `Fraction`, `linethickness="0"` sets `bar` to false, `displaystyle` sets `forced_display`, `scriptlevel` wraps `SizeMode`, and matching `numalign` and `denalign` set `Presentation.align` |
| `msqrt` | `Radical` without degree |
| `mroot` | `Radical` with degree |
| `msup`, `msub`, `msubsup` | `Scripts` with auto side placement |
| `munder`, `mover`, `munderover` | `Scripts`, `Over`, `Under` or `Accent` depending on base and attributes |
| `mtable`, `mtr`, `mtd` | `Grid` with matrix, array, cases or aligned kinds |
| `semantics`, `annotation` | `Group` with preserved `mathml.annotation` extension |
| `mstyle` | `Frame` for `mathbackground`, `SizeMode`, `Color` or `Style` |
| `mphantom` | `Phantom` |
| `mpadded` | `Smash` when zero height or depth attributes are present |
| `mmultiscripts` | `Attach` with postscript and prescript corner pairs, including `<none/>` and empty script slots |
| `menclose` | `Frame` for `box`, `Strike` for `updiagonalstrike`, `downdiagonalstrike` and both combined; `updowndiagonalstrike` remains a legacy alias for both |

Supported attributes are `mathvariant`, `displaystyle`, `scriptlevel`, `stretchy`, `symmetric`, `largeop`, `movablelimits`, `accent`, `accentunder`, `linethickness`, `columnalign`, `rowalign`, `numalign`, `denalign`, `fence`, `separator`, `lspace`, `rspace`, `form`, `width`, `height`, `depth`, `notation`, `encoding`, `display`, `mathcolor`, `mathbackground` and `xmlns`.
A matching `numalign` and `denalign` pair maps to fraction alignment, while a mismatched or single-sided attribute reports `dropped_attribute`.
Interior `<mo fence="true" stretchy="true">` children inside a fenced `<mrow>` become `Fenced` middle delimiters.
Unknown elements return `mathml_unknown_element`.
Unknown attributes return `mathml_unknown_attribute`.
Malformed XML, unknown entities and unsupported declarations return stable `mathml_*` codes with byte offsets.
Named line thicknesses return `approx_hint`, ignored row alignment or operator metadata return `dropped_attribute`.

## OMML subset

The OMML frontend parses one standalone XML fragment whose root is `m:oMath` or `m:oMathPara` in the OOXML Math namespace `http://schemas.openxmlformats.org/officeDocument/2006/math`.
The format id is `omml`, the subset version is `omml-subset/1` and `InputFormat::parse` also accepts `omml-xml` and `ooxml-math`.
Any prefix or a default namespace is accepted when the resolved namespace URI matches.
Namespace declarations on the root and nested elements are normalized without changing byte spans.
An XML declaration, whitespace, comments and processing instructions before or after the root are ignored.
DTD declarations, entity declarations, external entities and network access are rejected with `omml_unsupported`.
Malformed XML, mismatched closing tags, duplicate attributes and undeclared prefixes return `omml_syntax`.
A well-formed root in another namespace returns `omml_unsupported`.
A root in the OMML namespace that is not `oMath` or `oMathPara` returns `omml_invalid_structure`.
An `m:oMathPara` root sets `metadata.display` to `true`, while a bare `m:oMath` uses `ParseOptions.display`.
A paragraph may contain one `m:oMath`, and multiple `m:oMath` children are merged into one row with a `dropped_document_hint` loss.
Auto detection selects `omml` only for an unambiguous `oMath` or `oMathPara` root in the OMML namespace and never guesses `omml` for plain XML.

| OMML element | Math IR mapping |
|---|---|
| `m:oMath`, `m:oMathPara` | Root `Row`, `display` metadata and optional paragraph loss |
| `m:e`, `m:num`, `m:den`, `m:sub`, `m:sup`, `m:deg`, `m:fName`, `m:lim` | Argument `Row` with optional leading `m:argPr` loss and optional trailing `m:ctrlPr` hint |
| `m:r`, `m:t`, `m:rPr` | `Identifier`, `Number`, `Operator`, `LargeOperator`, `OperatorName` or `Text` with run styling |
| `m:f`, `m:fPr`, `m:num`, `m:den` | `Fraction` with `bar`, `skw`, `lin` and `noBar` behavior |
| `m:sSup`, `m:sSub`, `m:sSubSup`, `m:sPre` | `Scripts`, pre-script placement is reported as a loss |
| `m:rad`, `m:radPr`, `m:deg`, `m:degHide` | `Radical` with optional degree |
| `m:d`, `m:dPr`, `m:begChr`, `m:endChr`, `m:sepChr`, `m:grow` | `Fenced`, or `Grid` with `Matrix` delimiters around `m:m` |
| `m:nary`, `m:naryPr`, `m:chr`, `m:limLoc`, `m:subHide`, `m:supHide`, `m:grow` | `LargeOperator` and `Scripts` followed by the operand |
| `m:func`, `m:fName`, `m:limLow`, `m:limUpp`, `m:argPr` | Row of function name and operand, `Scripts` with forced limits or `Under` and `Over` |
| `m:acc`, `m:accPr`, `m:bar`, `m:barPr`, `m:groupChr`, `m:groupChrPr` | `Accent`, `Brace` for supported group characters |
| `m:box`, `m:borderBox`, `m:phant`, `m:phantPr` | Body, `Frame` or `Phantom`, with visual losses for extra properties |
| `m:m`, `m:mr`, `m:e` | `Grid` with `GridKind::Matrix` and optional `m:mcs` column alignments |
| `m:eqArr`, `m:e` | `Grid` with `GridKind::Aligned` and one cell per equation line |

Run properties map `m:sty` values `p`, `b`, `i` and `bi` to plain, bold, italic and bold italic styles. `m:scr` values `roman`, `script`, `fraktur`, `double-struck`, `sans-serif` and `monospace` map to `MathVariant` values, and combinations without an exact variant report `approximated_style`. `m:nor` and `m:lit` emit `Text` runs with bold, italic or monospace style. `m:brk`, `m:aln` and `m:ctrlPr` are reported as `dropped_document_hint`.
WordprocessingML `w:rPr` formatting inside an OMML run or property is accepted only as a `dropped_document_hint` loss.
Unknown attributes and visual properties that do not affect semantics are reported as `dropped_visual_property`.
Every produced IR node carries a byte span in the original XML when an element is present, and every span-bearing node has a matching source-map entry.
Unknown characters inside `m:t` return `omml_unsupported` instead of being guessed.

### OMML map-or-reject rules

| OMML element | Decision | Math IR mapping | Losses and errors |
|---|---|---|---|
| `m:groupChr` | Map for supported symbols and positions | `Accent` with `StretchAbove` or `StretchBelow` for brackets and shells, or `Brace` for curly braces in top or bottom position | Unknown `m:chr`, unsupported `m:pos` and unsupported `m:vertJc` return `omml_unsupported`, visual differences emit `dropped_visual_property` |
| `m:limLow` | Map | `Scripts` with `LimitsPlacement::Forced` and a subscript for operators, `Under` with the base role for ordinary bases | Wrong argument count returns `omml_invalid_structure`, visual hints emit `dropped_visual_property` |
| `m:limUpp` | Map | `Scripts` with `LimitsPlacement::Forced` and a superscript for operators, `Over` with the base role for ordinary bases | Same structure and loss rules as `m:limLow` |
| `m:bar` | Map | `Accent` with `Overline` for `pos="top"` and `Underline` for `pos="bot"` | Unknown `m:barPr/m:pos` returns `omml_invalid_property`, visual hints emit `dropped_visual_property` |
| `m:borderBox` | Map with explicit losses | `Frame` around the body | Padding, background, thickness and other visual properties outside `Frame` are recorded as `dropped_visual_property`, strike variants return `omml_unsupported` |
| `m:eqArr` | Map | `Grid` with `GridKind::Aligned`, each `m:e` becomes one row with one cell | Alignment and spacing properties such as `baseJc` emit `dropped_visual_property`, and wrong structure returns `omml_invalid_structure` |
| Unknown OMML element | Reject | None | `omml_unsupported` with a byte span and no guessing |

Fraction `m:type` maps `bar` to a rule, `noBar` to no rule, `skw` to a straight rule with a loss, and `lin` to a barless approximation with a loss.
N-ary `m:limLoc` defaults to `undOvr`; explicit `undOvr` forces above/below limits, explicit `subSup` suppresses them, and an omitted value uses automatic placement with `limits_default = true`, while hidden `m:subHide` and `m:supHide` remove the corresponding script.
Delimiter `begChr` and `endChr` accept empty values for invisible delimiters, and `grow="0"` selects a fixed-size delimiter.
Matrix `m:mcs` column counts and justifications populate `Grid.columns`, while spacing and placeholder hints emit losses.
Phantom `show` defaults to on, so an omitted `m:show` keeps the base visible as a group.
When `m:show` is off, no zero flags map to a hidden full-size `Phantom`, `zeroWid` alone maps to `PhantomMode::Vertical`, and both `zeroAsc` with `zeroDesc` map to `PhantomMode::Horizontal`.
The all-zero combination, partial vertical hiding and `transp` are approximated with explicit losses when Math IR cannot represent the exact dimensions.
Empty arguments, missing required children and wrong child order return `omml_invalid_structure`.
IR limit or validation failures return `resource_limit` with OMML context or `omml_ir_invalid`.
OMML diagnostics use the codes `omml_syntax`, `omml_invalid_structure`, `omml_unsupported`, `omml_invalid_property` and `omml_ir_invalid` with stage `input`, format `omml` and byte spans.
OMML loss codes are `dropped_visual_property`, `approximated_style` and `dropped_document_hint`.

## UnicodeMath subset

UnicodeMath is a compact input for chats, notes and model output.
The supported subset is documented below and is intentionally smaller than full UnicodeMath.

| Construct | Syntax | Math IR |
|---|---|---|
| ASCII letters | `x`, `abc` | Single-letter identifiers in italic, split unless a function name |
| Greek letters | `α`, `π` | Identifiers with normal variant |
| Digits | `1`, `2` | One `Number` node per digit |
| Binary and relation operators | `+`, `−`, `-`, `=`, `≤`, `→`, `×`, `·` | `Operator` with neutral role |
| Extension relation symbols | `≔`, `≕`, `∷` | `Operator` with `Relation` role from the built-in mathtools battery |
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
The format id is `typst-math` and the subset version is `typst-math-subset/3`.
Version 3 adds registry-bound relation symbols `≔`, `≕` and `∷` while keeping version 2 semantics.
It accepts an optional single outer `$...$` pair, where spaces inside the pair select display mode, and supports fractions, roots, scripts, primes, delimiters, matrices, vectors, cases, accents, brackets, shells, attachments, stretch, middle delimiters, cancel options, styles, colors, cramped sizes, grid options, text runs and aligned equations.
Option literals use the Typst `#` form such as `#true`, `#none`, `#left`, `#("[", "]")`, `#150%`, `#0.5em`, `#45deg`, `#red` and `#ff0000`.
Version 1 inputs remain valid with their previous semantics.
Unsupported Typst constructs fail with stable `typst_*` codes instead of silent loss.
See the [Typst math subset reference](../typst-math-subset/) for the complete function, option, symbol and error tables.

## Loss matrix

| Format | Loss class | Code | Trigger |
|---|---|---|---|
| `tex` | none | none | Unsupported constructs are hard errors |
| `ast-json` | none | none | Unknown fields are hard errors outside extensions |
| `mathml` | `approximated_hint` | `approx_hint` | Named `linethickness`, root `mathvariant` |
| `mathml` | `dropped_attribute` | `dropped_attribute` | `rowalign`, mismatched `numalign` or `denalign`, cell spans, unused `<mo>` hints |
| `unicodemath` | `approximated_hint` | `approx_hint` | ASCII aliases `<=`, `>=`, `!=`, `->`, `<-`, `=>` and `*` |
| `typst-math` | none | none | Unsupported constructs and options are hard errors |
| `omml` | `dropped_attribute` | `dropped_visual_property` | Unrepresented Office visual properties, attributes and hints such as fraction `lin` and `skw`, nary `grow`, matrix spacing, box and phantom properties |
| `omml` | `approximated_hint` | `approximated_style` | Run script and style combinations without an exact Math IR variant |
| `omml` | `dropped_attribute` | `dropped_document_hint` | `m:ctrlPr`, Word `w:rPr`, paragraph justification, merged `m:oMath` elements, run breaks and alignment hints |

## Conformance corpus and error corpus

The shared conformance corpus lives in `crates/mathwright-input/tests/conformance.rs`.
Each case links TeX, AST JSON, MathML, OMML and UnicodeMath inputs, compares normalized semantic trees and checks expected loss classes.
Typst math cases are checked against TeX reference cases in the same corpus.
OMML cases cover runs, fractions, scripts, radicals, delimiters, n-ary operators, functions, matrices and relations and verify that clean inputs have an empty loss report.
Normalization flattens single-child rows and ignores source spans, document metadata and extension maps.
The error corpus checks stable codes, stages, byte offsets and structured paths for every frontend.
Property tests feed arbitrary bytes to every frontend and verify that errors never panic and parsed documents always validate.
Fuzz targets `fuzz_parse`, `fuzz_parse_tex`, `fuzz_parse_ast_json`, `fuzz_parse_mathml`, `fuzz_parse_unicodemath`, `fuzz_parse_typst_math` and `fuzz_parse_omml` mirror the same contract.

## Limits

| Limit | Default | Applies to |
|---|---|---|
| `max_input_bytes` | 4096 | Raw input check before format parsing |
| `max_recursion_depth` | 64 | TeX parser recursion |
| `max_nodes` | 16384 | IR node count after parsing plus OMML element, attribute and text node budgets |
| `max_depth` | 64 | IR tree depth and XML, OMML, UnicodeMath or Typst nesting |
| `max_source_map_entries` | 4096 | Source map size |
| `max_grid_rows` | 128 | Grid rows |
| `max_grid_columns` | 128 | Grid columns |

Limit failures return code `resource_limit` with the limit name and configured value in structured details.
Hosts may lower limits through `Limits` in core and `InputLimits` in direct frontend calls.
