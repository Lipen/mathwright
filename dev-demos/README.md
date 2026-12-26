# Mathwright dev demos

This directory holds raw, focused development probes for individual Mathwright features.
They are internal workbenches for inspecting behavior in a browser during development.
They are not public examples, documentation pages, or Playground pages.
They are intentionally kept out of `website/` and `playground/`.

## Run the catalog

```sh
just dev-demos
```

The recipe is private and hidden from the default `just --list` output so it does not look like a public example recipe.
Use `just --list --include-private` or read this file to find it again.
Pass an explicit port with `just dev-demos 8765` when needed.

The recipe builds the WASM package, stages the catalog, shared assets, WASM package and fonts into `target/dev-demos`, and serves that directory on `127.0.0.1` with a free port.
The catalog page lists every entry in `catalog.json`.
Each probe lives in its own folder and is linked by a relative path such as `web-component/`.
Shared runtime assets are served from `/pkg/` and `/fonts/` in the staged directory, so pages run locally without a CDN.

## Add a probe

1. Create `dev-demos/<feature>/index.html`.
2. Add an entry to `dev-demos/catalog.json` with `title`, `description`, `path` and `tags`.
3. Keep the page focused on one feature or one narrow behavior.
4. Add `<div data-dev-header data-home="../"></div>` at the top of the body, load `../theme-init.js` in the head and call `setupDevHeader()` from `../header.js`; the shared header handles the home link and theme select.
5. Use `dev-demos.css` for consistent neutral styling and make the page readable without pretending to be user-facing documentation.
6. Run `just dev-demos` and verify the page in a browser.

The catalog is intentionally build-free: plain HTML, CSS and JavaScript only.
