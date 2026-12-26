# mathwright-viewer

Desktop viewer and exporter for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/fraction-root-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/fraction-root-light.svg">
  <img src="../../website/assets/readme/fraction-root-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

An `eframe` and `egui` workbench for editing TeX, previewing the raster Scene and exporting SVG, PNG or vector PDF.

- Bundled Latin Modern Math and STIX Two Math fonts with TeX presets and syntax highlighting.
- Metric cards and layout warnings beside the live preview.
- `System`, `Light` and `Dark` themes with theme-aware preview ink.
- PNG exports with `Transparent`, `White` or `Dark` backgrounds and independent PNG/PDF ink.
- SVG exports keep `currentColor` for theme-aware embedding.

## Run

```sh
cargo run -p mathwright-viewer
```

The viewer is excluded from `default-members`, so core builds do not pull GUI dependencies.
On a headless machine use `cargo check -p mathwright-viewer`, or `xvfb-run -a cargo run -p mathwright-viewer` for a smoke run.

Exports write `formula.svg`, `formula.png` and `formula.pdf` into the export directory, which defaults to `exports`.

See [use the desktop viewer](https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/).
