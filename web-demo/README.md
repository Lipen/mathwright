# Mathwright Playground

The playground is a single static page backed by the Mathwright WASM build.
It runs TeX, UnicodeMath, MathML and AST JSON inputs locally in the browser.

## Run locally

```sh
just web-demo
```

The recipe builds the WASM package, stages the page, WASM package, fonts and README into `target/web-demo`, and serves that directory on `127.0.0.1` with a free port.
Pass an explicit port with `just web-demo 8765` when needed.

```sh
just web-stage
uv run --no-project python -u -m http.server 8765 --bind 127.0.0.1 --directory target/web-demo
```

The page fetches Latin Modern Math and STIX Two Math from the staged `fonts/` directory, so `file://` URLs do not work.

## Features

- Input formats: TeX subset, UnicodeMath, MathML Core, AST JSON and automatic detection.
- Samples for fractions, roots, sums, matrices, limits, integrals, font styles and an intentional error.
- Render tabs: SVG, Canvas `Path2D`, RGBA PNG, vector PDF and MathML Core.
- Data tabs: Parse, Inspect, Measure, Validate and Capabilities JSON without rendering.
- Font switch between Latin Modern Math and STIX Two Math.
- Download SVG, PNG and PDF or copy MathML.
- Errors show the `MathwrightError` name, code, kind, offset and message.

The same files are staged into the documentation site by `just docs-stage-playground` and shown on the Playground page.
