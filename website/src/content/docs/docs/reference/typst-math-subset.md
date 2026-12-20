---
title: "Supported Typst math subset"
description: "Mathwright parses a closed subset of Typst math mode directly into canonical Math IR."
---

Mathwright parses a closed subset of Typst math mode directly into canonical Math IR.
The format identifier is `typst-math` and the supported subset version is `typst-math-subset/1`.
The parser does not invoke the Typst compiler and accepts one mathematical expression fragment.

## Input and display mode

Input is UTF-8 text containing one Typst math expression.
An optional single pair of outer `$...$` delimiters is accepted.
Whitespace inside an outer `$ ... $` pair marks the equation as block-level, matching Typst equation syntax.
Without outer delimiters the `ParseOptions::display` flag controls display mode.
Unmatched or extra dollar signs return `typst_unexpected_dollar` with a byte span.
Comments `//` and `/* ... */` are ignored outside strings.

## Syntax summary

- Single Latin or Greek letters are italic identifiers.
- Numbers are integer or decimal literals.
- Matched `()`, `[]` and `{}` delimiters create automatic `Fenced` nodes.
- An escaped delimiter such as `\(` creates an ordinary operator instead of a delimiter.
- `/` creates a left-associative vertical fraction.
- One outer pair of grouping parentheses around a fraction or attachment operand is removed.
- Nested parentheses around a fraction operand remain visible.
- `_` and `^` attach subscripts and superscripts.
- Apostrophes attach grouped prime superscripts.
- `&` marks alignment points and `\` marks line breaks at the top level.
- Top-level alignment and line breaks produce an `Aligned` grid.
- Shorthands `->`, `<-`, `<->`, `=>`, `<=>`, `<=`, `>=`, `!=`, `...`, `+-`, `-+` and `|->` map to canonical symbols.
- Quoted strings produce `Text` runs and support `\\`, `\"`, `\n`, `\r`, `\t` and `\u{HEX}` escapes.

## Functions

| Function | Supported arguments and options | Math IR |
|---|---|---|
| `sqrt(x)` | One positional argument | `Radical` without degree |
| `root(n, x)` | Two positional arguments | `Radical` with degree |
| `frac(a, b)` | Two positional arguments, optional `style: "vertical"` | `Fraction` with bar |
| `binom(n, k)` | Two positional arguments | Barless `Fraction` with round delimiters |
| `mat(...)` | Rows separated by `;`, cells by `,`, options `delim` and `align` | `Matrix` grid |
| `vec(...)` | Elements separated by `,`, options `delim` and `align` | One-column `Matrix` grid |
| `cases(...)` | Branches separated by `,`, cells inside a branch separated by `&` | `Cases` grid |
| `lr(body)` | One parenthesized, bracketed, braced or bar-delimited body | `Fenced` with automatic delimiters |
| `abs(x)` | One positional argument | `Fenced` with `|` |
| `norm(x)` | One positional argument | `Fenced` with `‖` |
| `floor(x)` | One positional argument | `Fenced` with `⌊` and `⌋` |
| `ceil(x)` | One positional argument | `Fenced` with `⌈` and `⌉` |
| `hat(x)`, `tilde(x)`, `grave(x)`, `acute(x)`, `macron(x)`, `breve(x)`, `caron(x)`, `diaer(x)` | One positional argument | `Accent` with matching combining accent |
| `dot(x)`, `dot.double(x)` | One positional argument | `Accent` with one or two dots |
| `arrow(x)` | One positional argument | `Accent` arrow above |
| `underline(x)`, `overline(x)` | One positional argument | `Accent` underline or overline |
| `underbrace(body)` or `underbrace(body, note)` | One or two positional arguments, `#none` omits annotation | `Brace` below |
| `overbrace(body)` or `overbrace(body, note)` | One or two positional arguments, `#none` omits annotation | `Brace` above |
| `cancel(x)` | One positional argument | `Strike` |
| `class("role", x)` | Role string and expression | `RoleOverride` |
| `op("name")` or `op("name", limits: #true)` | String name and optional boolean `limits` | `OperatorName` |
| `limits(x)` | One positional argument | Forced limits on attachments to `x` |
| `scripts(x)` | One positional argument | Suppressed limits on attachments to `x` |
| `display(x)`, `inline(x)`, `script(x)`, `sscript(x)` | One positional argument | `SizeMode` |
| `upright(x)`, `italic(x)`, `bold(x)` | One positional argument | `Style` with matching variant |
| `serif(x)`, `sans(x)`, `frak(x)`, `mono(x)`, `bb(x)`, `cal(x)` | One positional argument | `Style` with matching variant |

Typst option values use the `#` prefix exactly as in Typst math.
Supported option literals are `#true`, `#false`, `#none`, `#left`, `#center`, `#right` and `#("[", "]")`.
Arbitrary code expressions are rejected.
`mat` and `vec` support `delim` with `#none`, one delimiter string or a two-string pair.
`mat` and `vec` support `align` with `#left`, `#center` or `#right`.
`cases` uses a left brace by default and rejects custom delimiter options in this subset.
`class` supports roles `normal`, `punctuation`, `opening`, `closing`, `fence`, `relation` and `binary`.

## Symbols and names

Greek names map to italic identifiers.
Symbol names map to operators with neutral math roles.
`dot` without parentheses is the binary dot symbol while `dot(x)` applies the dot accent.
Qualified names use dots, for example `phi.alt`, `dots.c`, `arrow.r.long`, `gt.eq.not` and `integral.double`.

| Category | Supported names |
|---|---|
| Greek | `alpha`, `beta`, `gamma`, `delta`, `epsilon`, `zeta`, `eta`, `theta`, `iota`, `kappa`, `lambda`, `mu`, `nu`, `xi`, `omicron`, `pi`, `rho`, `sigma`, `tau`, `upsilon`, `phi`, `chi`, `psi`, `omega`, uppercase forms and `epsilon.alt`, `theta.alt`, `phi.alt`, `pi.alt` |
| Relations | `approx`, `equiv`, `prec`, `succ`, `in`, `in.not`, `subset`, `subset.eq`, `supset`, `supset.eq`, `perp`, `parallel`, `gt.eq`, `lt.eq`, `eq.not`, `gt.eq.not`, `lt.eq.not` |
| Binary operators | `times`, `div`, `dot`, `dot.c`, `ast`, `star`, `circle`, `bullet`, `plus.minus`, `minus.plus`, `union`, `inter` |
| Arrows | `arrow.r`, `arrow.l`, `arrow.t`, `arrow.b`, `arrow.r.double`, `arrow.l.r`, `arrow.r.long`, `mapsto` |
| Sets and constants | `oo`, `infinity`, `emptyset`, `NN`, `RR`, `ZZ`, `QQ`, `CC`, `forall`, `exists`, `partial`, `nabla` |
| Dots | `dots.h`, `dots.c`, `dots.v`, `dots.down`, `dots.h.c` |
| Spacing | `thin` = `1/6 em`, `med` = `4/18 em`, `thick` = `5/18 em`, `quad` = `1 em`, `wide` = `2 em` |

Large operators are `sum`, `product`, `integral`, `integral.double`, `integral.triple`, `integral.cont`, `union.big` and `inter.big`.
Predefined operators are `arccos`, `arcsin`, `arctan`, `arg`, `cos`, `cosh`, `cot`, `coth`, `csc`, `csch`, `ctg`, `deg`, `det`, `dim`, `exp`, `gcd`, `lcm`, `hom`, `id`, `im`, `inf`, `ker`, `lg`, `lim`, `liminf`, `limsup`, `ln`, `log`, `max`, `min`, `mod`, `Pr`, `sec`, `sech`, `sin`, `sinc`, `sinh`, `sup`, `tan`, `tanh`, `tg` and `tr`.
Direct Unicode characters from the table are accepted as equivalent symbols.
Greek Unicode letters are accepted as identifiers.
Unknown names and unknown Unicode symbols return explicit errors.

## Errors

| Code | Meaning |
|---|---|
| `typst_syntax` | Malformed syntax or invalid escape |
| `typst_unclosed` | Unclosed delimiter, function call, string or block comment |
| `typst_unexpected_token` | Unexpected token or closing delimiter |
| `typst_unexpected_dollar` | Unmatched or misplaced dollar sign |
| `typst_unknown_name` | Unknown function, symbol or identifier |
| `typst_unknown_symbol` | Unknown direct Unicode symbol |
| `typst_unsupported` | Recognized Typst construct outside the subset |
| `typst_missing_operand` | Missing attachment operand or required argument |
| `typst_invalid_option` | Unknown, unsupported, duplicate or invalid option value |
| `typst_duplicate_attachment` | Duplicate superscript or subscript |
| `typst_ir_invalid` | Generated Math IR failed validation |

Errors carry the `input` diagnostic stage, the `typst-math` format, byte spans in the original input and structured details.
The frontend has no loss codes and an empty loss report because unsupported constructs fail instead of degrading silently.

## Explicitly unsupported

- Typst document markup, code expressions and directives such as `#let`, `#set`, `#show`, `#if`, `#import` and user functions.
- Packages, modules, templates and user macros.
- `set math.*` and `show math.*` rules.
- `attach` corner attachments, `stretch`, `mid` and general `accent`.
- `overbracket`, `underbracket`, `overparen`, `underparen`, `overshell` and `undershell`.
- `round`, `scr`, colors, fills, strokes and layout functions such as `box`, `hide`, `pad`, `place`, `move`, `scale` and `rotate`.
- Layout-only options including `frac` styles other than `"vertical"`, `size`, `augment`, `gap`, `row-gap`, `column-gap`, `reverse` and `cramped`.
- `cancel` options `length`, `inverted`, `cross`, `angle` and `stroke`.
- Array and dictionary arguments outside the delimiter pair literal `#("[", "]")`.
- Nested alignment or line breaks inside groups and function arguments, except `&` inside `cases`.
- `op` with non-string content and matrices aligned with nested `&` inside cells.

## Limits and auto-detection

The frontend uses the shared `InputLimits` limits for input bytes, recursion depth, IR nodes, IR depth, source map entries and grid rows and columns.
The `auto` format detects an outer `$...$` pair or a leading supported Typst function call such as `sqrt(...)` or `root(...)` as `typst-math`.
Ambiguous plain expressions still return `auto_format_ambiguous` and should use an explicit format.
