# mathwright-input

Input frontends and the shared frontend contract for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/fraction-root-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/fraction-root-light.svg">
  <img src="../../website/assets/readme/fraction-root-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

The crate provides `Frontend` adapters for TeX, AST JSON, MathML Core, UnicodeMath, Typst math and OMML.
The default TeX profile includes selected `amsmath` and `mathtools` math-mode extensions for relation symbols, zero-width laps and annotated stretchy arrows, while `TexExtensions::STRICT` leaves the base TeX subset.
The TeX frontend accepts a separate bounded preamble with `\newcommand`, `\renewcommand`, `\providecommand`, sequential `\def` parameters and `\DeclareMathOperator`/`\DeclareMathOperator*`.
Preamble macros expand deterministically into the supported TeX subset under input byte and recursion limits and map expanded diagnostics back to original formula spans.
Optional macro arguments, delimited `\def` parameters, conditionals, catcodes and arbitrary TeX programming are rejected.
Custom frontends can implement `NamedFrontend` and register with `Engine::register_frontend`; `Engine::parse_with_frontend` and `Engine::layout_with_frontend` validate their Math IR and enforce input limits.
The built-in registry binds `≔`, `≕` and `∷` from TeX, UnicodeMath and Typst math to the same mathtools relation symbols.
Every adapter lowers input to the canonical `MathIrDocument` and reports losses as warning diagnostics on the wire without touching fonts, layout, Scene or platform hosts.
Input identifiers use `<format>/1` names and semantic `NodeKind` data lives alongside `Presentation` hints.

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

Use `parse_auto` to auto-detect the input format in the deterministic order `ast-json`, `mathml`, `omml`, `tex`, `typst-math`, `unicodemath`, or use `frontend` and `frontends` to work with the `Frontend` trait directly.
Unsupported syntax returns a structured error with a message and byte offset instead of a partial tree.

See the [input formats reference](https://lipen.github.io/mathwright/docs/reference/input-formats/), the [TeX reference](https://lipen.github.io/mathwright/docs/reference/tex-subset/), the [Typst math subset reference](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) and [errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/).
