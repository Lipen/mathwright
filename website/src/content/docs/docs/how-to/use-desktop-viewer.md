---
title: "How to use the Mathwright desktop viewer"
description: "mathwright-viewer is a desktop eframe/egui workbench for editing TeX, inspecting the raster preview and exporting SVG, PNG and PDF."
---

`mathwright-viewer` is a desktop `eframe`/`egui` workbench for editing TeX, inspecting the raster preview and exporting SVG, PNG and PDF.

<figure class="mw-shot mw-shot--wide">
  <img src="/mathwright/assets/docs/viewer-dark.png" alt="Mathwright desktop viewer in dark theme with syntax highlighted TeX input and white formula preview" loading="lazy" />
  <figcaption>The desktop viewer with highlighted TeX input, metric cards and a theme-aware preview.</figcaption>
</figure>

## Run it

```sh
cargo run -p mathwright-viewer
```

The crate is a workspace member but is not part of `default-members`, so core `cargo test` runs do not pull GUI dependencies.
It registers Latin Modern Math and STIX Two Math from the bundled `fonts/` directory.

## Controls

- The top bar switches `System`, `Light` and `Dark` themes.
- Preview math follows the effective theme: light ink on dark backgrounds and black ink on light backgrounds.
- The Examples row loads ready TeX presets for fractions, quadratics, matrices, integrals, sums, cases, aligned equations and limits.
- The TeX source editor supports syntax highlighting for commands, numbers, braces, operators and comments, and shows character and line counts.
- Display style toggles `LayoutOptions.display`.
- The size slider sets pixels per `em` for the preview and export scale.
- The math font selector switches between Latin Modern Math and STIX Two Math.
- The preview shows metric cards for width, ascent, descent, item count and warning count, plus an expandable warning list.
- Export directory defaults to `exports` relative to the working directory.
- PNG background switches between `Transparent`, `White` and `Dark`, and opaque presets pick a contrasting default ink.
- PNG/PDF ink switches between `Black` and `White` independently of the preview theme, while SVG keeps `fill="currentColor"`.
- SVG, PNG and PDF buttons write `formula.svg`, `formula.png` and `formula.pdf` into that directory.

<div class="mw-shot-grid">
  <figure class="mw-shot">
    <img src="/mathwright/assets/docs/viewer-editor.png" alt="Cropped desktop viewer editor panel with syntax highlighted TeX source and example presets" loading="lazy" />
    <figcaption>Highlighted TeX editor, preset buttons and layout controls.</figcaption>
  </figure>
  <figure class="mw-shot">
    <img src="/mathwright/assets/docs/viewer-preview.png" alt="Cropped desktop viewer metrics and rendered formula preview" loading="lazy" />
    <figcaption>Metric cards and rendered preview using the active theme ink.</figcaption>
  </figure>
</div>

The preview is re-rasterized with the current display pixel ratio and theme ink so text stays crisp and readable on HiDPI screens and dark themes.
Switching the theme re-renders the preview without changing export ink.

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
