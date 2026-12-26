# mathwright-cli

Command-line interface for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/integral-light.svg">
  <img src="../../website/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2">
</picture>

The `mathwright` binary provides `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `export`, `verify`, `hash`, `golden`, `corpus`, `verify-font` and `report`.
Agent commands accept `--json` for the `agent-response/1` envelope with artifacts, hashes and structured diagnostics.
Input format defaults to `tex`; `--format auto` is explicit.
Input commands accept `--preamble <FILE>` for request-scoped, bounded TeX macro definitions and operator declarations.
Resource limits start from `--profile <default|untrusted>` and individual limit flags tighten that profile.
SVG and Canvas output default to theme-aware colors until an explicit `--color` resolves them.
The default `bundled-lm-math` feature embeds Latin Modern Math so the first render needs no external font, and `--font` switches to any OpenType math font.

## Install

```sh
cargo install mathwright-cli --locked
```

## Examples

```sh
mathwright render '\frac{a+b}{c}' --display --svg out.svg
mathwright render '\sum_{i=1}^{n} i^2' --display --pdf out.pdf
mathwright render '\int_0^1 x^2\,dx' --display --png out.png
mathwright export '\frac{a+b}{c}' --to tex
mathwright export '(x+y)' --to unicodemath --json
mathwright render 'E = mc^2' --mathml out.mml
mathwright parse '\frac{a+b}{c}' --json
mathwright render '\R' --preamble preamble.tex --svg out.svg
mathwright measure '\frac{a+b}{c}' --json --size 24
mathwright verify --corpus --json
```

Passing no output flag and no `--json` prints SVG to stdout.
JSON commands use the same envelope as `mathwright-mcp` and every other agent host.

See the [CLI reference](https://lipen.github.io/mathwright/docs/reference/cli/) and [use the CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/).
