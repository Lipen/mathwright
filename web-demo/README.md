# Mathwright Playground

The playground is a single static page backed by the Mathwright WASM build.
It runs TeX, Typst math, UnicodeMath, MathML, OMML and AST JSON inputs locally in the browser.

## Run locally

```sh
just web-demo
```

The recipe builds the WASM package, stages the page, WASM package, fonts and README into `target/web-demo`, and serves that directory on `127.0.0.1` with a free port.
Pass an explicit port with `just web-demo 8765` when needed.

```sh
just web-stage
python3 -u -m http.server 8765 --bind 127.0.0.1 --directory target/web-demo
```

The page fetches Latin Modern Math and STIX Two Math from the staged `fonts/` directory, so `file://` URLs do not work.

## Features

- Input formats: TeX, Typst math, UnicodeMath, MathML Core, OMML, AST JSON and automatic detection.
- Live reactive rendering with debounce plus immediate Ctrl/Cmd + Enter and explicit Render button.
- Syntax-highlighted source editor for all input formats with synchronized scrolling, plus matching token colors in the Examples dialog.
- Top toolbar with input format, font, size, display, live and Right/Below render layout controls.
- Source format chip beside the editor heading and structured layout metrics beneath the preview.
- Examples dialog under the editor with live SVG previews grouped by format and a color-coded format heading.
- Render mode with SVG, Canvas `Path2D`, RGBA PNG and MathML Core views.
- Canvas pan, zoom controls, reset, keyboard shortcuts and Theme, Black, White and Custom ink colors.
- PNG background presets (Transparent, White, Dark and Custom) with a viewport-clamped color picker and contrast-aware default ink.
- Partial text selection, Select all and selection-aware Copy for MathML and JSON outputs.
- Inspect & data mode with Parse, Inspect, Measure, Validate, Capabilities, Fonts and Exports tabs.
- Font metrics and coverage table in the Fonts tab.
- Export sizes and SHA-256 hashes for SVG, PDF, MathML and Canvas commands in the Exports tab.
- Font switch between Latin Modern Math and STIX Two Math.
- Download SVG, PNG and vector PDF from the action row, with PDF generated on demand.
- Errors show the `MathwrightError` name, code, kind, UTF-16 span start and message.
- Failed inputs keep the last valid render visible with an error badge in the stage corner.

The same files are staged into the documentation site by `just docs-build` and shown on the Playground page.
