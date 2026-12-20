---
title: "How to use the Mathwright desktop viewer"
description: "mathwright-viewer is a small eframe/egui application for editing TeX, inspecting the raster preview and exporting SVG, PNG and PDF."
---

`mathwright-viewer` is a small `eframe`/`egui` application for editing TeX, inspecting the raster preview and exporting SVG, PNG and PDF.

## Run it

```sh
cargo run -p mathwright-viewer
```

The crate is a workspace member but is not part of `default-members`, so core `cargo test` runs do not pull GUI dependencies.
It registers Latin Modern Math and STIX Two Math from the bundled `fonts/` directory.

## Controls

- TeX source editor supports the same subset as the CLI.
- Display style toggles `LayoutOptions.display`.
- The size slider sets pixels per `em` for the preview and export scale.
- The math font selector switches between Latin Modern Math and STIX Two Math.
- Export directory defaults to `exports` relative to the working directory.
- SVG, PNG and PDF buttons write `formula.svg`, `formula.png` and `formula.pdf` into that directory.

The preview is re-rasterized with the current display pixel ratio so text stays crisp on HiDPI screens.
The header shows width, ascent, descent, item count and warning count for the current Scene.

## Verify on a headless machine

The GUI needs a display server.
On Linux CI run a compile check instead:

```sh
cargo check -p mathwright-viewer
```

For a smoke run without a physical screen use `xvfb-run -a cargo run -p mathwright-viewer` if `xvfb` is installed.

## Notes

The viewer is a demonstration and inspection tool, not the engine core.
The same Scene and options produce identical output through the CLI, the web playground and this application.
