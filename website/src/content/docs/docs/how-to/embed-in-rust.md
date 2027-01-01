---
title: "How to embed Mathwright in a Rust application"
description: "Create one Engine per process or per service worker."
---

## Add the dependency

Add the facade crate to `Cargo.toml`.
The `svg` and `pdf` features are enabled by default, and `raster` adds PNG/RGBA output.

```toml
[dependencies]
mathwright = { version = "0.12", features = ["svg", "pdf", "raster"] }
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

`Engine::layout` returns `LayoutOutput { scene, model, diagnostics, ... }` with warnings on the result.
Registering a font updates the cache fingerprint and clears stale cache entries.
A broken file returns `MathwrightError::Font` and leaves the engine unchanged.
`Engine::fonts_report()` returns the `fonts/1` report with roles, fingerprints, metrics, coverage and fallback positions.

## Add text fonts for `\text{}`

Register a text font when you need prose coverage such as Cyrillic, Greek or CJK inside `\text{}`.
Text fonts have role `text` and do not need a `MATH` table.

```rust
let text_bytes: Arc<[u8]> = Arc::from(std::fs::read("fonts/lmroman10-regular.otf").unwrap());
let text_font = engine.register_text_font("lmroman", text_bytes)?;
engine.set_default_text_font(text_font)?;
```

Add ordered fallback fonts for other scripts.

```rust
engine.add_text_font_fallback(cyrillic_font)?;
engine.set_text_font_fallbacks(&[greek_font, symbol_font])?;
```

Fallback works per HarfRust cluster across the ordered chain.
A cluster not covered by any text font uses `.notdef` and emits a `text_missing_glyph` warning with the cluster and tried font ids.
Math glyphs never use this chain and still return fatal `MissingGlyph`.
When no text font is selected, `\text{}` falls back to the default math font.

## Lay out formulas

```rust
let output = engine.layout(r"\lim_{x \to 0} \frac{\sin x}{x} = 1", LayoutOptions { display: true })?;
for warning in &output.warnings {
    eprintln!("warning: {}", warning.message);
}
```

For per-request format, preamble and limits use `RequestOptions`; layout-producing calls use `LayoutRequestOptions`, which adds `WrapOptions` with width and `WrapAlign`.

```rust
use mathwright::{InputFormat, LayoutRequestOptions, WrapAlign, WrapOptions};

let request = LayoutRequestOptions::new()
    .with_format(InputFormat::Tex)
    .with_display(true)
    .with_preamble("\\newcommand{\\R}{\\mathbb{R}}")
    .with_wrap(WrapOptions::from_em(16.0).unwrap().with_align(WrapAlign::Left));
let output = engine.layout_request(r"\R".as_bytes(), &request)?;
```

The cache key includes input bytes, format, display flag, wrap width and alignment, preamble fingerprint, effective limits, layout version and font fingerprint.
Scale and color apply at render time, so they stay out of the layout key.
Request-scoped preambles do not change engine state or clear the shared cache.

## Lay out unfinished input

Partial layout is opt-in through `Engine::layout_partial` and `Engine::layout_partial_request`.
Only explicit `InputFormat::Tex` and `InputFormat::TypstMath` are supported.

```rust
use mathwright::{InputFormat, LayoutOptions};

let partial = engine.layout_partial(b"\\frac{a}{", InputFormat::Tex, LayoutOptions::default())?;
if !partial.complete {
    for part in &partial.incomplete {
        eprintln!("{}: {}", part.code, part.message);
    }
}
```

Strict layout runs first, so complete input shares the strict result and cache path.
Incomplete input returns `PartialLayoutOutput` with `output`, `complete` and `incomplete` markers.
Each `IncompletePart` carries a stable code, a message and an optional byte span.
Recovery handles only unfinished end-of-input constructs, while genuine errors and limits remain errors.

## Speech plan and English fallback

The optional `speech` feature enables `mathwright-speech` through the facade.
`to_speech_document` turns any valid `MathIrDocument` into the neutral `speech/1` tree.
`to_english_text` renders a basic English string for debugging and simple hosts.

```toml
[dependencies]
mathwright = { version = "0.12", features = ["speech"] }
```

```rust
use mathwright::{Limits, parse_tex_ir, to_english_text, to_speech_document};

let ir = parse_tex_ir(r"\lim_{x \to 0} \frac{\sin x}{x}", &Limits::default(), true)?;
let speech = to_speech_document(&ir);
let text = to_english_text(&speech);
assert!(text.contains("the limit as x approaches 0"));
```

`SpeechDocument::to_json` emits `speech/1` and validates the tree before serialization.
The English renderer is a basic reference and does not replace SRE or MathCAT.
Hosts that need localized or screen-reader-tuned speech can consume `speech/1` directly or use MathML with an external engine.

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

`SvgOptions::default()` uses `currentColor`, while a resolved color mode bakes explicit colors.
The raster backend uses the same call shape and requires resolved colors.

```rust
use mathwright::{ColorMode, RasterBackend, RasterOptions, encode_png, render_scene};

let image = render_scene(
    &output.scene,
    engine.fonts(),
    RasterBackend::new(RasterOptions::default()),
    &RenderOptions { color_mode: ColorMode::Resolved, ..opts },
)?;
let png = encode_png(&image)?;
```

For a vector PDF document use the `pdf` feature and `render_pdf`, which also requires resolved colors.

```rust
use mathwright::{PdfOptions, render_pdf};

let pdf = render_pdf(&output.scene, engine.fonts(), &PdfOptions {
    pt_per_em: 24.0,
    ..PdfOptions::default()
})?;
```

## Use the output without a reference backend

A [Scene](../../reference/scene-format/) is an internal list of glyphs, rules and paths in `em` at internal version `1`.
Scene is an internal engine seam without public payload compatibility guarantees.
For application code use `Engine::inspect`, `Engine::measure`, `measurements/1` and standard SVG, PDF, PNG, MathML or `draw-commands/1` outputs.
Backend authors can still use the `mathwright-scene` crate directly with `serialize` and `SceneFormat`.
Use `mathwright_render::scene_to_commands_with_options` for `draw-commands/1` with pixel or `em` units, resolved or theme paint and optional culling.

## Connect Scene items to source

`LayoutOutput.model` contains `scene_bindings` and `scene_group_bindings`.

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

`SourceIndex` counts 1-based lines and Unicode scalar-value columns, and wire spans stay UTF-8 bytes.
Hosts using UTF-16 spans convert them at their boundary.

## Tune limits and caches

```rust
use mathwright::{Limits, LimitsProfile};

engine.set_limits_profile(LimitsProfile::Untrusted);
engine.set_limits(Limits {
    max_input_bytes: 16_384,
    max_cache_entries: 512,
    ..Limits::for_profile(LimitsProfile::Untrusted)
});
```

`set_limits`, `set_limits_profile` and `clear_cache` clear the layout cache.
Every field of `Limits` is literal, including zero.
The named profiles `default` and `untrusted` provide the same profiles exposed in capabilities, CLI and MCP.
Font registration, fallback chain changes and default font changes bump the fingerprint and invalidate cache entries automatically.

## Handle errors

Match on `MathwrightError` to separate caller mistakes from environment problems.
- `InvalidArgument` carries a message.
- `Parse` carries `message`, byte `offset`, `line` and `col`.
- `Unsupported` carries the command name and byte offset.
- `MissingGlyph` carries the font id, `GlyphRef` and layout context.
- `ResourceLimit` carries `LimitKind`, the configured limit and the observed actual value.
- `Frontend` carries a specific code, message, byte span, path, format and optional line and column.
- `Font`, `Ir`, `Scene`, `Render` and `Internal` carry a message.

Convert errors with `error.info(Some(format))` for the structured `ErrorInfo` contract or `error.to_diagnostic(Some(format))` for `diagnostic/1`.
Format errors with `error.message()` for stable English prefixes.
