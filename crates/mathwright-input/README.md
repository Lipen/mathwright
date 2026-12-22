# mathwright-input

Input frontends and the shared frontend contract for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/quadratic-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/quadratic-light.svg">
  <img src="../../website/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

The crate provides `Frontend` adapters for TeX, AST JSON, MathML Core, UnicodeMath, Typst math and OMML.
The default TeX profile includes selected `amsmath` and `mathtools` math-mode extensions for relation symbols, zero-width laps and annotated stretchy arrows, while `TexExtensions::STRICT` leaves the base TeX subset.
The crate also exposes a format-neutral `ExtensionRegistry` prototype for declarative `mathwright-extension-pack/1` packs with symbol, template, lap and arrow targets and frontend bindings.
The pack format has a published JSON Schema at `website/assets/schemas/extension-pack-1.json`.
Pack dependencies resolve by exact id and version with deterministic cycle detection.
Template lowering supports nested template calls with permutation-only argument remapping, explicit depth and node budgets, cycle validation and preserved source spans.
The built-in registry binds `≔`, `≕` and `∷` from TeX, UnicodeMath and Typst math to the same mathtools relation symbols.
Every adapter lowers input to the canonical `MathIrDocument` and reports explicit losses without touching fonts, layout, Scene or platform hosts.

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
for loss in &parsed.losses {
    eprintln!("loss: {loss:?}");
}
```

Use `parse_auto` to auto-detect the input format or `frontend` and `frontends` to work with the `Frontend` trait directly.
Unsupported syntax returns a structured error with a message and byte offset instead of a partial tree.

See the [input formats reference](https://lipen.github.io/mathwright/docs/reference/input-formats/), the [TeX reference](https://lipen.github.io/mathwright/docs/reference/tex-subset/), the [Typst math subset reference](https://lipen.github.io/mathwright/docs/reference/typst-math-subset/) and [errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/).
