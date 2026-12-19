# Mathwright WASM demo

Build the browser package from the repository root.

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

Serve the repository root over HTTP and open `web-demo/index.html` through that server.

```sh
python3 -m http.server 8080
```

The demo loads `fonts/latinmodern-math.otf` with `fetch`, so `file://` URLs will not work.
The page renders a self-contained SVG preview and shows Scene metrics from `layout()`.
Errors are shown with the thrown `MathWrightError` name, code and message.
