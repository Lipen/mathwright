# How to verify Mathwright rendering

Mathwright checks layout in several independent ways.
Use the full check once before a change is ready and use individual recipes while iterating.

## Run all local checks

```sh
just check-all
```

This runs formatting, clippy, workspace tests, rustdoc, `cargo deny`, viewer clippy and a PDF smoke test.
The PDF smoke test runs `qpdf --check` when `qpdf` is installed.

## Run the core checks manually

```sh
just fmt-check
just clippy
just test
just doc
just deny
just clippy-viewer
```

`cargo test --locked` covers frontend conformance and limits, shared errors and losses, parser limits, layout geometry, Scene invariants and serialization, font oracles, SVG output, raster pixel goldens, PDF structure and MathML output.
PDF tests call `qpdf --check` automatically when `qpdf` is on `PATH`.

## Compare golden snapshots

```sh
just golden
just golden-update
just corpus
```

`golden` compares Scene JSON and SVG snapshots under `tests/corpus/snapshots`.
`golden-update` rewrites snapshots with insta and should be reviewed as a normal diff.
`corpus` checks that every top-level formula lays out and every file under `tests/corpus/errors` fails as expected.

## Inspect the whole corpus visually

```sh
just report
```

Open `target/mathwright-report.html` in a browser.
Each card contains the TeX source, inline SVG preview and Scene metrics.

## Check deterministic Scene hashes

```sh
just hash
```

The command prints the aggregate SHA-256 over postcard serializations of the corpus.
Native, qemu-aarch64 and WASI builds must print the same value in CI.

## Validate PDF documents

```sh
just pdf-smoke
qpdf --check target/pdf-smoke.pdf
pdfinfo target/pdf-smoke.pdf
```

The PDF backend tests also verify fixed page sizes, colors, alpha ExtGState resources and UTF-16BE titles.

## Build and gate the WASM package

```sh
just web-build
just web-size
```

`web-size` enforces the CI limits of 2.5 MiB raw and 800 KiB gzip.
The WASM class can be smoke-tested under Node with a Node.js target build.

```sh
wasm-pack build crates/mathwright-wasm --target nodejs --release --out-dir pkg-node
```

Exercise `renderSvg`, `renderRgba`, `renderPdf` and `renderMathMl` against a font loaded from `fonts/`.

## Verify custom font subsets

```sh
just subset-check /tmp/mathwrightlm-Subset.otf
```

The recipe lays out every corpus formula with the candidate and reference fonts and compares postcard bytes.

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
just docs-check
```

The command runs Zensical with strict mode, writes the static site into `site/` and validates every internal link and asset.
Open the site locally with `just docs-serve`, which binds a free loopback port.

## Check the C ABI smoke

```sh
just ffi-smoke
```

The recipe builds `mathwright-ffi`, compiles `ffi-tests/main.c` against `include/mathwright.h` and runs the program on the bundled Latin Modern Math font.

## Check the desktop viewer

```sh
just viewer-check
just clippy-viewer
```

The viewer needs a display server to run interactively.
Use `just viewer` on a desktop session and export SVG, PNG and PDF from the viewer.

## Check the web playground

```sh
just web-build
just web-demo
```

Open the printed loopback URL and switch between SVG, Canvas, PNG and MathML views.
Use both Latin Modern Math and STIX Two Math in the font selector.
Open Examples to check grouped previews, pan and zoom the Canvas, change its ink color, copy MathML and download the PDF from the action row.
