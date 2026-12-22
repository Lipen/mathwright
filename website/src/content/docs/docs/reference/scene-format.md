---
title: "Scene format reference"
description: "A Scene is the intermediate display list between layout and any backend."
---

A `Scene` is the intermediate display list between layout and any backend.
All coordinates and sizes are in `em` relative to the formula's font size.
Y grows upward and the baseline is `y = 0`.
Extents satisfy `width >= 0`, `ascent >= 0` and `descent >= 0`.
Coordinates above the baseline are positive and coordinates below the baseline are negative.

## Schema version

`SCENE_FORMAT_VERSION` is `3` and is stored in `Scene.version`.
Every serialized Scene carries the version so readers can reject incompatible data.
Payloads from versions 1 and 2 are rejected without converters as a deliberate 0.x breaking change.
JSON scenes must use the current version.

## Structs and enums

| Type | Fields |
|---|---|
| `Scene` | `version: u32`, `width: f64`, `ascent: f64`, `descent: f64`, `items: Vec<SceneItem>`, `groups: Vec<SceneGroup>`, `text_runs: Vec<TextRun>` |
| `GlyphItem` | `font: FontId`, `glyph: u32`, `x`, `y`, `size: f64`, `color: Option<Color>` |
| `RuleItem` | `x`, `y_top`, `width`, `thickness: f64`, `color: Option<Color>` |
| `PathItem` | `cmds: Vec<PathCmd>`, `fill: Option<Color>`, `stroke: Option<Stroke>` |
| `Stroke` | `width: f64`, `color: Option<Color>` |
| `SceneGroup` | `range: Range<usize>`, `kind: GroupKind`, `tex: Option<Arc<str>>` |
| `TextRun` | `range: Range<usize>`, `text: Arc<str>` |
| `Color` | `r`, `g`, `b`, `a: u8` |

`GlyphItem.x` is the left edge of the glyph origin in `em`.
`GlyphItem.y` is the baseline position in `em`, with y pointing up.
`GlyphItem.size` is the glyph em size, normally `1.0` with script levels smaller than `1.0`.
`RuleItem.y_top` is the top edge and the rule extends downward by `thickness`.
A `None` color means the renderer's `default_color`, or `currentColor` for SVG when `inherit_color` is enabled.
For a stroked path with `color: None`, SVG emits `currentColor` when `inherit_color` is enabled and otherwise uses `RenderOptions.default_color`.

## Paint items

`SceneItem` has three variants in stable layout order.

- `Glyph(GlyphItem)` references a glyph id in the registered font set.
- `Rule(RuleItem)` is an axis-aligned filled rectangle.
- `Path(PathItem)` is a sequence of vector commands used for radicals, braces and decorative strokes.

`PathCmd` variants are `M(x, y)`, `L(x, y)`, `Q([f64; 4])`, `C([f64; 6])` and `Z`.
The `Q` array is `[cx, cy, x, y]` and the `C` array is `[c1x, c1y, c2x, c2y, x, y]`.
Coordinates are in `em` with y upward.

## Semantic groups

Each group references a half-open range of `items`.
`GroupKind` values are `Row`, `Fraction`, `Radical`, `Scripts`, `Delim`, `Accent`, `Environment`, `Text` and `Op`. `tex` optionally stores the source snippet for debugging.
Groups are advisory metadata and do not affect painting order.

## Text runs

`text_runs` stores semantic Unicode text for contiguous ranges of glyph items.
Ranges are sorted, non-overlapping and contain only `Glyph` items.
Uncovered glyphs are allowed and let backends fall back to font cmap or glyph-name mapping.
A text run may cover one glyph with multi-codepoint text or several glyphs for one semantic unit, such as a stretchy delimiter or shaped text cluster.

## Invariants checked by `Scene::validate`

- `version` is `3`.
- `width`, `ascent` and `descent` are finite and non-negative.
- Every glyph and path coordinate is finite.
- Glyph `size` is positive and at most `8.0`.
- Rule `width` and `thickness` are finite and non-negative.
- Group ranges have `start <= end <= items.len()`.
- Text run ranges are non-empty, sorted, non-overlapping and contain only glyph items; `text` is non-empty.
- Every `Stroke.width` is finite and positive.

Glyph ids are validated by each backend against the active font set.

## Binary encoding

`SceneFormat::Postcard` writes the 4-byte magic `MWSC` followed by a postcard-encoded `Scene`. `deserialize` accepts both magic-prefixed postcard and JSON bytes.
JSON serialization includes `text_runs` in declaration order.
Because postcard is deterministic, equal Scenes always produce equal bytes.

## Model bindings and source locations

`VirtualModel` carries optional `scene_bindings` and `scene_group_bindings` that map Scene items and groups back to model blocks.
Each `ModelSceneBinding` has `block_id`, a half-open `item_range` and an origin (`direct`, `generated` or `fallback`).
Bindings form a contiguous ordered partition of `Scene.items`, while source spans stay on `ModelBlock` and `MathIrDocument.source_map` rather than duplicating into Scene.
`mathwright_ir::SourceIndex::location(byte_offset)` converts a UTF-8 byte offset into a one-based `SourceLocation` with a scalar-value column for editors and click-to-edit hosts.

## Validation and errors

`Scene::validate` returns `SceneError` with a message describing the first violated invariant.
Backends additionally validate glyph ids and return `MathwrightError::Render` with a message when a glyph cannot be drawn.
Backends must not panic on malformed but finite Scene data.
