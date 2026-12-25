# mathwright-contract

Single source of truth for Mathwright contract versions, public schema identifiers and the canonical host operation matrix.

Every crate that exposes or checks a public contract reads its version constants from here.
The crate has no dependencies and no runtime behavior.

## Contents

- Input format versions such as `tex/1` and `mathml/1`.
- Public schema identifiers such as `math-ir/1`, `draw-commands/1`, `trace/1` and `fonts/1`.
- Internal format versions `SCENE_FORMAT_VERSION = 1` and `LAYOUT_VERSION = 1`.
- Canonical host operation names and published schema file names for consistency checks.

## Example

```rust
use mathwright_contract::{DRAW_COMMANDS_SCHEMA_VERSION, TEX_INPUT_VERSION};

assert_eq!(TEX_INPUT_VERSION, "tex/1");
assert_eq!(DRAW_COMMANDS_SCHEMA_VERSION, "draw-commands/1");
```
