---
title: "How to embed Mathwright in a Rust application"
description: "Create one Engine per process or per service worker."
---

## Add the dependency

Add the facade crate to `Cargo.toml`.
The `svg` and `pdf` features are enabled by default, and `raster` adds PNG/RGBA output.

```toml
[dependencies]
mathwright = { version = "0.5", features = ["svg", "pdf", "raster"] }
```

Use an OpenType MATH font such as `fonts/latinmodern-math.otf` from this repository or your application bundle.

## Register fonts once

Create one `Engine` per process or per service worker.
Font bytes are stored in `Arc<[u8]>` and parsed once during registration.

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

let mut engine = Engine::new();
let bytes: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf").unwrap());
let font = engine.register_math_font("lm-math", bytes)?;
engine.set_default_math_font(font)?;
```

`Engine::layout` returns `LayoutOutput { scene, warnings }`.
Registering a font updates the cache fingerprint and clears stale cache entries.
A broken file returns `MathwrightError::Font` and leaves the engine unchanged.

## Add a text font for `\text{}`

The default `\text{}` shaping uses the math font itself.
Register a text font when you need full prose coverage such as Cyrillic or CJK.

```rust
let text_bytes: Arc<[u8]> = Arc::from(std::fs::read("fonts/NotoSans-Regular.ttf").unwrap());
let text_font = engine.register_text_font("noto-sans", text_bytes)?;
engine.set_default_text_font(text_font)?;
```

Missing glyphs in `\text{}` become `.notdef` plus a warning.
Math glyphs never use system fallback.

## Lay out formulas

```rust
let output = engine.layout(r"\lim_{x \to 0} \frac{\sin x}{x} = 1", LayoutOptions { display: true })?;
for warning in &output.warnings {
    eprintln!("warning: {}", warning.message);
}
```

The cache key is the TeX text, display flag, font fingerprint and layout version.
Scale and color are not part of the key because Scene coordinates are in `em`.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/limit-v2.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1" loading="lazy" />
</figure>

## Render with a backend

```rust
use mathwright::{RenderOptions, SvgBackend, SvgOptions, render_scene};

let opts = RenderOptions {
    px_per_em: 24.0,
    ..RenderOptions::default()
};
let svg = render_scene(&output.scene, engine.fonts(), SvgBackend::new(SvgOptions::default()), &opts)?;
```

The raster backend uses the same call shape.

```rust
use mathwright::{RasterBackend, RasterOptions, encode_png, render_scene};

let image = render_scene(&output.scene, engine.fonts(), RasterBackend::new(RasterOptions::default()), &opts)?;
let png = encode_png(&image)?;
```

For a vector PDF document use the `pdf` feature and `render_pdf`.

```rust
use mathwright::{PdfOptions, render_pdf};

let pdf = render_pdf(&output.scene, engine.fonts(), &PdfOptions {
    pt_per_em: 24.0,
    ..PdfOptions::default()
})?;
```

## Use the output without a reference backend

A [Scene](../../reference/scene-format/) is a plain list of glyphs, rules and paths in `em`.
The Scene is an internal engine seam without public compatibility guarantees.
For application code use `Engine::inspect`, `Engine::measure` and standard SVG, PDF, PNG or MathML outputs.
Backend authors can still use the `mathwright-scene` crate directly with `serialize` and `SceneFormat`.
Use `mathwright_render::scene_to_commands` for pixel-space path strings when building a custom canvas backend.

## Connect Scene items to source

`LayoutOutput.model` contains `scene_bindings` and `scene_group_bindings` so an editor can map a selected Scene item to a `ModelBlock` and its source span.
The Scene itself stays unchanged and keeps glyph ids, rules and paths.

```rust
use mathwright::SourceIndex;

let index = SourceIndex::new(tex);
for binding in &output.model.scene_bindings {
    let block = output.model.blocks.iter().find(|block| block.id == binding.block_id)?.clone();
    if let Some(span) = block.source_span {
        let start = index.location(span.start)?;
        println!("items {:?} -> node {:?} at {}:{}", binding.item_range, block.ir_node, start.line, start.column);
    }
}
```

`SourceIndex` counts 1-based lines and Unicode scalar-value columns; hosts using UTF-16 offsets must convert them before calling `location`.

## Tune limits and caches

```rust
use mathwright::Limits;

engine.set_limits(Limits {
    max_input_bytes: 16_384,
    max_cache_entries: 512,
    ..Limits::default()
});
```

`set_limits` clears the layout cache, and so does `clear_cache`.
The engine also enforces a fixed internal byte budget alongside `max_cache_entries`.
Font registration and default font changes bump the fingerprint and invalidate cache entries automatically.

## Handle errors

Match on `MathwrightError` to separate caller mistakes from environment problems.
- `Parse` carries `message`, `offset`, `line` and `col`.
- `Unsupported` carries the command name and byte offset.
- `MissingGlyph` carries the font id, `GlyphRef` and layout context.
- `ResourceLimit` carries the `LimitKind` and the configured limit value.
- `Font`, `Scene`, `Render` and `Internal` carry a message.

Format errors with `error.message()` for stable English prefixes.
