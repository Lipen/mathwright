---
title: "Scene format reference"
description: "Scene is an internal engine format, while trace/1 is the public editor geometry contract."
---

A `Scene` is the internal display list between layout and any backend.
Scene is not a public interchange standard and carries no external compatibility promise.
Coordinates and sizes are in `em` relative to the formula's root font size.
Y grows upward and the baseline is `y = 0`.
Extents satisfy `width >= 0`, `ascent >= 0` and `descent >= 0`.
Coordinates above the baseline are positive and coordinates below the baseline are negative.

## Internal status

`SCENE_FORMAT_VERSION` is `1` and is stored in `Scene.version`.
`LAYOUT_VERSION` is also `1` and is an internal algorithm version.
Both internal versions appear only in the `internal` block of `capabilities/1`.
Internal versions are not listed in `capabilities.schemas` and are not public contracts.

Serialized Scenes exist for tests, debugging and IPC inside the Mathwright ecosystem.
Do not store a serialized Scene as the long-term source of a document in a notebook, painter or editor.
Store the source text and input format, then rebuild the Scene deterministically when needed.
Payloads from other Scene versions are rejected without converters or migration shims.

`mw_scene_serialize` and `mw_scene_deserialize` remain in the C ABI as experimental functions.
They do not promise payload portability between package versions.
Hosts may expose Scene serialization behind an explicit feature or operation, and capabilities mark it as experimental.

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
A `None` color means the render backend default in resolved color mode or `currentColor` in theme-aware mode.
Draw commands expose the same color policy through `paint` values `resolved` and `theme`.
SVG defaults to `currentColor` across all hosts.
Raster and PDF require resolved colors and reject `currentColor`.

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
`GroupKind` values are `Row`, `Fraction`, `Radical`, `Scripts`, `Delim`, `Accent`, `Environment`, `Text` and `Op`.
`tex` optionally stores the source snippet for debugging.
Groups are advisory metadata and do not affect painting order.

## Text runs

`text_runs` stores semantic Unicode text for contiguous ranges of glyph items.
Ranges are sorted, non-overlapping and contain only `Glyph` items.
Uncovered glyphs are allowed and let backends fall back to font cmap or glyph-name mapping.
A text run may cover one glyph with multi-codepoint text or several glyphs for one semantic unit, such as a stretchy delimiter or shaped text cluster.
A glyph item keeps the selected font id, including fonts selected through the text fallback chain.

## Invariants checked by `Scene::validate`

- `version` is `1`.
- `width`, `ascent` and `descent` are finite and non-negative.
- Every glyph and path coordinate is finite.
- Glyph `size` is positive and at most `8.0`.
- Rule `width` and `thickness` are finite and non-negative.
- Group ranges have `start <= end <= items.len()`.
- Text run ranges are non-empty, sorted, non-overlapping and contain only glyph items, and `text` is non-empty.
- Every `Stroke.width` is finite and positive.

Glyph ids are validated by each backend against the active font set.

## Binary encoding

`SceneFormat::Postcard` writes the 4-byte magic `MWSC` followed by a postcard-encoded `Scene` at internal version `1`.
`deserialize` accepts both magic-prefixed postcard and JSON bytes in the internal format.
JSON serialization includes `text_runs` in declaration order.
Because postcard is deterministic, equal Scenes always produce equal bytes.

## Public editor geometry: `trace/1`

Editor hosts use the public `trace/1` schema for scene-space geometry, hit-testing and source selection.
Trace is built from one layout Scene and its virtual model without a second parse or layout.
Coordinates are in `em` with y pointing up, the origin at the left edge of the scene root and the root baseline at `y = 0`.
Each block carries `id`, `parent`, `role`, `ir_node`, `source_span`, `item_range`, `group_index`, `x`, `baseline`, `width`, `ascent`, `descent` and optional `ink_bounds`.
Block coordinates are absolute to the scene root rather than parent-relative.
The optional `items` array carries per-item `index`, `block_id`, `bounds` and `generated` for generated geometry such as fraction rules.
The `text_runs` array carries visible semantic text with item ranges and owning block ids.
A trace filter can omit the per-item bounds array for lighter responses, and the C ABI trace filter also carries a text-run inclusion flag.
Hit-testing uses half-open `[left, right)` and `[bottom, top)` intervals, prefers the deepest containing block and returns the root with a fallback flag on a miss.
Selection rectangles take a UTF-8 source byte span and return highlight boxes in scene `em`.
Trace byte spans follow the shared UTF-8 wire convention, and hosts convert them to UTF-16 offsets when their string model requires it.

`measurements/1` provides inline geometry without trace overhead.
Its `baseline` equals `ascent`, measured downward from the top of the box in the payload units.
Its `ink_bounds` is populated from real glyphs, rules and paths and is `null` only for an empty formula without ink.
The `measurements/1` schema exposes `layout_fingerprint` and no separate layout version field.

## Model bindings and source locations

`math-model/1` carries optional `scene_bindings` and `scene_group_bindings` that map Scene items and groups back to model blocks.
Each `ModelSceneBinding` has `block_id`, a half-open `item_range` and an origin (`direct`, `generated` or `fallback`).
Bindings form a contiguous ordered partition of `Scene.items`, while source spans stay on `ModelBlock` and `MathIrDocument.source_map` rather than duplicating into Scene.
The public virtual model contains `ink_bounds` in block geometry and omits synthetic block baselines, which belong to `trace/1`.
`mathwright_ir::SourceIndex::location(byte_offset)` converts a UTF-8 byte offset into a one-based `SourceLocation` with a scalar-value column for editors and click-to-edit hosts.

## Validation and errors

`Scene::validate` returns `SceneError` with a message describing the first violated invariant.
Backends additionally validate glyph ids and return `MathwrightError::Render` with a message when a glyph cannot be drawn.
Backends never panic on malformed but finite Scene data.
