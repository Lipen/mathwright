# mathwright-cli

Command-line interface for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/integral-light.svg">
  <img src="../../website/assets/readme/integral-light.svg" alt="Rendered formula: integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2">
</picture>

One binary for rendering, inspecting and verifying formulas, with the bundled Latin Modern Math font by default.

## Install

```sh
cargo install mathwright-cli --locked
```

## Examples

```sh
mathwright render '\frac{a+b}{c}' --display --svg out.svg
mathwright render '\sum_{i=1}^{n} i^2' --display --pdf out.pdf
mathwright render '\int_0^1 x^2\,dx' --display --png out.png
mathwright render 'E = mc^2' --mathml out.mml
mathwright parse '\frac{a+b}{c}' --json
mathwright measure '\frac{a+b}{c}' --json --size 24
mathwright export '\frac{a+b}{c}' --to tex
mathwright export '(x+y)' --to unicodemath --json
mathwright export '\frac{a+b}{c}' --to omml --display
mathwright speech '\frac{a+b}{c}' --json
mathwright render '\R' --preamble preamble.tex --svg out.svg
mathwright verify --corpus --json
```

## Commands

| Command | Purpose |
|---|---|
| `render` | SVG, PNG, PDF, RGBA, Canvas commands, MathML or inspection |
| `parse`, `validate`, `inspect`, `measure` | Structured input and layout inspection |
| `export` | Deterministic TeX, UnicodeMath or OMML export with explicit losses |
| `speech` | Neutral `speech/1` plan and basic English speech text |
| `verify`, `hash`, `golden`, `corpus`, `verify-font`, `report` | Determinism, corpus and font checks |
| `version`, `capabilities` | Engine and contract information |

Agent commands accept `--json` for the `agent-response/1` envelope with artifacts, hashes and diagnostics.

- Input format defaults to `tex`; pass `--format auto` explicitly for detection.
- `--preamble <FILE>` supplies request-scoped bounded TeX macros and operators.
- `--wrap-width <EM>` enables opt-in root display row wrapping and requires `--display`, while `--wrap-align left|center` selects line alignment and requires `--wrap-width`; both apply only to inspect, measure, hash, render and verify.
- `--profile default|untrusted` selects a limits profile, and individual limit flags tighten it.
- SVG and Canvas output use theme-aware colors until an explicit `--color` resolves them.
- Passing no output flag and no `--json` prints SVG to stdout.

See the [CLI reference](https://lipen.github.io/mathwright/docs/reference/cli/) and [use the CLI](https://lipen.github.io/mathwright/docs/how-to/use-the-cli/).
