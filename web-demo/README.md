# Mathwright Playground

Build the browser package from the repository root.

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

Serve the repository root over HTTP with `just web-demo` and open the printed loopback URL followed by `/web-demo/index.html`.

```sh
just web-demo
```

The recipe runs Python through `uv` and binds `127.0.0.1` on a free port chosen by the operating system.
Pass an explicit port when you need a stable URL such as `just web-demo 8765`.
A manual server works the same way.

```sh
uv run --no-project python -u -m http.server 8765 --bind 127.0.0.1
```

The page loads Latin Modern Math and STIX Two Math from `fonts/` with `fetch`, so `file://` URLs will not work.
It renders the same Scene through SVG, Canvas `Path2D`, RGBA pixels, a vector PDF document and MathML Core.
Use the tabs to switch output views and the action buttons to download SVG, PNG or PDF or copy MathML.
Ctrl/Cmd + Enter re-renders the formula.
Errors are shown with the thrown `MathWrightError` name, code, offset and message.
