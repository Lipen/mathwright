# Mathwright Playground

Build the browser package from the repository root.

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

Run `just web-demo` to build the WASM package, stage the playground into `target/web-demo` and serve only that directory on `127.0.0.1`.

```sh
just web-demo
```

The recipe runs Python through `uv` and uses port `0` so the operating system picks a free port.
Open the printed loopback URL directly.
Pass an explicit port when you need a stable URL such as `just web-demo 8765`.
The staged directory contains `index.html`, `demo.js`, the WASM `pkg/` and the needed `fonts/` files, so the repository root is never exposed.
A manual server works the same way after `just web-stage`.

```sh
just web-stage
uv run --no-project python -u -m http.server 8765 --bind 127.0.0.1 --directory target/web-demo
```

The page fetches Latin Modern Math and STIX Two Math from the staged `fonts/` directory, so `file://` URLs will not work.
It renders the same Scene through SVG, Canvas `Path2D`, RGBA pixels, a vector PDF document and MathML Core.
Use the tabs to switch output views and the action buttons to download SVG, PNG or PDF or copy MathML.
Ctrl/Cmd + Enter re-renders the formula.
Errors are shown with the thrown `MathWrightError` name, code, offset and message.
