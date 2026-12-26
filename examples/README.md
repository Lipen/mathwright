# Internal feature micro-demos

This directory is the raw, focused micro-demo shelf for Mathwright features.
It is closer to Rust `examples/` or Bevy examples than to a polished user gallery.
Each page should exercise one feature or one narrow behavior with as little surrounding page as possible.
These pages are allowed to be ugly, dense and diagnostic.
They do not have to be linked from the website, the README or the Playground.

Use them when a feature needs a separate browser or host page to inspect behavior during development.
Promote a page to public documentation only after it is cleaned up and simplified for users.

## Run the catalog

```sh
just examples
```

The recipe builds the WASM package, stages the catalog and shared assets into `target/examples`, and serves that directory on `127.0.0.1` with a free port.
Pass an explicit port with `just examples 8765` when needed.
The catalog page lists every entry in `catalog.json`.

Each micro-demo lives in its own folder and is linked by a relative path such as `web-component/`.
Shared runtime assets are served from `/pkg/` and `/fonts/` in the staged directory, so pages import the local WASM package and fonts directly without a CDN.

## Add a micro-demo

1. Create `examples/<feature>/index.html`.
2. Add an entry to `examples/catalog.json` with `title`, `description`, `path` and `tags`.
3. Keep the page focused on one feature and expose edge cases, events and error states directly in the UI.
4. Run `just examples` and verify the page in a browser.

The catalog is intentionally build-free: plain HTML, CSS and JavaScript only.
