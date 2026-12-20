---
title: "Supported TeX subset reference"
description: "Mathwright parses math-mode TeX into an expression tree and lays it out with OpenType MATH data."
---

Mathwright parses math-mode TeX into an expression tree and lays it out with OpenType MATH data.
This page lists supported constructs and the exact rendering choices for edge cases.

## Literals and escapes

| Input | Result |
|---|---|
| ASCII letters and digits | `Symbol` with math italic letters and upright digits |
| Greek letters `\alpha` to `\omega`, `\Gamma` to `\Omega` | Greek Unicode symbols |
| Decimal literals such as `3.14` | Single number token when integral to valid math |
| Escaped characters `\{ \} \% \$ \& \# \_` | Literal symbols |
| `\ ` and `\,` `\;` `\:` `\!` | Spacing from `thinmuskip`, `medmuskip`, `thickmuskip` scaled by font constants |
| `\quad` `\qquad` | `1em` and `2em` hard spaces |

## Fractions and roots

- `\frac{a}{b}`, `\dfrac{a}{b}` and `\tfrac{a}{b}`.
- `\binom{n}{k}` renders a barless fraction with parentheses.
- `{n \choose k}` and `{n \atop k}` infix forms.
- `\sqrt{x}` and `\sqrt[n]{x}`.
- A zero width bar, zero rule thickness and empty delimiters are handled as valid inputs.

## Scripts and limits

- `x_i`, `x^i`, `x'_i`, `x^{n+1}` with prime handling.
- `\limits` and `\nolimits` force limits or scripts on operators.
- `\sum`, `\prod`, `\coprod`, `\bigcup`, `\bigcap`, `\int`, `\oint`, `\lim`, `\max` and friends.
- `\operatorname{name}` renders a named upright operator.
- Display operators use limits above and below when the style and the command allow it.
- Inline `\sum` uses side scripts. `\lim` uses limits in both styles, matching TeX.

## Delimiters and matrix-like environments

- `\left` and `\right` with parentheses, brackets, braces, `|`, `\|`, `\lfloor`, `\rfloor`, `\lceil`, `\rceil` and `\setminus`.
- Missing delimiters use `.` and render nothing.
- Stretchy glyph selection consults `MATH` variants and assemblies, with prebuilt sizes preferred first.
- Environments `matrix`, `pmatrix`, `bmatrix`, `Bmatrix`, `vmatrix`, `Vmatrix`, `cases` and `array` with column alignment.
- `aligned`, `alignedat`, `gathered`, `split`, `align`, `align*`, `gather` and `gather*` inside `\begin...\end`.
- `\substack{a \\ b}` stacks rows inside scripts.
- Display environments force display layout while inline forms keep the ambient style.

## Accents, braces and decorations

- `\hat`, `\widehat`, `\tilde`, `\widetilde`, `\bar`, `\vec`, `\dot`, `\ddot`, `\check`, `\breve`, `\acute`, `\grave`.
- `\overline`, `\underline`, `\overbrace` and `\underbrace` with optional labels.
- `\overrightarrow` and `\overleftarrow` using stretchy horizontal arrows.
- `\cancel` draws a diagonal stroke over the body.
- `\boxed` draws a border around the body.

## Font styles

- `\mathrm`, `\mathbf`, `\mathit`, `\mathsf`, `\mathtt`, `\mathbb`, `\mathcal` and `\mathfrak`.
- Style letters map to Unicode plane-1 mathematical alphanumerics.
- Fallback to plain letters applies when the font lacks a styled glyph, with a warning where documented.

## Text

- `\text{...}`, `\textrm{...}`, `\textbf{...}`, `\textit{...}` and `\mbox{...}`.
- Text is shaped with Harfrust using the default text font or the active math font when no text font is registered.
- Spaces inside text are preserved and ligatures are enabled.

## Colors and sizing

- `\color{name}` and `\color{#RRGGBB}` set the color for the containing group.
- `\textcolor{color}{body}` colors only the body.
- `\phantom`, `\hphantom` and `\vphantom` reserve space with configurable width and height.
- `\smash[t]`, `\smash[b]` and plain `\smash` zero the requested extents.
- `\displaystyle`, `\textstyle`, `\scriptstyle`, `\scriptscriptstyle` and `\big` through `\Bigg` sizing modifiers.

## Explicitly unsupported

- `multline`, equation numbering and automatic tag placement.
- `\newcommand`, `\def`, macro expansion and `\csname`.
- TikZ, `\begin{picture}` and arbitrary drawing commands.
- `\includegraphics`, `\href` and file or URL commands.
- `\mathchoice` and dynamic TeX programming primitives.
- `\fbox`, `\colorbox`, `\bcancel`, `\xcancel`, `\middle`, `\boldsymbol`, `\cfrac`, `\genfrac`, `\lang` and `\rang` are not implemented.

Unsupported commands produce `MathwrightError::Unsupported` with the command name and byte offset, and the message `unsupported command: \name`.
