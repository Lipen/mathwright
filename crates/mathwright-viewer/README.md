# mathwright-viewer

Desktop viewer and exporter for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared">
</picture>

`mathwright-viewer` is an `eframe` and `egui` desktop workbench for editing TeX, inspecting a raster preview and exporting the same Scene as SVG, PNG or vector PDF.
It registers the bundled Latin Modern Math and STIX Two Math fonts, offers TeX presets, syntax highlights TeX commands, numbers, braces, operators and comments, switches `System`, `Light` and `Dark` themes with theme-aware preview ink, shows metric cards and warnings, and lets PNG exports choose `Transparent`, `White` or `Dark` backgrounds with independent PNG/PDF ink while SVG keeps `currentColor`.

## Run

```sh
cargo run -p mathwright-viewer
```

The viewer is excluded from `default-members`, so core builds do not pull GUI dependencies.
Use `cargo check -p mathwright-viewer` on headless machines, or `xvfb-run -a cargo run -p mathwright-viewer` for a smoke run.

Exports write `formula.svg`, `formula.png` and `formula.pdf` into the configured export directory, which defaults to `exports`.

See [use the desktop viewer](https://lipen.github.io/mathwright/docs/how-to/use-desktop-viewer/).
