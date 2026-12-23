---
title: "Errors and limits reference"
description: "All fallible APIs return MathwrightError or its structured ErrorInfo descriptor."
---

## Error type

All fallible Rust APIs return `MathwrightError`.
It lives in `mathwright-font` so the font layer, core, adapters and FFI share one type.

`MathwrightError::info(input_format)` converts an error into the canonical `ErrorInfo` descriptor.
`InputError::info()` does the same for frontend errors.
`ErrorInfo::to_diagnostic()` produces the shared `Diagnostic` used by agent envelopes and reports.

| Variant | Fields | Message prefix |
|---|---|---|
| `Parse` | `message`, `offset`, `line`, `col` | `parse error at <line>:<col>:` |
| `Unsupported` | `command`, `offset` | `unsupported command: \` + command |
| `MissingGlyph` | `font`, `what: GlyphRef`, `context` | `missing glyph:` |
| `Font` | `message` | `font error:` |
| `ResourceLimit` | `kind: LimitKind`, `limit`, `actual` | `resource limit exceeded:` |
| `Frontend` | `code`, `message`, `span`, `path`, `format` | format-specific message |
| `Scene` | `message` | `scene error:` |
| `Render` | `message` | `render error:` |
| `Internal` | `message` | `internal error:` |

`error.message()` returns the stable English prefix string, and `Display` delegates to it.
`Parse` offsets are byte positions in the UTF-8 input, and `line` and `col` are 1-based with `col` counted in characters.
`MathwrightError::span()` and `offset()` expose the input byte range when available.

`GlyphRef` is `Char(char)`, `Glyph(u32)` or `Name(String)`, and its `Display` prints `U+XXXX 'c'`, `glyph #id` or the name.

## Canonical error descriptor

`ErrorInfo` is the single structured error contract across core and hosts.

| Field | Meaning |
|---|---|
| `kind` | Coarse category from `ErrorKind` |
| `code` | Specific machine-readable code |
| `stage` | Processing stage: `input`, `ir`, `font`, `layout`, `scene`, `render` or `host` |
| `message` | Human-readable English message |
| `span` | Optional byte range in the source input |
| `format` | Optional input format identifier |
| `path` | Optional structured path or JSON pointer |
| `details` | Optional kind-specific JSON object |

`code` equals `kind.as_str()` for every category except `frontend`, where it keeps the specific frontend code such as `typst_invalid_option` or `omml_syntax`.
The string `code` is not globally unique across categories: a TeX frontend option error can use `code = "invalid_argument"` with `kind = "frontend"` and status 11, while host argument validation uses `kind = "invalid_argument"` and status 1.
`kind` and the numeric status are authoritative whenever the same string appears in different categories.
`ErrorInfo::to_diagnostic()` writes `path` into `details.path` without dropping other detail keys.

| Kind | Code | C ABI status | Offsets | Level |
|---|---|---|---|---|
| `invalid_argument` | `invalid_argument` | 1 | no | host boundary |
| `parse` | `parse` | 2 | yes | core |
| `unsupported` | `unsupported` | 3 | yes | core |
| `missing_glyph` | `missing_glyph` | 4 | no | core |
| `font` | `font` | 5 | no | core |
| `resource_limit` | `resource_limit` | 6 | no | core |
| `scene` | `scene` | 7 | no | core |
| `render` | `render` | 8 | no | core |
| `internal` | `internal` | 9 | no | core |
| `ir` | `ir` | 10 | no | core |
| `frontend` | frontend-specific, for example `typst_*` | 11 | yes | core |
| `cancelled` | `cancelled` | 12 | no | host |
| `io` | `io` | 13 | no | host |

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
Structured frontend errors include `details.path` when a path is available.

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

`LimitKind::as_str` returns stable names: `input_bytes`, `scene_items`, `recursion_depth`, `assembly_extenders`, `dimension`, `pixels`, `font_size`, `nodes`, `depth`, `source_map_entries`, `fonts`, `font_bytes`, `grid_rows`, `grid_columns` and `output_bytes`.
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
Adapters map these categories to numeric statuses.

## Host error surfaces

C ABI failures return `mw_status` and populate the thread-local `mw_error_info_t` snapshot returned by `mw_last_error_info()`.
The snapshot carries `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start` and `span_end`.
The pointer and its strings are valid until the next Mathwright call on the same thread.
`span_start` and `span_end` are `-1` when the span is absent and `format`, `path` and `details_json` are `NULL` when absent.
`mw_last_error()` remains available for its legacy short message.

C++ `mathwright::Error` exposes `status()`, `code()`, `kind()`, `stage()`, `what()`, `format()`, `path()`, `details_json()` and `offset()`.
JVM and Android `MathwrightException` expose `code()` (`ErrorCode`), `status()`, `kind()`, `diagnosticCode()`, `stage()`, `offset()`, `format()`, `path()` and `detailsJson()`.
Apple `MathwrightError` exposes `code`, `kind`, `diagnosticCode`, `stage`, `format`, `offset`, `path`, `detailsJson` and `message`.

WASM, Node and OHOS throw JS `Error` instances with `name = "MathwrightError"` and own properties `status`, `kind`, `code`, `stage`, `message` plus optional `offset`, `span`, `format`, `path` and `details`.
Node and OHOS also export `parseMathwrightError(error)` which returns the same fields and keeps a fallback for legacy `MW:<code>@<offset>:` messages.
OHOS throws `cancelled` with status 12 when a background render is cancelled by a font generation change.

Hosts validate only their boundary: null pointers, lengths, UTF-8, embedded NUL where a C string is required, numeric options, enum values and path confinement.
The core validates input syntax, IR semantics, limits, fonts and Scene invariants.
Hosts do not rewrite engine errors into `invalid_argument` and do not parse message text to recover structured fields.

## CLI and MCP behavior

| Exit code | Meaning |
|---|---|
| 0 | Success |
| 1 | Engine error, preamble compile error or failed verification |
| 2 | CLI usage, file I/O or environment error |

With `--json`, every failure including argument parsing and file I/O writes one [`agent-response/1`](../agent-surface/) envelope to stdout with `ok: false`, and stderr stays free of JSON error payloads.
Without `--json`, engine errors print structured `Diagnostic` JSON to stderr.
A failed `--preamble <FILE>` compile is an engine error with exit code 1, while reading the file is an `io` host error with exit code 2.
Preamble diagnostics set `details.source = "preamble"` and include `details.path` for file preambles.

MCP always returns an `agent-response/1` envelope with `ok: false` and `isError: true` on tool failure and keeps serving requests.
Argument and path confinement errors use `invalid_argument` with `stage = "host"`, file read errors use `io` with `stage = "host"`, and font registration, font selection and preamble compile errors preserve their engine kinds and codes.
JSON-RPC protocol errors remain JSON-RPC error objects.

## Frontend error codes

Frontend errors preserve a stable machine code, a source span or structured path and the selected input format.
Typst math frontend errors use stable `typst_*` codes with stage `input`, format `typst-math` and byte spans in the original input.
OMML frontend errors use `omml_syntax`, `omml_invalid_structure`, `omml_unsupported`, `omml_invalid_property` and `omml_ir_invalid` with stage `input`, format `omml` and byte spans, and loss warnings use `dropped_visual_property`, `approximated_style` and `dropped_document_hint`.
New TeX commands use `parse` for misplaced `\middle` and malformed arguments, `invalid_argument` for invalid `\genfrac` thickness or delimiters and `unsupported` for unsupported `\genfrac` styles.
Their diagnostics include byte spans, the command name and argument details where applicable with stage `input`.
Typst math option values are checked for types, ranges, duplicates and required arguments and invalid values return `typst_invalid_option`, while recognized constructs outside the subset return `typst_unsupported`.
