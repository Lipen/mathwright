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

`SCENE_FORMAT_VERSION` is `2` and is stored in `Scene.version`.
Every serialized Scene carries the version so readers can reject incompatible data.
Postcard payloads from version 1 are upgraded on decode by materializing explicit stroke colors.
JSON scenes do not carry legacy migration and must use the current version.

## Structs and enums

| Type | Fields |
|---|---|
| `Scene` | `version: u32`, `width: f64`, `ascent: f64`, `descent: f64`, `items: Vec<SceneItem>`, `groups: Vec<SceneGroup>` |
| `GlyphItem` | `font: FontId`, `glyph: u32`, `x`, `y`, `size: f64`, `color: Option<Color>` |
| `RuleItem` | `x`, `y_top`, `width`, `thickness: f64`, `color: Option<Color>` |
| `PathItem` | `cmds: Vec<PathCmd>`, `fill: Option<Color>`, `stroke: Option<Stroke>` |
| `Stroke` | `width: f64`, `color: Option<Color>` |
| `SceneGroup` | `range: Range<usize>`, `kind: GroupKind`, `tex: Option<Arc<str>>` |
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

## Invariants checked by `Scene::validate`

- `version` is a known schema version.
- `width`, `ascent` and `descent` are finite and non-negative.
- Every glyph and path coordinate is finite.
- Glyph `size` is positive and at most `8.0`.
- Rule `width` and `thickness` are finite and non-negative.
- Group ranges have `start <= end <= items.len()`.
- Every `Stroke.width` is finite and positive.

Glyph ids are validated by each backend against the active font set.

## Binary encoding

`SceneFormat::Postcard` writes the 4-byte magic `MWSC` followed by a postcard-encoded `Scene`. `deserialize` accepts both magic-prefixed postcard and JSON bytes.
JSON serialization uses camelCase field names by default and snake_case for golden snapshots.
Because postcard is deterministic, equal Scenes always produce equal bytes.

## Validation and errors

`Scene::validate` returns `SceneError` with a message describing the first violated invariant.
Backends additionally validate glyph ids and return `MathwrightError::Render` with a message when a glyph cannot be drawn.
Backends must not panic on malformed but finite Scene data.
