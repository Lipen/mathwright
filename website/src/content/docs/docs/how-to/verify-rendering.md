---
title: "How to verify Mathwright rendering"
description: "Mathwright checks layout in several independent ways."
---

Mathwright checks layout in several independent ways.
Use the full check once before a change is ready and run individual commands while iterating.

## Run all local checks

```sh
just check-all
```

This runs formatting, clippy, facade checks, workspace tests, rustdoc, `cargo deny`, viewer clippy and a PDF smoke test.
The PDF smoke test runs `qpdf --check` and checks that `pdfinfo` reports one page when those tools are installed.

## Run the core checks manually

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo check --locked -p mathwright --no-default-features
cargo check --locked -p mathwright-agent --no-default-features
cargo test --locked
cargo doc --locked --no-deps
cargo deny check licenses bans sources
cargo clippy --locked -p mathwright-viewer --all-targets -- -D warnings
```

`cargo test --locked` covers frontend conformance and limits, shared errors and losses, parser limits, layout geometry, [Scene invariants](../../reference/scene-format/) and serialization, font oracles, SVG output, raster pixel goldens, PDF structure and MathML output.
PDF tests call `qpdf --check` automatically when `qpdf` is on `PATH`.

## Compare golden snapshots

```sh
just golden
just golden-update
cargo run --locked -q -p mathwright-cli -- corpus --parallel
```

`golden` compares Scene JSON and SVG snapshots under `tests/corpus/snapshots`. `golden-update` rewrites snapshots with insta and should be reviewed as a normal diff. `corpus` checks that every top-level formula lays out and every file under `tests/corpus/errors` fails as expected.

## Inspect the whole corpus visually

```sh
just report
```

Open `target/mathwright-report.html` in a browser.
Each card contains the TeX source, inline SVG preview and Scene metrics.

## Check deterministic Scene hashes

```sh
cargo run --locked -q -p mathwright-cli -- golden --hash
```

The command prints the aggregate SHA-256 over postcard serializations of the corpus.
Native, qemu-aarch64 and WASI builds must print the same value in CI.

## Validate PDF documents

```sh
cargo run --locked -q -p mathwright-cli -- render \
  '\frac{a+b}{c} = \sqrt{x^2}' \
  --display --size 32 --pdf target/pdf-smoke.pdf
qpdf --check target/pdf-smoke.pdf
pdfinfo target/pdf-smoke.pdf
```

The PDF backend tests also verify fixed page sizes, colors, alpha ExtGState resources and UTF-16BE titles.

## Build and gate the WASM package

```sh
just web-build
```

`just web-build` builds both browser profiles and enforces a 3 MiB raw and 1.25 MiB gzip budget for the full engine and a 2.5 MiB raw and 1 MiB gzip budget for the slim engine.
The WASM class can be smoke-tested under Node with a Node.js target build.

```sh
wasm-pack build crates/mathwright-wasm --target nodejs --release --out-dir pkg-node
```

Exercise `renderSvg`, `renderRgba`, `renderPdf` and `renderMathMl` against a font loaded from `fonts/`.

## Verify custom font subsets

```sh
cargo run --locked -q -p mathwright-cli -- verify-font \
  /tmp/mathwrightlm-Subset.otf --corpus tests/corpus \
  --reference fonts/latinmodern-math.otf
```

The command lays out every corpus formula with the candidate and reference fonts and compares postcard bytes.

## Run fuzz targets

```sh
cd fuzz
cargo fuzz run fuzz_parse
cargo fuzz run fuzz_layout
cargo fuzz run fuzz_font
cargo fuzz run fuzz_scene
```

Fuzz targets must never panic and must return structured errors for invalid input.

## Check the documentation site

```sh
just check-docs
```

The recipe verifies the committed formula assets, builds the Astro site, runs Astro type checks, validates internal links, anchors and README publication URLs, checks English and Russian page parity and runs the Playwright site scenarios.
It needs the website dependencies and Playwright Chromium installed locally.

Open the site locally with `just docs` or `cd website && npm run dev`.
`just docs` builds the WASM package first, while `npm run dev` requires a prior `just web-build`.
Both bind a free loopback port and stage local Playground and formula assets before starting Astro.

## Check the C ABI smoke

```sh
cargo build --locked -p mathwright-ffi
cc -std=gnu11 -Wall -Wextra -I include ffi-tests/main.c \
  -L target/debug -lmathwright_ffi -Wl,-rpath,"$PWD/target/debug" \
  -lm -ldl -lpthread -o target/ffi-smoke
./target/ffi-smoke fonts/latinmodern-math.otf
```

CI also verifies that the generated headers match `include/mathwright.h` and `crates/mathwright-ffi/include/mathwright.h`.

## Check the desktop viewer

```sh
cargo check --locked -p mathwright-viewer --all-targets
cargo clippy --locked -p mathwright-viewer --all-targets -- -D warnings
```

The viewer needs a display server to run interactively.
Use `just viewer` on a desktop session and export SVG, PNG and PDF from the viewer.

## Check the web playground

```sh
just playground
```

Open the printed loopback URL and switch between SVG, Canvas, PNG and MathML views.
Use both Latin Modern Math and STIX Two Math in the font selector.
Open Examples to check grouped previews, pan and zoom the Canvas, change its ink color, copy MathML and download the PDF from the action row.
