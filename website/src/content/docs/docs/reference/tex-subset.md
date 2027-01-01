---
title: "Supported TeX reference"
description: "Mathwright parses math-mode TeX into an expression tree and lays it out with OpenType MATH data."
---

Mathwright parses math-mode TeX version `tex/1` into an expression tree and lays it out with OpenType MATH data.
This page lists supported constructs and the exact rendering choices for edge cases.
The `default`, `strict` and `all` profiles are described in `capabilities.inputs` for the single format version `tex/1`.

## Literals and escapes

| Input | Result |
|---|---|
| ASCII letters and digits | `Symbol` with math italic letters and upright digits |
| Greek letters `\alpha` to `\omega` | Math italic Greek Unicode glyphs |
| Uppercase Greek letters `\Gamma` to `\Omega` | Upright Greek Unicode glyphs |
| Decimal literals such as `3.14` | Single number token when integral to valid math |
| Escaped characters `\{ \} \% \$ \& \# \_` | Literal symbols |
| `\ ` and `\,` `\;` `\:` `\!` | Spacing as fixed em multiples: `\,` is `3/18`, `\:` is `4/18`, `\;` is `5/18`, `\!` is `-3/18` and `\ ` is `1/3` |
| `\quad` `\qquad` | `1em` and `2em` hard spaces |

The math symbol battery includes the common Greek alphabet, operators, relations, arrows, sets, logic, geometry and `AMS`/`amssymb` single-glyph commands whose glyphs exist in bundled Latin Modern Math.

Explicit break controls `\nobreak` and `\allowbreak` attach a `Presentation.break_before` hint to the following atom.
`\nobreak` makes the gap before that atom forbidden, while `\allowbreak` marks it as an ordinary allowed break.
For inline fragments and display wrapping the explicit hint overrides the automatic break priority; other layout paths ignore it without changing geometry.

## Fractions and roots

- `\frac{a}{b}`, `\dfrac{a}{b}` and `\tfrac{a}{b}`.
- `\cfrac{num}{den}` renders a display-style continued fraction with centered numerator and denominator.
- `\cfrac[l|c|r]{num}{den}` aligns both numerator and denominator left, center or right.
- `\genfrac{left}{right}{thickness}{style}{num}{den}` accepts optional delimiters, rule thickness, style and body arguments.
- `\genfrac` accepts delimiters such as `(`, `)`, `[`, `]`, `\{`, `\}`, `\langle` or `\rangle` and treats empty delimiters as invisible.
- `\genfrac` thickness accepts an empty default, an `em`, `pt` or `mu` value and a bare number in `em`, with `1pt = 0.1em` and `1mu = 1/18em`.
- `\genfrac` style accepts an empty inherited style, `0` for display, `1` for text, `2` for script and `3` for scriptscript.
- An invalid `\genfrac` thickness or delimiter reports `invalid_argument` with the argument span, while an unsupported style reports `unsupported`.
- `\binom{n}{k}` lowers to `Fenced(Fraction)` with `Presentation.bar = false`.
- `{n \choose k}` and `{n \atop k}` infix forms.
- `\sqrt{x}` and `\sqrt[n]{x}`.
- A zero width bar, zero rule thickness and empty delimiters are handled as valid inputs.
- Zero `\genfrac` thickness omits the fraction rule and still produces a valid box.

## Scripts and limits

- `x_i`, `x^i`, `x'_i`, `x^{n+1}` with prime handling.
- `\limits` and `\nolimits` force limits or scripts on operators.
- `\sum`, `\prod`, `\coprod`, `\bigcup`, `\bigcap`, `\int`, `\oint`, `\lim`, `\max` and friends.
- `\operatorname{name}` renders a named upright operator.
- Display operators use limits above and below when the style and the command allow it.
- Inline `\sum` uses side scripts. `\lim` uses limits in both styles, matching TeX.

## Delimiters and matrix-like environments

- `\left` and `\right` with parentheses, brackets, braces, `|`, `\|`, `\lfloor`, `\rfloor`, `\lceil`, `\rceil`, `\setminus`, `\lang` and `\rang`.
- Named delimiters also include `\lbrack`, `\rbrack`, `\lgroup`, `\rgroup`, `\llbracket` and `\rrbracket`.
- `\middle` inside `\left...\right` inserts a stretchable middle delimiter with the same height and axis as the outer group.
- `\middle` outside `\left...\right`, an extra `\right` or a missing closing `\right` returns a `parse` error with a byte range.
- `\lang` and `\rang` map to stretchable `⟨` and `⟩` angle delimiters and also work as ordinary symbols.
- Missing delimiters use `.` and render nothing.
- Delimiter arguments accept only delimiter characters and delimiter commands such as `\langle`, `\rangle`, `\lfloor`, `\rfloor`, `\lceil`, `\rceil`, `\lvert`, `\rvert`, `\lVert`, `\rVert`, `\lbrack`, `\rbrack`, `\lgroup`, `\rgroup`, `\llbracket`, `\rrbracket`, `\{`, `\}`, `\|` and `\backslash`.
- Fixed delimiter sizes use `\big`, `\Big`, `\bigg` and `\Bigg`, with `l`, `r` and `m` variants for opening, closing and relation spacing.
- Non-delimiter symbols such as `\neg` report `unknown delimiter` when used after `\left`, `\right`, `\middle` or `\genfrac`.
- Stretchy glyph selection consults `MATH` variants and assemblies, with prebuilt sizes preferred first.
- A missing stretched variant falls back to a scaled base glyph with a warning.
- Environments `matrix`, `pmatrix`, `bmatrix`, `Bmatrix`, `vmatrix`, `Vmatrix`, `cases` and `array` with column alignment.
- `aligned`, `alignedat`, `gathered`, `split`, `align`, `align*`, `gather` and `gather*` inside `\begin...\end`.
- `\substack{a \\ b}` stacks rows inside scripts.
- Display environments force display layout while inline forms keep the ambient style.

## Math package extensions

The default TeX profile enables selected math-mode extensions from `amsmath` and `mathtools`.
`TexExtensions::STRICT` keeps only the base TeX subset, `TexExtensions::DEFAULT` is used by `Engine`, the CLI and host frontends, and `TexExtensions::ALL` enables every built-in binding including opt-in declarations.
- `\coloneqq` (`≔`), `\eqqcolon` (`≕`), `\dblcolon` (`∷`) and `\vcentcolon` (`:`) are relation atoms.
- `\mathclap{body}` centers a zero-advance body at the insertion point, `\mathllap{body}` puts its right edge at the insertion point and `\mathrlap{body}` puts its left edge at the insertion point.
- `\xrightarrow[below]{above}`, `\xleftarrow[below]{above}` and `\xleftrightarrow[below]{above}` lay out a stretchy arrow with a required label above and an optional label below.
- Disabled extensions and opt-in declaration commands return `unsupported`.

## Accents, braces and decorations

- `\hat`, `\widehat`, `\tilde`, `\widetilde`, `\bar`, `\vec`, `\dot`, `\ddot`, `\check`, `\breve`, `\acute`, `\grave`.
- `\overline`, `\underline`, `\overbrace` and `\underbrace` with optional labels.
- `\overrightarrow` and `\overleftarrow` with stretchy horizontal arrows.
- `\cancel` draws a diagonal stroke over the body.
- `\bcancel` draws the opposite diagonal stroke over the body.
- `\xcancel` draws both crossing diagonal strokes over the body.
- `\boxed` draws a border around the body.
- `\fbox{body}` draws the same border and padding as `\boxed`.
- `\colorbox{color}{body}` fills a padded background rectangle behind the body without changing the body semantics.
- `\colorbox` accepts the same named and `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA` colors as `\color` and `\textcolor`.

## Font styles

- `\mathrm`, `\mathbf`, `\mathit`, `\mathsf`, `\mathtt`, `\mathbb`, `\mathcal` and `\mathfrak`.
- `\boldsymbol{body}` applies the bold italic mathematical variant without changing roles or structure.
- Style letters map to Unicode plane-1 mathematical alphanumerics.
- Fallback to plain letters applies when the font lacks a styled glyph, with a warning where documented.
- A missing bold italic glyph follows the same font fallback and warning rule as other styles.

## Text

- `\text{...}`, `\textrm{...}`, `\textbf{...}`, `\textit{...}` and `\mbox{...}`.
- Text commands such as `\dag`, `\ddag`, `\S`, `\P`, `\ae`, `\AE`, `\oe`, `\OE`, `\o`, `\O`, `\ss`, `\copyright`, `\pounds`, `\yen` and `\checkmark` produce text nodes and use the text font chain.
- Text commands also expand inside `\text{...}`.
- Text is shaped with HarfRust using the default text font or the active math font when no text font is registered.
- The web component accepts a whitespace-separated ordered text font chain through `text-font-url`, independent from the math `font-url`.
- Spaces inside text are preserved and ligatures are enabled.

## Colors and sizing

- `\color{name}` and `\color{#RRGGBB}` set the color for the containing group.
- `\textcolor{color}{body}` colors only the body.
- `\phantom`, `\hphantom` and `\vphantom` reserve space with configurable width and height.
- `\smash[t]`, `\smash[b]` and plain `\smash` zero the requested extents.
- `\displaystyle`, `\textstyle`, `\scriptstyle`, `\scriptscriptstyle` and `\big` through `\Bigg` sizing modifiers.

## Explicitly unsupported

- `multline`, equation numbering and automatic tag placement.
- `\newcommand` and `\def` inside formula bodies. Bounded preamble definitions are supported separately, while `\csname`, conditionals and arbitrary macro programming are not.
- TikZ, `\begin{picture}` and arbitrary drawing commands.
- `\includegraphics`, `\href` and file or URL commands.
- `\mathchoice` and dynamic TeX programming primitives.
- Direct Unicode math input outside `\text{}`, including Unicode delimiters such as `⟦` and `⟧` and sub- or superscript characters such as `₂` and `²`.

Unsupported commands produce `MathwrightError::Unsupported` with the command name and byte offset, and the message `unsupported command: \name`.
New command diagnostics report byte spans, the command or argument name and the `input` stage.
