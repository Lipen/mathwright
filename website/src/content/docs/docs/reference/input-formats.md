---
title: "Input formats reference"
description: "Mathwright parses seven versioned input formats into one canonical MathIrDocument."
---

Mathwright parses seven input formats into one canonical [`MathIrDocument`](../schemas/).
Every frontend implements the `Frontend` trait from `mathwright-input`.
The trait lives in a crate that depends only on `mathwright-ir`, `mathwright-contract` and serialization libraries.
Frontends never read fonts, layout, Scene or platforms.

## Input identifiers and versions

Every input format has a stable identifier with the form `<format>/1`.
The version changes only when a syntax form is removed or changes meaning.
Adding a command, element or construct without changing existing meaning stays within `/1`.

| Format id | Version | Status | Entry point | Profile in capabilities |
|---|---|---|---|---|
| `tex` | `tex/1` | Supported | `TexFrontend` | `default, strict, all` |
| `ast-json` | `ast-json/1` | Supported | `AstJsonFrontend` | strict envelope with core Math IR nodes |
| `mathml` | `mathml/1` | Supported | `MathMlFrontend` | MathML Core subset |
| `unicodemath` | `unicodemath/1` | Supported | `UnicodeMathFrontend` | UnicodeMath and ASCII-compatible notation subset |
| `typst-math` | `typst-math/1` | Supported | `TypstMathFrontend` | Typst math subset |
| `omml` | `omml/1` | Supported | `OmmlFrontend` | standalone OMML subset |
| `asciimath` | `asciimath/1` | Supported | `AsciiMathFrontend` | MathJax and ASCIIMathML core subset |
| `auto` | explicit mode | Explicit mode | `parse_auto` | automatic detection |

`omml` also accepts the aliases `omml-xml` and `ooxml-math`.
`mathml` accepts the alias `mml`, `unicodemath` accepts `unicode-math`, `typst-math` accepts `typst`, and `asciimath` accepts `ascii-math` and `ascii_math`.
Format selection is explicit in Rust through `InputFormat`, in the CLI through `--format` and in host request options.
Every convenience API and the CLI default to `tex`, because TeX is the reference authoring input.
`auto` is used only when selected explicitly.
An explicit `format` never triggers auto-detection, and every parse result reports the selected format.
Format strings with suffixes such as `tex/2` or `typst-math/3` are rejected as unknown input formats. AST JSON reports version mismatches with `ast_json_unsupported_version`.

Auto detection probes formats in the fixed contract order `ast-json`, `mathml`, `omml`, `tex`, `typst-math`, `unicodemath`.
The first matching probe wins, and the result always contains the selected format.

| Probe order | Selected format | Rule |
|---|---|---|
| 1 | `ast-json` | Trimmed input starts with `{` |
| 2 | `mathml` | XML root element is `<math>` |
| 3 | `omml` | XML root element is `oMath` or `oMathPara` in the OOXML Math namespace |
| 4 | `tex` | Trimmed input contains a backslash control sequence |
| 5 | `typst-math` | Input is a `$...$` pair or starts with a supported Typst call such as `sqrt(...)` or `root(...)` |
| 6 | `unicodemath` | Input contains UnicodeMath markers, Greek letters or superscript characters |
| none | failure | Stable code `auto_format_ambiguous` with the list of attempted probes |

`asciimath` is explicit only and never participates in `auto` because expressions such as `(a+b)/c` or `x^2` cannot be distinguished from ordinary text without surprising false positives.

## Frontend contract

`ParsedInput` contains the following fields.

- `schema_version` is `parsed-input/1`.
- `format` reports the selected format identifier.
- `document` is the validated canonical `MathIrDocument`.
- `diagnostics` contains structured diagnostics, including loss warnings.
- `source_map` mirrors every IR node that carries a source span.

The Rust `ParsedInput` also keeps a derived `losses` vector for in-process callers, and that field is not serialized on the wire.
On the wire, every explicit loss is a warning `Diagnostic` with `details.loss` and optional top-level `path`.

Each frontend advertises a `FrontendCapabilities` value with supported versions, a named profile description, supported constructs, known unsupported constructs, unknown attribute policy, loss code vocabulary, default input byte limit and default depth limit.
These values appear in `capabilities.inputs` alongside the active format version.
TeX profiles `default`, `strict` and `all` are profiles of the single format version `tex/1`, not separate versions.
`ParseOptions` carries the root `display` flag, and request-scoped TeX preambles enter through shared request options.
`InputLimits` enforces input bytes, parser recursion depth, IR node count, IR depth, source map entries and grid dimensions.
Frontends never allocate unbounded structures beyond these limits.

## Semantic nodes and presentation

Math IR separates what a formula means from how it is displayed. `NodeKind` holds mathematical structure such as fractions, grids, fences, strikes, scripts, accents and text, while `Presentation` carries shared hints such as rule visibility and thickness, display style, gaps, stretch and shaping style. Style, size and color stay explicit nodes so inherited TeX style reaches layout in order.

Every semantic node with a source position carries a `span` and a matching `source_map` entry. `SourceIndex` converts a UTF-8 byte offset into a one-based line and Unicode scalar-value column.

## Diagnostic and loss model

All frontend errors use `diagnostic/1` with a stable `code`, `stage`, `severity`, `message`, optional byte `span`, optional 1-based `line` and `column`, optional `format` and `path`, and structured `details`.
Command, resource-limit and missing-glyph data live in `details`, including `command`, `limit_name`, `limit`, `actual`, `glyph_font`, `glyph_code_point` or `glyph_id` or `glyph_name`, and `context`.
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
A lossy approximation is allowed only with an explicit loss entry and a warning diagnostic.
The loss becomes a warning `Diagnostic` with stage `input`, severity `warning`, the selected `format`, `details.loss` set to the loss class and top-level `path` when a structured path exists.

## TeX

The TeX frontend accepts version `tex/1` and supports the practical subset documented in [the TeX reference](../tex-subset/).
The profile `default` enables selected `amsmath` and `mathtools` bindings, `strict` keeps only the base subset and `all` enables every built-in binding including opt-in declarations.
Unknown commands and environments return `MathwrightError::Unsupported` with the command name and byte offset.
New TeX constructs preserve source spans in Math IR and source map entries.
TeX macros, packages, file input and TeX programming primitives are explicitly unsupported.
Bounded preambles with `\newcommand`, `\renewcommand`, `\providecommand`, sequential `\def` parameters and `\DeclareMathOperator` are supplied through request options or the engine preamble.
The internal TeX parser AST stays private to the `mathwright-input` crate and never becomes public Math IR.

## AST JSON

AST JSON is a programmatic input with the strict schema `ast-json/1`.
It wraps canonical Math IR nodes in an envelope whose unknown fields at the envelope, node, presentation, span and kind levels are forbidden unless they live inside `extensions`.

```json
{
  "input_schema": "ast-json/1",
  "display": false,
  "expression": {
    "id": 0,
    "kind": {
      "type": "fraction",
      "numerator": {
        "id": 1,
        "kind": { "type": "identifier", "text": "a", "variant": "normal", "role": "ordinary" }
      },
      "denominator": {
        "id": 2,
        "kind": { "type": "identifier", "text": "b", "variant": "normal", "role": "ordinary" }
      }
    },
    "presentation": { "bar": true }
  },
  "source_map": [],
  "diagnostics": [],
  "metadata": { "display": false },
  "extensions": {}
}
```

The envelope requires `input_schema` and `expression` and supports optional `display`, `source_map`, `diagnostics`, `metadata` and `extensions`.
`display` is a boolean or `null` in the strict schema.
Every node requires `id` and `kind` and accepts optional `presentation`, `span` and `extensions`.
Presentation hints use the shared `Presentation` fields listed above.
Unsupported envelope versions return `ast_json_unsupported_version`.
Unknown fields return `ast_json_unknown_field` with a JSON path, and malformed JSON returns `ast_json_syntax` with a byte offset.
The input schema version `ast-json/1` is independent of the Math IR schema version [`math-ir/1`](../schemas/).

## MathML Core subset

The MathML frontend accepts presentation MathML Core elements and converts them into neutral Math IR nodes and presentation hints.
It does not implement CSS, JavaScript, DOM events, external resources, DTD entities or content MathML.

| Element | Mapping |
|---|---|
| `math` | Root `Row`, `display` metadata and root presentation hints |
| `mrow` | `Row`, fenced patterns become `Fenced`, `Grid` or binomial `Fenced(Fraction)` |
| `mi` | `Identifier`, multi-character normal `mi` becomes `OperatorName` |
| `mn` | `Number` |
| `mo` | `Operator`, `LargeOperator` or `Delimiter` |
| `mtext` | `Text` |
| `mspace` | `Space` |
| `mfrac` | `Fraction` with `Presentation.bar`, `Presentation.thickness` and `Presentation.display`, scriptlevel wraps `SizeMode`, and matching `numalign` and `denalign` set `Presentation.align` |
| `msqrt` | `Radical` without degree |
| `mroot` | `Radical` with degree |
| `msup`, `msub`, `msubsup` | `Scripts` with auto side placement |
| `munder`, `mover`, `munderover` | `Scripts`, `Over`, `Under` or `Accent` depending on base and attributes |
| `mtable`, `mtr`, `mtd` | `Grid` with matrix, array, cases or aligned kinds and `Presentation` gaps |
| `semantics`, `annotation` | `Group` with preserved `mathml.annotation` extension |
| `mstyle` | `Frame` for `mathbackground`, `SizeMode`, `Color` or `Style` |
| `mphantom` | `Phantom` |
| `mpadded` | `Smash` when zero height or depth attributes are present |
| `mmultiscripts` | `Attach` with postscript and prescript corner pairs, including `<none/>` and empty script slots |
| `menclose` | `Frame` for `box`, `Strike` for `updiagonalstrike`, `downdiagonalstrike` and both combined, and `updowndiagonalstrike` as a legacy alias for both |

Supported attributes are `mathvariant`, `displaystyle`, `scriptlevel`, `stretchy`, `symmetric`, `largeop`, `movablelimits`, `accent`, `accentunder`, `linethickness`, `columnalign`, `rowalign`, `numalign`, `denalign`, `fence`, `separator`, `lspace`, `rspace`, `form`, `width`, `height`, `depth`, `notation`, `encoding`, `display`, `mathcolor`, `mathbackground` and `xmlns`.
A matching `numalign` and `denalign` pair maps to fraction alignment, while a mismatched or single-sided attribute reports `dropped_attribute`.
Interior `<mo fence="true" stretchy="true">` children inside a fenced `<mrow>` become `Fenced` middle delimiters.
Unknown elements return `mathml_unknown_element`.
Unknown attributes return `mathml_unknown_attribute`.
Malformed XML, unknown entities and unsupported declarations return stable `mathml_*` codes with byte offsets.
Named line thicknesses return `approx_hint`, and ignored row alignment or operator metadata return `dropped_attribute`.

## OMML subset

The OMML frontend parses one standalone XML fragment whose root is `m:oMath` or `m:oMathPara` in the OOXML Math namespace `http://schemas.openxmlformats.org/officeDocument/2006/math`.
The format id is `omml`, the version is `omml/1`, and `InputFormat::parse` also accepts `omml-xml` and `ooxml-math`.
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
| `m:f`, `m:fPr`, `m:num`, `m:den` | `Fraction` with rule, thickness and display hints in `Presentation`, and explicit losses for unsupported bar forms |
| `m:sSup`, `m:sSub`, `m:sSubSup`, `m:sPre` | `Scripts`, pre-script placement is reported as a loss |
| `m:rad`, `m:radPr`, `m:deg`, `m:degHide` | `Radical` with optional degree |
| `m:d`, `m:dPr`, `m:begChr`, `m:endChr`, `m:sepChr`, `m:grow` | `Fenced`, or `Grid` with matrix delimiters around `m:m` |
| `m:nary`, `m:naryPr`, `m:chr`, `m:limLoc`, `m:subHide`, `m:supHide`, `m:grow` | `LargeOperator` and `Scripts` followed by the operand |
| `m:func`, `m:fName`, `m:limLow`, `m:limUpp`, `m:argPr` | Row of function name and operand, `Scripts` with forced limits or `Under` and `Over` |
| `m:acc`, `m:accPr`, `m:bar`, `m:barPr`, `m:groupChr`, `m:groupChrPr` | `Accent`, `Brace` for supported group characters |
| `m:box`, `m:borderBox`, `m:phant`, `m:phantPr` | Body, `Frame` or `Phantom`, with visual losses for extra properties |
| `m:m`, `m:mr`, `m:e` | `Grid` with `GridKind::Matrix` and optional `m:mcs` column alignments |
| `m:eqArr`, `m:e` | `Grid` with `GridKind::Aligned` and one cell per equation line |

Run properties map `m:sty` values `p`, `b`, `i` and `bi` to plain, bold, italic and bold italic styles.
`m:scr` values `roman`, `script`, `fraktur`, `double-struck`, `sans-serif` and `monospace` map to `MathVariant` values, and combinations without an exact variant report `approximated_style`.
`m:nor` and `m:lit` emit `Text` runs with bold, italic or monospace style through `Presentation.text_style`.
`m:brk`, `m:aln` and `m:ctrlPr` are reported as `dropped_document_hint`.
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

Fraction `m:type` maps `bar` to `Presentation.bar = true`, `noBar` to `Presentation.bar = false`, `skw` to a straight rule with a loss, and `lin` to a barless approximation with a loss.
N-ary `m:limLoc` defaults to `undOvr`, explicit `undOvr` forces above or below limits, explicit `subSup` suppresses them, and an omitted value uses automatic placement with `limits_default = true`, while hidden `m:subHide` and `m:supHide` remove the corresponding script.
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

UnicodeMath accepts version `unicodemath/1` as a compact input for chats, notes and model output.
The supported subset is documented below and is intentionally smaller than full UnicodeMath.

| Construct | Syntax | Math IR |
|---|---|---|
| ASCII letters | `x`, `abc` | Single-letter identifiers in italic, split unless a function name |
| Greek letters | `α`, `π` | Lowercase identifiers are italic, uppercase are upright |
| Digits | `1`, `2` | One `Number` node per digit |
| Binary and relation operators | `+`, `−`, `-`, `=`, `≤`, `→`, `×`, `·` | `Operator` with neutral role |
| Extension relation symbols | `≔`, `≕`, `∷` | `Operator` with `Relation` role from the built-in mathtools battery |
| ASCII aliases | `<=`, `>=`, `!=`, `->`, `<-`, `=>`, `*` | Normalized symbol plus `approx_hint` loss |
| Grouping | `{a+b}` | Invisible grouping `Row` |
| Fractions | `{a+b}/c`, `a/b` | `Fraction` with `Presentation.bar = true`, operands wrapped as rows |
| Scripts | `x_i^2`, `x^{n+1}`, `x₁²`, `x⁰⁻¹` | `Scripts`, Unicode superscript and subscript digits normalize to ASCII |
| Radicals | `√x`, `√(x+1)`, `√[3]{x}` | `Radical`, parenthesized radicand consumes grouping parentheses |
| Fences | `(a+b)`, `[a+b]`, `\|x\|` | `Fenced` with auto delimiters |
| Large operators | `∑`, `∏`, `∐`, `∫`, `∬`, `∭`, `∮` | `LargeOperator` |
| Function and limit words | `sin`, `cos`, `log`, `lim`, `max`, `det` and friends | `OperatorName` |
| Matrices | `■(a&b@c&d)` | `Grid` with `GridKind::Matrix` |

`/` binds tighter than additive operators.
Chained fractions such as `a/b/c` return `unicodemath_ambiguous` and require explicit braces.
Division by `/` with an empty numerator or denominator returns `unicodemath_missing_operand`.
Unclosed braces, brackets, parentheses and matrices return `unicodemath_unclosed`.
TeX control sequences are rejected with `unicodemath_unsupported` and require explicit `--format tex`.
Unknown characters return `unicodemath_unknown_character` with a byte offset.
ASCII alias normalization emits `approx_hint` warning diagnostics with `details.loss = "approximated_hint"`.

## AsciiMath subset

AsciiMath accepts version `asciimath/1` as a practical MathJax and ASCIIMathML core subset parsed directly into canonical Math IR.
The format is explicit only and is never selected by `auto` because expressions such as `(a+b)/c` or `x^2` cannot be distinguished from ordinary text.
Unknown alphabetic words split into single-letter italic identifiers with an `identifier_split` warning, matching MathJax variable behavior instead of inventing new names.
The subset is intentionally smaller than the full JavaScript ASCIIMathML parser and unsupported constructs fail with stable `asciimath_*` codes.

| Construct | Syntax | Math IR |
|---|---|---|
| Identifiers and numbers | `x`, `ab`, `2.5` | Italic single-letter identifiers, split letter words, one `Number` node per numeric literal |
| Greek names | `alpha`, `pi`, `Gamma`, `Omega` | Lowercase identifiers are italic, uppercase are upright |
| Operators and relations | `+`, `-`, `*`, `**`, `***`, `xx`, `-:`, `+-`, `//`, `\\`, `setminus`, `<=`, `>=`, `!=`, `->`, `=>`, `<=>`, `in`, `sub`, `prop` | `Operator` with neutral binary or relation role |
| Fences | `(a+b)`, `[a+b]`, `{a+b}`, `\|x\|`, `\|\|x\|\|`, `(:x:)`, `<<x>>`, `{:(a,b):}` | `Fenced` with visible or invisible delimiters |
| Fractions | `(a+b)/c`, `{a+b}/c`, `frac(a+b)(c)`, `binom(n)(k)` | `Fraction` with a bar or fenced barless binomial |
| Radicals | `sqrt(x^2+1)`, `root(3)(x)` | `Radical` with optional degree |
| Scripts and primes | `x_i^2`, `sum_(i=1)^n`, `f''(x)` | `Scripts` with subscripts, superscripts or prime rows |
| Large operators | `sum`, `prod`, `coprod`, `int`, `iint`, `iiint`, `oint` | `LargeOperator` with limits defaults |
| Function names | `sin`, `cos`, `tan`, `log`, `ln`, `lim`, `max`, `min`, `det`, `gcd`, `mod` | `OperatorName` |
| Spacing | `quad`, `qquad` | `Space` nodes of 1em and 2em |
| Matrices and vectors | `[[a,b],[c,d]]`, `((a,b),(c,d))`, `((a),(b))`, `[[a,b,\|,c],[d,e,\|,f]]` | `Grid` matrix with optional vertical bar augmentation |
| Cases | `{(x, x >= 0),(-x, x < 0):}` | `Grid` with `Cases` kind |
| Accents and braces | `hat(x)`, `bar(x)`, `vec(v)`, `tilde(x)`, `dot(x)`, `ddot(x)`, `ul(x)`, `overarc(x)`, `obrace(a+b)`, `ubrace(c)` | `Accent` and `Brace` nodes |
| Annotations | `overset(x)(=)`, `underset(y)(~)`, `stackrel(a)(b)` | `Over` and `Under` nodes |
| Text and styling | `text(hello world)`, `"hello"`, `bb "Ab"`, `bbb "R"`, `cc "F"`, `tt "x"`, `fr "g"`, `sf "A"` | `Text`, `Style` and `Identifier` nodes |
| Color and cancellation | `color(red)(x+1)`, `color(#2563eb)(y)`, `cancel(x)` | `Color` and `Strike` nodes |
| Delimiter commands | `abs(x)`, `norm(x)`, `floor(x)`, `ceil(x)` | `Fenced` with absolute, norm, floor or ceiling delimiters |
| Extension relations | `a coloneqq b`, `a eqqcolon b`, `a dblcolon c`, `≔`, `≕`, `∷` | `Operator` with `Relation` role from the shared mathtools battery |

Parentheses, brackets and braces used as an operand of a fraction, radical, annotation, accent or unary command are grouping and are removed from the IR.
Binary fraction, radical, annotation and style commands accept a parenthesized group or a single following primary as each operand.
A chain such as `a/b/c` requires explicit grouping and fails with `asciimath_ambiguous`.
Unknown characters fail with `asciimath_unknown_character`.
Unbalanced delimiters fail with `asciimath_unclosed`.
Missing operands fail with `asciimath_missing_operand`.
Duplicate scripts fail with `asciimath_duplicate_script`.
Matrices with empty cells or inconsistent augmentation bars fail with `asciimath_invalid_matrix`.
Unsupported MathJax helpers such as `id()` and `class()` fail with `asciimath_unsupported`.
Color commands accept the basic CSS named colors and `#RGB`, `#RRGGBB` or `#RRGGBBAA` hex literals and fail with `asciimath_invalid_color` otherwise.
Unknown alphabetic words split with an `identifier_split` warning diagnostic whose `details.loss` is `approximated_hint`.
All AsciiMath diagnostics carry stage `input`, format `asciimath` and byte spans in the original input.
IR limit or validation failures return `resource_limit` with AsciiMath context or `asciimath_ir_invalid`.

## Typst math subset

Typst math accepts version `typst-math/1` as a closed subset of Typst math mode parsed directly into canonical Math IR without invoking the Typst compiler.
The parser accepts an optional single outer `$...$` pair, where spaces inside the pair select display mode, and supports fractions, roots, scripts, primes, delimiters, matrices, vectors, cases, accents, brackets, shells, attachments, stretch, middle delimiters, cancel options, styles, colors, cramped sizes, grid options, text runs and aligned equations.
Built-in mathtools relation symbols `≔`, `≕` and `∷` are accepted through the shared extension registry.
Option literals use the Typst `#` form such as `#true`, `#none`, `#left`, `#("[", "]")`, `#150%`, `#0.5em`, `#45deg`, `#red` and `#ff0000`.
Unsupported Typst constructs fail with stable `typst_*` codes instead of silent loss.
See the [Typst math subset reference](../typst-math-subset/) for the complete function, option, symbol and error tables.


## Text export

`mathwright-core` exports any valid `MathIrDocument` to deterministic single-line TeX, UnicodeMath or OMML text without fonts, files, network access or layout.
Text export starts from canonical Math IR.
A host that reads a formula from a screenshot, scan or photo uses a separate recognition layer and then passes the recognized notation through a Mathwright frontend.
`to_tex_document(document, &TextExportOptions { display })`, `to_unicode_math_document(document, &TextExportOptions { display })` and `to_omml_document(document, &TextExportOptions { display })` return `TextExport` with `text`, `format` and ordered `losses`, and each loss contains a stable `code`, the originating `node_id` and a message.
The facade re-exports the writers and types, and the CLI exposes them as `mathwright export --to tex|unicodemath|omml` where `--from` is an alias of `--format`.
`TextExportOptions.display` is a document-mode hint. OMML wraps display output in `m:oMathPara`, while TeX and UnicodeMath do not add wrappers or change node order.
TeX output uses only commands accepted by the default `tex/1` profile, UnicodeMath output uses only syntax accepted by `unicodemath/1`, and OMML output is a standalone single-line `m:oMath` or `m:oMathPara` fragment in the OOXML Math namespace with WordprocessingML run colors.
OMML export keeps fractions, radicals, scripts, n-ary operators, functions, limits, matrices, equation arrays, accents, boxes, frames, phantoms and run styles as native Office Math, while approximations and dropped hints become explicit loss entries.
OMML input ignores WordprocessingML `w:rPr` colors as `dropped_document_hint`, so color survives in Word while reimporting through the OMML subset drops it with that input diagnostic.
Every valid document produces text that parses back through the target frontend, and equal IR with equal options produces byte-identical text and losses.
Large OMML exports are more verbose than TeX, so reimporting them may require a higher `max_input_bytes` limit.

| Group | Codes | Meaning |
|---|---|---|
| Presentation and structure | `extensions_ignored`, `cramped_ignored`, `scale_ignored`, `variant_approx`, `root_row_wrapped`, `argument_grouped`, `group_flattened` | Extensions, cramped style, arbitrary scale and variant names have no exact TeX spelling. A root or argument row gains grouping where TeX requires it. |
| Class and operator names | `role_wrapped`, `role_fence_approx`, `role_operator_unsupported`, `operator_name_role_wrapped`, `large_operator_as_operator`, `over_role_wrapped`, `under_role_wrapped` | Non-default roles use a TeX class command or report the missing `\mathop` class. Fence roles use `\mathopen`, and standalone integral or sum operators use a class wrapper because TeX commands always parse as `LargeOperator`. |
| Tokens | `identifier_split`, `identifier_as_number`, `identifier_as_symbol`, `identifier_as_text`, `number_split`, `minus_normalized`, `operator_split`, `operator_as_text`, `symbol_as_text` | Multi-character or unsupported tokens are split, normalized to TeX glyph classes or emitted as text with a stable name. |
| Fractions | `fraction_align_forces_display`, `fraction_align_dropped`, `fraction_thickness_normalized`, `fraction_bar_approx` | Alignment, thickness and rule visibility map to `\cfrac` or `\genfrac` with the closest compatible presentation. |
| Fences and grids | `fenced_delimiter_size_ignored`, `middle_delimiter_dropped`, `matrix_delimiters_wrapped`, `grid_augment_ignored`, `grid_gap_ignored`, `grid_columns_ignored`, `grid_columns_defaulted`, `grid_columns_padded`, `cases_reverse_ignored`, `alignedat_columns_approx`, `delimiter_as_operator`, `delimiter_horizontal_ignored`, `delimiter_role_ignored`, `delimiter_size_approx` | Delimiter sizes, middle gaps, column alignments, augmentation lines and reversed cases use the nearest TeX environment or explicit fallback. |
| Ornaments and spacing | `accent_approx`, `accent_below_approx`, `accent_scale_ignored`, `brace_annotation_as_script`, `strike_geometry_ignored`, `frame_dropped`, `frame_padding_ignored`, `frame_split`, `space_approx`, `space_decomposed`, `stretchy_arrow_approx`, `attach_as_over_under`, `attach_corners_approximated`, `limits_default_approx`, `large_operator_approx`, `text_style_partial` | Visual decoration, padding, diagonal geometry, arbitrary spacing, corner attachments and combined text styles fall back to supported commands with explicit notes. |

| Group | Codes | Meaning |
|---|---|---|
| Presentation and structure | `extensions_ignored`, `cramped_ignored`, `color_ignored`, `presentation_size_ignored`, `presentation_variant_ignored`, `style_ignored`, `size_mode_ignored`, `role_ignored`, `role_override_ignored`, `group_ignored`, `root_row_wrapped` | UnicodeMath has no color, style switch, size, class or semantic grouping syntax, so the wrapper is removed and noted. |
| Tokens and text | `identifier_split`, `identifier_as_name`, `identifier_as_number`, `identifier_as_operator`, `identifier_variant_ignored`, `number_split`, `number_variant_ignored`, `minus_normalized`, `operator_split`, `operator_as_identifier`, `operator_role_ignored`, `operator_variant_ignored`, `symbol_as_name`, `text_flattened`, `text_style_ignored`, `text_symbol_as_name` | Characters and formatting outside the UnicodeMath alphabet, digits and operator set become documented names or flattened text tokens. |
| Fractions, radicals and scripts | `fraction_bar_ignored`, `fraction_layout_ignored`, `fraction_row_wrapped`, `radical_row_wrapped`, `radical_degree_row`, `script_argument_grouped`, `script_base_grouped`, `limits_ignored` | UnicodeMath fractions always draw a bar, radical operands and script arguments have fixed row grouping, and limits placement is deduced by the parser. |
| Fences and grids | `delimiter_as_name`, `delimiter_as_operator`, `delimiter_size_ignored`, `fenced_body_row`, `fenced_delimiter_approx`, `fenced_delimiter_size_ignored`, `fenced_delimiters_dropped`, `fenced_middle_as_operator`, `grid_augment_ignored`, `grid_cell_row`, `grid_columns_ignored`, `grid_gap_ignored`, `grid_kind_approx`, `grid_reverse_ignored`, `grid_trailing_empty_row` | Only `()`, `[]` and `||` fences and a parenthesized matrix exist. Other delimiters, middle bars and grid variants use fallback tokens. |
| Operators and callbacks | `large_operator_as_name`, `large_operator_as_operator`, `limits_default_ignored`, `operator_name_as_identifiers`, `operator_name_role_ignored`, `operator_parens_fenced` | Bare operator words are limited to the recognized function and limit list, paired literal parentheses become a fenced group, and standalone large-operator glyphs reparse as `LargeOperator`. |
| Decoration and notation | `accent_as_notation`, `accent_scale_ignored`, `attach_as_notation`, `brace_as_notation`, `frame_ignored`, `lap_ignored`, `middle_delimiter_dropped`, `over_as_script`, `phantom_as_notation`, `smash_as_notation`, `space_ignored`, `stretchy_arrow_as_script`, `strike_as_notation`, `under_as_script` | Accents, attachments, braces, frames, phantom and smash use readable `{name}{...}` notation, superscript or subscript fallback, or the nearest supported script. |

OMML export uses the following loss codes.

| Group | Codes | Meaning |
|---|---|---|
| Structure and hints | `extensions_ignored`, `cramped_ignored`, `display_hint_ignored`, `script_level_ignored`, `size_hint_ignored`, `stretch_hint_ignored`, `limits_hint_ignored`, `bar_hint_ignored`, `align_hint_ignored`, `thickness_hint_ignored`, `delimiter_size_ignored`, `delimiter_horizontal_ignored`, `text_style_ignored`, `size_mode_ignored`, `group_flattened`, `role_ignored`, `role_override_ignored` | Extensions, per-node presentation hints, size-mode switches, semantic groups and explicit role overrides have no exact OMML spelling and are flattened or noted. |
| Tokens and styles | `identifier_split`, `identifier_approx`, `number_approx`, `operator_split`, `operator_approx`, `operator_role_ignored`, `operator_name_approx`, `large_operator_approx`, `limits_default_ignored`, `limits_mode_approx`, `variant_approx`, `color_alpha_ignored`, `literal_as_text`, `invalid_char_replaced`, `empty_text_ignored`, `space_approx` | Unsupported glyphs fall back to preserved normal-text runs, multi-letter normal identifiers split into runs, color alpha drops to RGB, Calligraphic approximates Script, and explicit spaces become normal-text spaces. |
| Fractions, radicals and scripts | `empty_degree_approx`, `empty_scripts_ignored`, `limits_forced_approx`, `limits_suppressed_ignored` | Empty degrees and empty scripts collapse, and forced or suppressed limits on bases without native OMML limit or n-ary representation use side scripts. |
| Fences and grids | `fenced_delimiter_size_approx`, `middle_delimiter_approx`, `middle_delimiter_as_operator`, `delimiter_as_operator`, `delimiter_role_ignored`, `grid_kind_approx`, `grid_augment_ignored`, `grid_gap_ignored`, `grid_columns_ignored`, `grid_reverse_ignored`, `grid_empty_approx` | Delimiter scaling and middle delimiters use the closest `m:d` behavior, standalone delimiters become runs, and array, cases, aligned and augmented grids approximate their TeX kinds with OMML matrices or equation arrays. |
| Decoration and annotation | `accent_approx`, `accent_scale_ignored`, `brace_annotation_approx`, `frame_style_ignored`, `strike_ignored`, `strike_geometry_ignored`, `smash_ignored`, `lap_ignored`, `stretchy_arrow_approx`, `attach_approx`, `over_as_limit`, `under_as_limit` | Below, scaled, stretched or annotated decorations use the nearest accent, brace, border, limit or pre/post script wrapper. Border background, padding and disabled borders are noted, and diagonal strikes, smash and zero-width laps flatten to their bodies. |

## Loss matrix

| Format | Loss class | Code | Trigger |
|---|---|---|---|
| `tex` | none | none | Unsupported constructs are hard errors |
| `ast-json` | none | none | Unknown fields are hard errors outside extensions |
| `mathml` | `approximated_hint` | `approx_hint` | Named `linethickness`, root `mathvariant` |
| `mathml` | `dropped_attribute` | `dropped_attribute` | `rowalign`, mismatched `numalign` or `denalign`, cell spans, unused `<mo>` hints |
| `unicodemath` | `approximated_hint` | `approx_hint` | ASCII aliases `<=`, `>=`, `!=`, `->`, `<-`, `=>` and `*` |
| `asciimath` | `approximated_hint` | `identifier_split` | Unknown alphabetic words split into single-letter italic identifiers |
| `typst-math` | none | none | Unsupported constructs and options are hard errors |
| `omml` | `dropped_attribute` | `dropped_visual_property` | Unrepresented Office visual properties, attributes and hints such as fraction `lin` and `skw`, nary `grow`, matrix spacing, box and phantom properties |
| `omml` | `approximated_hint` | `approximated_style` | Run script and style combinations without an exact Math IR variant |
| `omml` | `dropped_attribute` | `dropped_document_hint` | `m:ctrlPr`, Word `w:rPr`, paragraph justification, merged `m:oMath` elements, run breaks and alignment hints |

## Conformance corpus and error corpus

The shared conformance corpus lives in `crates/mathwright-input/tests/conformance.rs`.
Each case links TeX, AST JSON, MathML, OMML and UnicodeMath inputs, compares normalized semantic trees and checks expected loss diagnostics.
AsciiMath cases are checked against the same TeX reference formulas and verified through the core frontend matrix.
Typst math cases are checked against TeX reference cases in the same corpus.
OMML cases cover runs, fractions, scripts, radicals, delimiters, n-ary operators, functions, matrices and relations and verify that clean inputs have no warnings.
Normalization flattens single-child rows and ignores source spans, document metadata and extension maps.
The error corpus checks stable codes, stages, byte offsets and structured paths for every frontend.
Source-map tests check every span-bearing node for every frontend.
Property tests feed arbitrary bytes to every frontend and verify that errors never panic and parsed documents always validate.
Fuzz targets `fuzz_parse`, `fuzz_parse_tex`, `fuzz_parse_ast_json`, `fuzz_parse_mathml`, `fuzz_parse_unicodemath`, `fuzz_parse_typst_math`, `fuzz_parse_asciimath` and `fuzz_parse_omml` mirror the same contract.

## Limits

| Limit | Default | Applies to |
|---|---|---|
| `max_input_bytes` | 4096 | Raw input check before format parsing |
| `max_recursion_depth` | 64 | TeX parser recursion |
| `max_nodes` | 16384 | IR node count after parsing plus OMML element, attribute and text node budgets |
| `max_depth` | 64 | IR tree depth and XML, OMML, UnicodeMath, AsciiMath or Typst nesting |
| `max_source_map_entries` | 4096 | Source map size |
| `max_grid_rows` | 128 | Grid rows |
| `max_grid_columns` | 128 | Grid columns |

Limit failures return code `resource_limit` with `limit_name`, `limit` and `actual` in `details`.
Hosts choose limits through the named profiles `default` and `untrusted` or per-call limits overrides described in the [errors and limits reference](../errors-and-limits/).
