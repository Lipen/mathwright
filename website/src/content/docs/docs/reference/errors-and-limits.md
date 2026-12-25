---
title: "Errors and limits reference"
description: "All fallible APIs share diagnostic/1, typed error fields, resource-limit profiles and validate-first recovery."
---

## Error model

All fallible Rust APIs return `MathwrightError`.
It lives in `mathwright-font` so the font layer, core, adapters and FFI share one type.
`MathwrightError::info(input_format)` converts an error into the canonical `ErrorInfo` descriptor.
`InputError::info()` does the same for frontend errors.
`ErrorInfo::to_diagnostic()` produces the shared `Diagnostic` payload used by agent envelopes, host surfaces and reports.

| Variant | Fields | Message prefix |
|---|---|---|
| `InvalidArgument` | `message` | `invalid argument:` |
| `Parse` | `message`, `offset`, `line`, `col` | `parse error at <line>:<col>:` |
| `Unsupported` | `command`, `offset`, `line`, `column` | `unsupported command: \` + command |
| `MissingGlyph` | `font`, `what: GlyphRef`, `context` | `missing glyph:` |
| `Font` | `message` | `font error:` |
| `ResourceLimit` | `kind: LimitKind`, `limit`, `actual` | `resource limit exceeded:` |
| `Frontend` | `code`, `message`, `span`, `path`, `format`, `details`, `line`, `column` | format-specific message |
| `Ir` | `message` | `ir error:` |
| `Scene` | `message` | `scene error:` |
| `Render` | `message` | `render error:` |
| `Internal` | `message` | `internal error:` |

`error.message()` returns the stable English prefix string, and `Display` delegates to it.
`MathwrightError::span()` and `offset()` expose the input byte range when available.
`GlyphRef` is `Char(char)`, `Glyph(u32)` or `Name(String)`, and its `Display` prints `U+XXXX 'c'`, `glyph #id` or the name.
Host filesystem and environment failures use `ErrorInfo` with `kind = io` and `stage = host`, including CLI and MCP file errors.

## Diagnostic and ErrorInfo fields

`Diagnostic` is the single canonical payload for errors, warnings and explicit losses with schema [`diagnostic/1`](../schemas/).
`ErrorInfo` adds the coarse `kind` category and the same typed fields for structured host errors.

| Field | Meaning |
|---|---|
| `code` | Stable specific machine-readable code |
| `kind` | Coarse category from `ErrorKind` for `ErrorInfo` |
| `stage` | Processing stage: `input`, `ir`, `font`, `layout`, `scene`, `render` or `host` |
| `severity` | `error`, `warning` or `info` for `Diagnostic` |
| `message` | Human-readable English message |
| `span` | Optional UTF-8 byte range in the source input with `start` and `end` |
| `line`, `column` | Optional 1-based line and column in Unicode scalar values |
| `input_format`, `format` | Optional input format identifier |
| `path` | Optional structured path or JSON Pointer |
| `details` | Optional kind-specific JSON object |
| `command` | Optional unsupported command name |
| `limit_name`, `limit`, `actual` | Typed resource-limit fields |
| `glyph_font`, `glyph_code_point`, `glyph_id`, `glyph_name` | Typed missing-glyph fields |
| `context` | Optional layout, font or source context |

`ErrorInfo::to_diagnostic()` preserves typed fields and writes `path` into `details.path` without dropping other detail keys.
Hosts read the typed fields directly instead of parsing message text or extracting them from `details_json`.
Request-scoped preamble failures keep the normal structured error with `format = "tex"` and `details.source = "preamble"`.

## ErrorKind table

`ErrorKind` and `mw_status` are continuous from 1 to 12.
`Cancelled` is not part of the shared error model, and cancellation of async host wrappers is host policy.
`Io` occupies status 12, which also means OHOS `renderRgbaAsync` no longer uses status 12 for cancellation.

| Kind | Code | C ABI status | Offsets | Stage |
|---|---|---|---|---|
| `invalid_argument` | `invalid_argument` | 1 | optional | `host` |
| `parse` | `parse` | 2 | yes | `input` |
| `unsupported` | `unsupported` | 3 | yes | `input` |
| `missing_glyph` | `missing_glyph` | 4 | no | `font` |
| `font` | `font` | 5 | no | `font` |
| `resource_limit` | `resource_limit` | 6 | no | depends on the limit |
| `scene` | `scene` | 7 | no | `scene` |
| `render` | `render` | 8 | no | `render` |
| `internal` | `internal` | 9 | no | `host` |
| `ir` | `ir` | 10 | no | `ir` |
| `frontend` | format-specific code | 11 | yes | `input` |
| `io` | `io` | 12 | no | `host` |

For every category except `frontend`, `code` equals `kind.as_str()`.
A frontend error keeps its specific code such as `typst_invalid_option` or `omml_syntax` while `kind` stays `frontend` and the numeric status stays 11.
`kind` and the numeric status are authoritative when the same string appears in different categories.

## Source offsets

Wire schemas and the C ABI always report source positions as UTF-8 byte spans plus optional 1-based `line` and `column` in Unicode scalar values.
C ABI fields `span_start` and `span_end` are bytes, and `line` and `column` are `0` when absent.
JavaScript, OpenHarmony, JVM and Android exceptions use local UTF-16 code units for `offset` and `span` so editors can apply them directly to strings.
Those host errors also expose `byte_span` in UTF-8 bytes for matching wire schemas and C ABI offsets.
Swift exposes local `offset` and `span`, using UTF-16 units for `String` input and UTF-8 bytes for `Data` input, plus `byteSpan` from the C ABI.
The same source coordinate system serves parse diagnostics, trace spans, click-to-edit and selection rectangles.

## Losses and warnings

Losses are not a separate wire format.
Each loss is a warning `Diagnostic` with stage `input`, severity `warning`, the selected input format and `details.loss` containing the loss class.
`details.path` carries the structured path when available.
Loss classes are `unsupported_construct`, `dropped_attribute`, `approximated_hint`, `defaulted_style`, `text_fallback` and `extension_ignored`.
`validate`, `inspect`, agent envelopes and host error objects all use the same `diagnostic/1` entries.
Warnings are returned with the operation result rather than stored in shared engine state.
C ABI layout warnings belong to the Scene and are read with `mw_scene_warnings_json`.
C ABI MathML warnings are returned through the optional `out_warnings` buffer of `mw_engine_render_mathml`.
Other hosts return warnings alongside `layout`, `renderSvg`, `renderRgba` and `renderMathMl` results.

`text_missing_glyph` is a layout warning for an uncovered `\text{}` cluster that falls back to `.notdef` from the first available text font.
It carries `glyph_code_point`, `context = "\\text{}"` and details with `cluster` and `tried_font_ids`.
A missing math glyph remains a fatal `MissingGlyph` error with typed font, glyph and context fields.
`layout_warning` covers non-fatal layout approximations such as a scaled fallback for a missing stretchy variant.

## Stable code registry

Core error codes are the `ErrorKind` names `invalid_argument`, `parse`, `unsupported`, `missing_glyph`, `font`, `resource_limit`, `scene`, `render`, `internal`, `ir`, `frontend` and `io`.
Stable frontend error codes use format prefixes.

| Format | Error code families |
|---|---|
| `tex` | `parse`, `invalid_argument`, `unsupported` with `kind = frontend` when raised by the frontend |
| `ast-json` | `ast_json_syntax`, `ast_json_schema`, `ast_json_unknown_field`, `ast_json_unknown_node`, `ast_json_unsupported_version`, `ast_json_ir_invalid` |
| `mathml` | `mathml_xml`, `mathml_unknown_element`, `mathml_unknown_attribute`, `mathml_unknown_entity`, `mathml_unsupported`, `mathml_ir_invalid` and related `mathml_*` structural codes |
| `unicodemath` | `unicodemath_ambiguous`, `unicodemath_missing_operand`, `unicodemath_unclosed`, `unicodemath_unsupported`, `unicodemath_unknown_character`, `unicodemath_invalid_matrix`, `unicodemath_duplicate_script`, `unicodemath_ir_invalid` |
| `typst-math` | `typst_syntax`, `typst_unexpected_token`, `typst_unexpected_dollar`, `typst_unknown_name`, `typst_unknown_symbol`, `typst_unsupported`, `typst_missing_operand`, `typst_invalid_option`, `typst_duplicate_attachment`, `typst_unclosed`, `typst_ir_invalid` |
| `omml` | `omml_syntax`, `omml_invalid_structure`, `omml_unsupported`, `omml_invalid_property`, `omml_ir_invalid` |
| detection | `auto_format_ambiguous`, `input_format_unsupported`, `invalid_utf8` |

Stable loss and warning codes use format prefixes or layout names.

| Code | Class | Meaning |
|---|---|---|
| `approx_hint` | `approximated_hint` | Hint or alias replaced by a neutral approximation |
| `dropped_attribute` | `dropped_attribute` | Recognized attribute not represented in Math IR |
| `defaulted_style` | `defaulted_style` | Missing style receives a deterministic default |
| `extension_ignored` | `extension_ignored` | Unknown extension ignored according to format rules |
| `dropped_visual_property` | `dropped_attribute` | Office visual property dropped by OMML |
| `approximated_style` | `approximated_hint` | OMML run style approximated |
| `dropped_document_hint` | `dropped_attribute` | OMML document hint dropped |
| `text_missing_glyph` | warning | `\text{}` cluster not covered by the chain uses `.notdef` |
| `layout_warning` | warning | Non-fatal layout approximation |

The registry is checked by frontend and core tests, JSON schema validation and capability parity checks.
Every new stable code needs a schema or registry update, a test and a documentation entry.

## Resource limits

`Limits` controls parser, layout, font and raster protection.
It contains 16 `u64` fields, and every field is a literal value on every host.
A zero field rejects matching work instead of selecting a default.
Defaults live in `mathwright_core::limits::Limits::default`.

### Named profiles

Three named profiles are built into core and exposed through `capabilities.limits_profiles`, host APIs, CLI `--profile` and MCP `profile`.

| Field | `default` | `untrusted` | `editor` | `LimitKind` |
|---|---|---|---|---|
| `max_input_bytes` | 4096 | 16384 | 65536 | `input_bytes` |
| `max_scene_items` | 4096 | 2048 | 16384 | `scene_items` |
| `max_recursion_depth` | 64 | 32 | 128 | `recursion_depth` |
| `max_depth` | 64 | 32 | 128 | `depth` |
| `max_nodes` | 16384 | 4096 | 65536 | `nodes` |
| `max_source_map_entries` | 4096 | 4096 | 16384 | `source_map_entries` |
| `max_fonts` | 32 | 16 | 64 | `fonts` |
| `max_font_bytes` | 16777216 | 16777216 | 33554432 | `font_bytes` |
| `max_grid_rows` | 128 | 64 | 256 | `grid_rows` |
| `max_grid_columns` | 128 | 64 | 256 | `grid_columns` |
| `max_output_bytes` | 16777216 | 1048576 | 67108864 | `output_bytes` |
| `max_assembly_extenders` | 64 | 32 | 128 | `assembly_extenders` |
| `max_dimension_px` | 8192 | 4096 | 8192 | `dimension` |
| `max_pixels` | 16777216 | 4194304 | 33554432 | `pixels` |
| `max_font_size_px` | 512 | 512 | 1024 | `font_size` |
| `max_cache_entries` | 256 | 64 | 1024 | none |

`default` matches `Limits::default()` for trusted local callers.
`untrusted` is a reduced profile for formulas and fragments from models or external documents, covering input, depth, nodes, grid, output and raster limits.
`editor` is a trusted editor profile with a larger cache, input and font budget.
A profile is a starting point rather than a complete security policy, and a host may tighten individual fields after selecting one.
`set_limits` and `reset_limits` update the active snapshot and clear the layout cache.
A named profile is chosen with `mw_engine_set_limits_profile` or `mw_limits_for_profile` in C ABI, `limitsProfiles` or equivalent host helpers, CLI `--profile <default|untrusted|editor>` and MCP `profile`.

MCP formula tools default to `untrusted`.
CLI limits apply `--profile` first and then individual flags, and individual flags cannot loosen the selected profile.
MCP `limits` accepts a partial object whose fields are merged over the selected profile for that call.

### Per-call overrides

Shared request options accept an optional complete limits override for one call.
C ABI carries it in `mw_request_options_t.limits` when `MW_REQUEST_LIMITS` is set.
JavaScript hosts accept a partial `limits` object in request options.
MCP `limits` is a partial object merged over the selected profile.
An override is validated before the engine state changes and does not modify engine limits.
Results computed under looser limits are never reused for a stricter request.
A Scene snapshots the limits from layout or deserialization, and operations on that Scene use the scene snapshot rather than later engine limits.

### Validate-first flow

The supported flow for untrusted input is `validate` first with a chosen profile, then `layout` or `render` with the same profile and preamble.

```sh
mathwright validate '\frac{a+b}{c}' --json --profile untrusted
mathwright parse 'x+y+z' --json --profile untrusted --max-input-bytes 4
```

MCP accepts the same policy per call.

```json
{
  "name": "validate",
  "arguments": {
    "input": "x+y+z",
    "profile": "untrusted",
    "limits": { "max_input_bytes": 4 }
  }
}
```

A rejected call returns typed limit fields.

```json
{
  "code": "resource_limit",
  "stage": "input",
  "severity": "error",
  "message": "resource limit exceeded: input bytes (limit 4, actual 5)",
  "span": { "start": 0, "end": 5 },
  "limit_name": "input_bytes",
  "limit": 4,
  "actual": 5
}
```

If `validate` returns errors or warnings, the client shows them and does not call layout for invalid input.
If `validate` succeeds, layout uses the same limits and preamble so the accepted input stays accepted.
This loop gives a model or editor repair flow with a stable code, stage, offset, limit name and command without a second parser.

## Font and glyph errors

`Font` reports missing or malformed tables such as missing `MATH`, bad cmap data, unsupported outlines or invalid glyph indices.
A font without `MATH` is rejected at math font registration, while text fonts do not need a `MATH` table.
A missing math glyph never falls back to the system or to a text font chain.
It becomes a fatal `MissingGlyph` error with typed font, glyph and context fields.
A missing `\text{}` cluster produces a `text_missing_glyph` warning and `.notdef` from the first available text font.
Text fallback uses only explicitly registered text fonts in chain order, and the implicit math-font fallback for `\text{}` applies only when no text font is selected.

## Scene and render errors

[`Scene`](../scene-format/) is internal and covers validation failures from `Scene::validate` and postcard or JSON format problems.
`Render` covers backend failures such as a glyph id outside the font, a glyph with no outline, invalid scene data or a backend geometry failure.
Raster and PDF reject `currentColor` with `invalid_argument`.
Adapters map these categories to numeric statuses.

## Host error surfaces

C ABI failures return `mw_status` and populate the thread-local `mw_error_info_t` snapshot returned by `mw_last_error_info()`.
The snapshot carries `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end`, `line`, `column`, `command`, `limit_name`, `limit`, `actual`, `glyph_font`, `glyph_code_point`, `glyph_id`, `glyph_name` and `context`.
The pointer and its strings are valid until the next Mathwright call on the same thread.
`span_start` and `span_end` are `-1` when absent, `line` and `column` are `0` when absent, `glyph_font` and `glyph_id` are `UINT64_MAX` when absent, `glyph_code_point` is `-1` when absent, and string fields are `NULL` when absent.

C++ `mathwright::Error` exposes the C ABI fields including status, code, kind, stage, message, format, path, details JSON, byte offset and typed fields.
JVM and Android `MathwrightException` expose `code()`, `status()`, `kind()`, `diagnosticCode()`, `stage()`, local UTF-16 `offset()` and `span()`, `byteSpan()`, `format()`, `path()`, `detailsJson()`, `line()`, `column()` and typed limit and glyph fields.
Apple `MathwrightError` exposes `code`, `kind`, `diagnosticCode`, `stage`, `format`, local `offset` and `span`, `byteSpan`, `path`, `detailsJson`, `line`, `column`, typed limit and glyph fields and `message`.
WASM, Node and OHOS throw JS `Error` instances with `name = "MathwrightError"` and own properties `status`, `kind`, `code`, `stage`, `message`, local UTF-16 `offset` and `span`, `byte_span`, and optional `format`, `path` and `details`.
Node, WASM and OHOS export `parseMathwrightError(error)` which returns the same fields.

OHOS keeps async cancellation as a host-local policy outside `ErrorKind` and `mw_status`.
`renderRgbaAsync` rejects a queued render when the engine font state changed before it started with a host-local error where `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"` and `hostLocal = true`.
OHOS capabilities declare deviation `platform = "ohos"`, `capability = "async-cancel"` with that observable impact.
Common status 12 remains `io`.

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
MCP formula tools default to the `untrusted` profile and accept another profile plus a partial `limits` override for one call.
Argument and path confinement errors use `invalid_argument` with `stage = "host"`, file read errors use `io` with `stage = "host"`, and font registration, font selection and preamble compile errors preserve their engine kinds and codes.
JSON-RPC protocol errors remain JSON-RPC error objects.
