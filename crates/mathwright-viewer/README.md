# mathwright-viewer

Desktop viewer and exporter for Mathwright.

`mathwright-viewer` is an `eframe` and `egui` application for editing TeX, inspecting a raster preview and exporting the same Scene as SVG, PNG or vector PDF.
It registers the bundled Latin Modern Math and STIX Two Math fonts and shows width, ascent, descent, item count and warnings for the current Scene.

## Run

```sh
cargo run -p mathwright-viewer
```

The viewer is excluded from `default-members`, so core builds do not pull GUI dependencies.
Use `cargo check -p mathwright-viewer` on headless machines, or `xvfb-run -a cargo run -p mathwright-viewer` for a smoke run.

Exports write `formula.svg`, `formula.png` and `formula.pdf` into the configured export directory, which defaults to `exports`.

See [use the desktop viewer](https://lipen.github.io/mathwright/how-to/use-desktop-viewer/).
