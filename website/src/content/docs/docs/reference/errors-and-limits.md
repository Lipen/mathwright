---
title: "Errors and limits reference"
description: "All fallible APIs return MathwrightError."
---

## Error type

All fallible APIs return `MathwrightError`.
It lives in `mathwright-font` so the font layer, core, adapters and FFI share one type.

| Variant | Fields | Message prefix |
|---|---|---|
| `Parse` | `message`, `offset`, `line`, `col` | `parse error at <line>:<col>:` |
| `Unsupported` | `command`, `offset` | `unsupported command: \` + command |
| `MissingGlyph` | `font`, `what: GlyphRef`, `context` | `missing glyph:` |
| `Font` | `message` | `font error:` |
| `ResourceLimit` | `kind: LimitKind`, `limit`, `actual` | `resource limit exceeded:` |
| `Frontend` | `code`, `message`, `offset`, `path`, `format` | format-specific message |
| `Scene` | `message` | `scene error:` |
| `Render` | `message` | `render error:` |
| `Internal` | `message` | `internal error:` |

`error.message()` returns the stable English prefix string, and `Display` delegates to it.
`Parse` offsets are byte positions in the UTF-8 input, and `line` and `col` are 1-based with `col` counted in characters.

`GlyphRef` is `Char(char)`, `Glyph(u32)` or `Name(String)`, and its `Display` prints `U+XXXX 'c'`, `glyph #id` or the name.

## Warnings

Diagnostics use `Diagnostic { code, stage, severity, message, span, input_format, details }` with schema [`diagnostic/1`](../schemas/).
They are returned in `LayoutOutput.diagnostics`, `Inspection.diagnostics`, validation reports and agent response envelopes.
Frontend losses become warning diagnostics with stage `input`, severity `warning` and the selected input format.
Typical warnings cover explicit frontend approximations, fallback of styled glyphs and missing `\text{}` glyphs rendered as `.notdef`.

Resource-limit diagnostics include `details.limit_name`, `details.limit` and `details.actual`.
Missing-glyph diagnostics include `details.font`, `details.glyph`, `details.context` and `details.required_capability`.
For `GlyphRef::Char`, `details.glyph` contains `char` and `code_point`.
For `GlyphRef::Glyph`, it contains `glyph_id`.
For `GlyphRef::Name`, it contains `name`.

## Resource limits

`Limits` controls parser, layout and raster protection.
Defaults live in `mathwright_core::limits::Limits::default`.

| Field | Default | LimitKind | Effect |
|---|---|---|---|
| `max_input_bytes` | 4096 | `InputBytes` | Rejects larger input before parsing |
| `max_scene_items` | 4096 | `SceneItems` | Rejects Scenes with too many paint items |
| `max_recursion_depth` | 64 | `RecursionDepth` | Rejects deeper group and command nesting |
| `max_nodes` | 16384 | `Nodes` | Rejects larger Math IR trees |
| `max_depth` | 64 | `Depth` | Rejects deeper Math IR trees and structured inputs |
| `max_source_map_entries` | 4096 | `SourceMapEntries` | Rejects larger source maps |
| `max_grid_rows` | 128 | `GridRows` | Rejects grids with more rows |
| `max_grid_columns` | 128 | `GridColumns` | Rejects grids with more columns |
| `max_fonts` | 32 | `Fonts` | Rejects more registered fonts |
| `max_font_bytes` | 16777216 | `FontBytes` | Rejects larger registered font data |
| `max_output_bytes` | 16777216 | `OutputBytes` | Rejects larger rendered artifacts |
| `max_assembly_extenders` | 64 | `AssemblyExtenders` | Rejects huge stretchy glyph assemblies |
| `max_dimension_px` | 8192 | `Dimension` | Rejects raster images with a larger side |
| `max_pixels` | 16777216 | `Pixels` | Rejects raster images with more pixels |
| `max_font_size_px` | 512 | `FontSize` | Rejects larger render scale |
| `max_cache_entries` | 256 | none | Layout cache entry capacity |

`LimitKind::as_str` returns stable names: `input_bytes`, `scene_items`, `recursion_depth`, `assembly_extenders`, `dimension`, `pixels`, `font_size`, `nodes`, `depth`, `source_map_entries`, `fonts`, `font_bytes`, `grid_rows`, `grid_columns`, `output_bytes` and `cancelled`.
`Cancelled` reports an OHOS background task cancelled by a font generation change.
The engine enforces input, cache and parse limits, while the raster backend enforces pixel, dimension and font-size limits.
CLI limit flags only tighten the defaults and are listed in the [CLI reference](../cli/).

## Font and glyph errors

`Font` reports missing or malformed tables such as missing `MATH`, bad cmap data, unsupported outlines or invalid glyph indices.
A font without `MATH` is rejected at registration.
A missing math glyph never falls back to a system font.
Depending on the context it becomes `MissingGlyph` or a `.notdef` glyph with a warning.

## Scene and render errors

[`Scene`](../scene-format/) covers validation failures from `Scene::validate` and postcard or JSON format problems.
`Render` covers backend failures such as a glyph id outside the font, a glyph with no outline, invalid scene data or a backend geometry failure.
Adapters map these categories to numeric codes.

## Adapter error codes

| Kind | Code | Offsets |
|---|---|---|
| `invalid_argument` | 1 | no |
| `parse` | 2 | yes |
| `unsupported` | 3 | yes |
| `missing_glyph` | 4 | no |
| `font` | 5 | no |
| `resource_limit` | 6 | no |
| `scene` | 7 | no |
| `render` | 8 | no |
| `internal` | 9 | no |
| `ir` | 10 | no |
| `frontend` | 11 | yes |

WASM throws `Error` with `name = "MathwrightError"`, `kind`, `code` and optional `offset`.
OHOS throws native errors with message `<message>` or `MW:<code>:<message>` and `MW:<code>@<offset>:<message>`.
The OHOS helper `parseMathwrightError(error)` returns `{ code, offset?, message }` and defaults to code 9 for unknown messages.
The C ABI returns `mw_status` values such as `MW_OK`, `MW_ERR_PARSE`, `MW_ERR_UNSUPPORTED`, `MW_ERR_MISSING_GLYPH`, `MW_ERR_FONT`, `MW_ERR_RESOURCE_LIMIT`, `MW_ERR_IR`, `MW_ERR_FRONTEND`, `MW_ERR_SCENE` and `MW_ERR_RENDER`.
Frontend errors preserve a stable machine code, a source span or structured path and the selected input format.
Typst math frontend errors use stable `typst_*` codes with stage `input`, format `typst-math` and byte spans in the original input.
OMML frontend errors use `omml_syntax`, `omml_invalid_structure`, `omml_unsupported`, `omml_invalid_property` and `omml_ir_invalid` with stage `input`, format `omml` and byte spans, and loss warnings use `dropped_visual_property`, `approximated_style` and `dropped_document_hint`.
New TeX commands use `parse` for misplaced `\middle` and malformed arguments, `invalid_argument` for invalid `\genfrac` thickness or delimiters and `unsupported` for unsupported `\genfrac` styles.
Their diagnostics include byte spans, the command name and argument details where applicable with stage `input`.
Typst math option values are checked for types, ranges, duplicates and required arguments and invalid values return `typst_invalid_option`, while recognized constructs outside the subset return `typst_unsupported`.

## CLI exit codes

| Exit code | Meaning |
|---|---|
| 0 | Success |
| 1 | Formula parse, layout, verification failure or mismatched corpus |
| 2 | CLI usage, file I/O or environment error |

With `--json`, parse, layout, rendering limit and verification failures write one [`agent-response/1`](../agent-surface/) envelope to stdout with `ok: false` and structured diagnostics.
Diagnostics carry `code`, `stage`, `severity`, `message`, `span`, `input_format` and `details`.
Without `--json`, new agent commands write structured diagnostic JSON to stderr while `render --inspect` keeps its legacy error JSON. `verify-font --corpus` exits 1 when any corpus formula differs from the reference font.
