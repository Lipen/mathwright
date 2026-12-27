# mathwright-input

Input frontends and the shared frontend contract for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/fraction-root-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/fraction-root-light.svg">
  <img src="../../website/assets/readme/fraction-root-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

This crate provides the `Frontend` adapters that lower seven syntaxes into one canonical `MathIrDocument`.
Frontends never read fonts, lay out geometry, touch Scene or depend on platform adapters.

## Input formats

| Format | Identifier | Frontend |
|---|---|---|
| TeX | `tex/1` | `TexFrontend` |
| Typst math | `typst-math/1` | `TypstMathFrontend` |
| MathML Core | `mathml/1` | `MathMlFrontend` |
| UnicodeMath | `unicodemath/1` | `UnicodeMathFrontend` |
| AsciiMath | `asciimath/1` | `AsciiMathFrontend` |
| OMML | `omml/1` | `OmmlFrontend` |
| AST JSON | `ast-json/1` | `AstJsonFrontend` |

## TeX preamble and extensions

- The TeX frontend accepts a separate bounded preamble with `\newcommand`, `\renewcommand`, `\providecommand`, sequential `\def` parameters and `\DeclareMathOperator` or `\DeclareMathOperator*`.
- Macros expand deterministically into the supported TeX subset under input byte and recursion limits, and expanded diagnostics map back to original formula spans.
- Built-in bindings map `\coloneqq`, `\eqqcolon`, `\dblcolon`, `\mathclap`, `\mathllap`, `\mathrlap`, `\xrightarrow` and `\binom` to shared Math IR shapes.
- The same mathtools relation symbols are available in UnicodeMath, AsciiMath and Typst math.
- Custom frontends implement `NamedFrontend` and register with `Engine::register_frontend`.

## Usage

```sh
cargo add mathwright-input
```

```rust
use mathwright_input::{InputFormat, InputLimits, ParseOptions, parse_with_format};

let parsed = parse_with_format(
    input,
    InputFormat::Tex,
    &ParseOptions { display: true },
    &InputLimits::default(),
)?;
let document = parsed.document;
for diagnostic in &parsed.diagnostics {
    eprintln!("diagnostic: {diagnostic:?}");
}
```

Use `parse_auto` to detect a format in the fixed order `ast-json`, `mathml`, `omml`, `tex`, `typst-math`, `unicodemath`. AsciiMath is explicit only and never participates in auto-detection.
Every adapter reports source spans, stable diagnostic codes and loss warnings instead of returning partial trees.
Unsupported syntax returns a structured error with a message and byte offset.
Partial parsing is opt-in through `parse_partial_with_format` and `parse_partial_with_preamble` and recovers only unfinished end-of-input constructs for TeX and Typst math.

See [input formats](https://lipen.github.io/mathwright/docs/reference/input-formats/), [TeX subset](https://lipen.github.io/mathwright/docs/reference/tex-subset/), [Typst math](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) and [errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/).
