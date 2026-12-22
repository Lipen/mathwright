# mathwright-ir

Canonical Math IR, diagnostics, source map and serialization schema for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/matrix-light.svg">
  <img src="../../website/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses">
</picture>

`MathIrDocument` is the format-neutral tree shared by every input frontend and the layout engine.
This crate is independent of the TeX parser, font provider, layout engine, Scene and platform adapters, so other layers depend on it instead of the other way around.

## Usage

```sh
cargo add mathwright-ir
```

```rust
use mathwright_ir::{MathIrDocument, MATH_IR_SCHEMA_VERSION};

fn check(document: &MathIrDocument) -> Result<(), mathwright_ir::IrError> {
    document.validate()?;
    assert_eq!(document.schema_version, MATH_IR_SCHEMA_VERSION);
    Ok(())
}
```

The schema version is `math-ir/1`.
Documents carry diagnostics, neutral metadata and a source map that points back to input spans.
`SourceIndex` converts UTF-8 byte offsets into one-based line and scalar-value column locations for editor integrations.

See the [input formats reference](https://lipen.github.io/mathwright/docs/reference/input-formats/) and [errors and limits](https://lipen.github.io/mathwright/docs/reference/errors-and-limits/).
