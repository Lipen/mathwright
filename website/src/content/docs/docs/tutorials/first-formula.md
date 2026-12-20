---
title: Your first formula
description: Render a TeX formula to SVG with the Mathwright CLI.
---

This short tutorial takes one formula from source text to a vector SVG with the bundled Latin Modern Math font.

## Render a formula

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg formula.svg
```

The CLI embeds Latin Modern Math, so this command works from a fresh checkout without extra font setup.
The output is a self-contained SVG whose paths are derived from the same Scene used by PDF, PNG and Canvas rendering.

## Use another input format

The `--format` flag selects one of five frontends.

```sh
cargo run -p mathwright-cli -- render 'root(3, x^3 + y^3)' --format typst-math --display --svg typst-root.svg
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --display --svg fraction.svg
```

Unsupported syntax is reported with a stable code, a byte offset and a readable message instead of a partial tree.

## Where to go next

- Read the [input formats reference](../../reference/input-formats/) for the supported subset and error codes.
- Open the [Playground](../../../playground/) to compare TeX and Typst math in the browser.
