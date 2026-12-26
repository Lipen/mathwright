---
title: "How to use the Mathwright CLI"
description: "The CLI renders TeX formulas, inspects fonts, checks the golden corpus and builds visual reports."
---

The CLI renders TeX formulas, inspects fonts, checks the golden corpus and builds visual reports.
Run corpus-dependent commands from the repository root, or pass explicit `--dir`, `--file` and `--font` paths when using the installed binary elsewhere.

## Install

Install the CLI from crates.io.

```sh
cargo install mathwright-cli --locked
```

Then call `mathwright` directly instead of `cargo run -p mathwright-cli --`.
The examples below use `cargo run` so they also work from a repository checkout.

## Render one formula to every format

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' \
  --display --size 32 \
  --svg out.svg --png out.png --pdf out.pdf --mathml out.mml --scene out.json
```

SVG, PNG, PDF, RGBA, Canvas and MathML outputs share one parse and layout result. `--scene` serializes a second `layout_request` result, which normally hits the layout cache unless caching is disabled.
Use `--json` to print width, ascent, descent, item count and diagnostics instead of writing SVG to stdout.
Losses are warning diagnostics with `details.loss` and optional top-level `path`.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/fraction-root-v2.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared" loading="lazy" />
</figure>

## Use another input format

`--format` selects `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` or explicit `auto` detection and defaults to `tex`.
The selected format is recorded in `--json` and `--inspect` output.
Use `--profile default|untrusted` to choose a limits profile before tightening individual limit flags.
`--preamble <FILE>` installs a request-scoped TeX preamble for the current command.

```sh
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --svg fraction.svg
cargo run -p mathwright-cli -- render \
  '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>' \
  --format mathml --inspect
cargo run -p mathwright-cli -- render 'root(3, x^3 + y^3)' --format typst-math --inspect
cargo run -p mathwright-cli -- render 'x <= 1' --format unicodemath --json
cargo run -p mathwright-cli -- render \
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>' \
  --format omml --inspect
```

`--inspect` prints the canonical Math IR, virtual model, font report and diagnostics as JSON without rendering.
See [the input formats reference](../../reference/input-formats/) for support tables, the loss matrix and format error codes.

## Handle primes and quotes

Shell quoting protects TeX backslashes and primes.

```sh
cargo run -p mathwright-cli -- render "f'(x) = f''(x)" --display --pdf prime.pdf
```

The Justfile render wrapper uses positional shell arguments for the same reason.

```sh
just render "f'(x) = f''(x)" /tmp/prime.pdf --display --size 32
```

## Choose a font and color

```sh
cargo run -p mathwright-cli -- render '\mathbb{R}^n' \
  --font fonts/STIXTwoMath-Regular.otf --color '#0969da' --svg styled.svg
```

Without `--font` the embedded Latin Modern Math font is used.
Without `--color`, SVG paths and Canvas commands use theme-aware `currentColor`, while PNG, RGBA and PDF use black.

## Write Scene data

```sh
cargo run -p mathwright-cli -- render '\int_0^1 x^2\,dx' --display --scene formula.json
cargo run -p mathwright-cli -- render '\int_0^1 x^2\,dx' --display --scene formula.mwsc
```

JSON is convenient for inspection and postcard bytes are deterministic for storage and hashing.
See [the Scene format reference](../../reference/scene-format/) for field definitions.

## Inspect and subset fonts

```sh
cargo run -p mathwright-cli -- verify-font fonts/latinmodern-math.otf
cargo run -p mathwright-cli -- verify-font /tmp/mathwrightlm-Subset.otf \
  --corpus tests/corpus --reference fonts/latinmodern-math.otf
```

The first command reports `MATH` constants and stretchy constructions.
The second compares a subset font against the reference over every corpus formula and exits 1 on any difference.
See [verify a subset font](../verify-font-subsets/) for the `pyftsubset` command.

## Run the corpus and visual report

```sh
cargo run -p mathwright-cli -- corpus --parallel
cargo run -p mathwright-cli -- report --out target/mathwright-report.html
```

Open `target/mathwright-report.html` in a browser to inspect every formula as inline SVG.
Use `--limit 24` for a quick sample.

## Update golden snapshots deliberately

```sh
cargo run -p mathwright-cli -- golden
cargo run -p mathwright-cli -- golden --update
```

Always inspect the snapshot diff after `--update`.
Unexpected visual changes should be explained by a layout change, not by a blind snapshot refresh.

## Use Justfile shortcuts

```sh
just --list
just render '\frac{a}{b}' /tmp/formula.svg --display
just render '\sum_{i=1}^{n} i' /tmp/sum.pdf --display
just report
```

See [the Just recipes reference](../../contributing/just-recipes/) for all recipes.
See [the CLI reference](../../reference/cli/) for exact flags and exit codes.
