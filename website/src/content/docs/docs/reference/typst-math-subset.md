---
title: "Supported Typst math subset"
description: "Mathwright parses a closed subset of Typst math mode directly into canonical Math IR."
---

Mathwright parses a closed subset of Typst math mode directly into canonical Math IR.
The format identifier is `typst-math` and the version is `typst-math/1`.
The parser does not invoke the Typst compiler and accepts one mathematical expression fragment.
The parser supports accents, corner attachments, stretchable glyphs, middle delimiters, cancel options, styles, colors, cramped sizes, grid options and registry-bound relation symbols `≔`, `≕` and `∷`.
The supported and unsupported constructs are described as a profile in `capabilities.inputs`.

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
| `mat(...)` | Rows separated by `;`, cells by `,`, options `delim`, `align`, `augment`, `gap`, `row-gap` and `column-gap` | `Matrix` grid |
| `vec(...)` | Elements separated by `,`, options `delim`, `align` and `gap` | One-column `Matrix` grid |
| `cases(...)` | Branches separated by `,`, cells inside a branch separated by `&`, options `delim`, `reverse` and `gap` | `Cases` grid. Custom delimiters or reversed direction use a left-aligned `Matrix` grid when needed |
| `lr(body, size: #150%)` | One parenthesized, bracketed, braced or bar-delimited body and optional relative `size` | `Fenced` with automatic or relative delimiters |
| `abs(x)`, `norm(x)`, `floor(x)`, `ceil(x)` | One positional argument and optional relative `size` | `Fenced` with matching delimiters |
| `hat(x)`, `tilde(x)`, `grave(x)`, `acute(x)`, `macron(x)`, `breve(x)`, `caron(x)`, `diaer(x)` | One positional argument, optional relative `size` and `dotless: #false` | `Accent` with matching combining accent |
| `dot(x)`, `dot.double(x)`, `dot.triple(x)` | One positional argument, optional relative `size` | `Accent` with one, two or three dots |
| `arrow(x)`, `arrow.l(x)`, `arrow.l.r(x)` | One positional argument, optional relative `size` | `Accent` arrow variants |
| `underline(x)`, `overline(x)` | One positional argument, optional relative `size` | `Accent` underline or overline |
| `overbracket(x)`, `underbracket(x)` | One positional argument, optional relative `size` | `Accent` with horizontal bracket glyphs |
| `overparen(x)`, `underparen(x)` | One positional argument, optional relative `size` | `Accent` with horizontal parenthesis glyphs |
| `overshell(x)`, `undershell(x)` | One positional argument, optional relative `size` | `Accent` with horizontal shell glyphs |
| `accent(base, accent, size: #150%)` | Base expression and accent name or single character, optional relative `size` and `dotless: #false` | `Accent` |
| `underbrace(body)` or `underbrace(body, note)` | One or two positional arguments, `#none` omits annotation | `Brace` below |
| `overbrace(body)` or `overbrace(body, note)` | One or two positional arguments, `#none` omits annotation | `Brace` above |
| `attach(base, t: ..., b: ..., tl: ..., bl: ..., tr: ..., br: ...)` | One base and any non-empty subset of named content attachments, `#none` omits an attachment | `Attach` |
| `stretch(symbol, size: #150%)` | One single-symbol argument and optional relative `size` | Horizontal or vertical `Delimiter` |
| `mid(delimiter)` | One single delimiter symbol | `Middle` stretched to its surrounding row height |
| `cancel(x)` | One positional argument, options `length`, `inverted`, `cross`, `angle` and `stroke` | `Strike` |
| `class("role", x)` | Role string and expression | `RoleOverride` |
| `op("name")` or `op("name", limits: #true)` | String name and optional boolean `limits` | `OperatorName` |
| `limits(x)` | One positional argument | Forced limits on attachments to `x` |
| `scripts(x)` | One positional argument | Suppressed limits on attachments to `x` |
| `display(x)`, `inline(x)`, `script(x)`, `sscript(x)` | One positional argument and optional `cramped: #true` | `SizeMode` |
| `upright(x)`, `italic(x)`, `bold(x)` | One positional argument | `Style` with matching variant |
| `serif(x)`, `sans(x)`, `frak(x)`, `mono(x)`, `bb(x)`, `cal(x)`, `scr(x)` | One positional argument | `Style` with `Calligraphic` for `cal` and `Script` for `scr` |

Typst option values use the `#` prefix exactly as in Typst math.
Supported option literals are `#true`, `#false`, `#none`, `#left`, `#center`, `#right`, `#("[", "]")`, relative lengths `#150%` and `#0.5em`, angles `#45deg` and `#45°`, named colors such as `#red`, and hex colors such as `#ff0000`.
A relative length is evaluated as `percent / 100 + em` where applicable, so `#150%` and `#1.5em` both give a factor of 1.5.
Arbitrary code expressions are rejected. `mat` and `vec` support `delim` with `#none`, one delimiter string or a two-string pair. `mat` and `vec` support `align` with `#left`, `#center` or `#right`. `cases` accepts `delim`, `reverse` and `gap`. `class` supports roles `normal`, `punctuation`, `opening`, `closing`, `fence`, `relation` and `binary`.

## Accents, attachments and stretch

The accent functions above map to `Accent` glyphs and stretched horizontal glyphs from OpenType `MATH` variants.
A missing stretched bracket, parenthesis or shell variant returns `MissingGlyph` instead of substituting another shape. `accent(base, accent)` accepts the accent names in the table as well as a single character or a one-character string.
The `size` option scales the accent glyph relative to its default size. `dotless: #true` is not representable by the current font contract and returns `typst_unsupported`. `attach` places `t` and `b` above and below the base and places `tl`, `bl`, `tr` and `br` in the four corners.
An `attach` call with no attachments returns `typst_missing_operand`. `attach` options accept arbitrary math expressions and `#none`.

`stretch` accepts one symbol or one-character string and maps vertical delimiters and large operators to vertical `Delimiter` geometry and horizontal relations, arrows and symbols to horizontal `Delimiter` geometry.
A composite expression returns `typst_unsupported`. `mid` accepts one delimiter symbol and stretches it vertically to the height of its surrounding row.

## Cancel

`cancel(x)` without options keeps the baseline diagonal behavior. `length` accepts a relative length that scales the diagonal by its percentage and extends it by its `em` part. `inverted: #true` flips the diagonal direction. `cross: #true` draws both diagonal directions. `angle` accepts an angle literal and draws the line through the center of the block at that angle. `stroke` accepts an `em` or percentage width such as `#0.1em`, a named color such as `#red` or a color string such as `"#ff0000"`.
A stroke dictionary, arbitrary paint or gradient returns `typst_invalid_option` or `typst_unexpected_token`.
Negative lengths, angles outside 360 degrees, non-positive widths and duplicate options return `typst_invalid_option`.

## Colors, sizes and styles

The closed color wrapper `#text(fill: <color>, body)` and `#text(fill: <color>)[body]` maps to a `Color` node wrapping a math expression.
The color is a named color string or hash literal or a hex string or hash literal such as `"#2563eb"` or `#2563eb`.
This is the only accepted `#text` form and other code expressions or `#text` without `fill` return `typst_unsupported`.
Standalone `fill` and `stroke` functions remain outside the subset. `scr(x)` maps to `MathVariant::Script` and `cal(x)` maps to `MathVariant::Calligraphic`.
The font layer keeps distinct `MathStyle::Script` and `MathStyle::Calligraphic` styles that share the Unicode script block when a font has no stylistic-set difference. `round` is not a Typst math style or element and returns `typst_unsupported`. `cramped: #true` selects the cramped superscript shift constant when laying out scripts inside `display`, `inline`, `script` or `sscript`.
The `size` option on delimiters, accents and stretch expressions is stored as an append-only IR size or relative delimiter size and consumed by layout.
The fraction `style` option accepts only `"vertical"` in this subset.
Other styles such as `"skewed"` and `"horizontal"` return `typst_invalid_option`.

## Grid options

`augment` accepts `#none` or an integer after which a vertical augmentation line is drawn.
Positive values count columns from the left and negative values count from the right. `gap` sets both row and column gaps and explicit `row-gap` or `column-gap` overrides it.
Gaps accept relative lengths and are converted to `em` for layout. `cases` accepts `delim` and `reverse`. Normal cases draw the opening delimiter on the left, while `reverse: #true` moves the delimiter to the right and keeps branch and cell order unchanged. `mat` accepts `augment`, `align`, `delim`, `gap`, `row-gap` and `column-gap`. `vec` accepts `delim`, `align` and `gap`. `augment`, `gap`, `align`, `delim` and `reverse` are validated for types, ranges, duplicates and the function that supports them.

## Symbols and names

Greek names map to italic identifiers.
Symbol names map to operators with neutral math roles. `dot` without parentheses is the binary dot symbol while `dot(x)` applies the dot accent.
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
The built-in mathtools battery also adds relation symbols `≔`, `≕` and `∷` through the extension registry.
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
The frontend has no loss codes and emits no loss warnings because unsupported constructs fail instead of degrading silently.

## Explicitly unsupported

- Typst document markup, code expressions and directives such as `#let`, `#set`, `#show`, `#if`, `#import` and user functions.
- Packages, modules, templates and user macros.
- `set math.*` and `show math.*` rules.
- `frac` styles other than `"vertical"`, `round` and standalone `fill` or `stroke` functions.
- Layout functions such as `box`, `hide`, `pad`, `place`, `move`, `scale` and `rotate`.
- `accent` with `dotless: #true` and composite accent expressions.
- `attach` without attachments and `stretch` or `mid` with composite expressions.
- `cancel` stroke dictionaries, gradients and arbitrary paint operations.
- Array and dictionary arguments outside the delimiter pair literal `#("[", "]")` and the closed color wrapper.
- Nested alignment or line breaks inside groups, function arguments and grid cells, except `&` inside `cases`.
- `op` with non-string content and `cases` custom delimiter options.

## Limits and auto-detection

The frontend uses the shared `InputLimits` limits for input bytes, recursion depth, IR nodes, IR depth, source map entries and grid rows and columns.
The `auto` format probes `ast-json`, `mathml`, `omml`, `tex`, `typst-math` and `unicodemath` in that order.
It detects an outer `$...$` pair or a leading supported Typst function call such as `sqrt(...)` or `root(...)` as `typst-math`.
AsciiMath is not part of `auto` and is selected only with `--format asciimath`.
Ambiguous plain expressions still return `auto_format_ambiguous` and should use an explicit format.
