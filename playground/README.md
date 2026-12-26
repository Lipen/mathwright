# Mathwright Playground

The standalone browser Playground exercises SVG, Canvas, PNG, PDF and MathML output from one layout.

## Run locally

```sh
just playground
```

The recipe builds the WASM package, stages `playground/`, `pkg/`, `fonts/` and the README into `target/playground`, and serves that directory on `127.0.0.1` with a free port.
Pass an explicit port with `just playground 8765` when needed.

The documentation site embeds the same Playground through its `/playground/` route.
Use `just docs` to serve the full site with documentation and the embedded Playground.
