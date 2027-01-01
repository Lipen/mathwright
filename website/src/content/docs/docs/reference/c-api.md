---
title: "C API reference"
description: "The 0.6.0 C API lives in crates/mathwright-ffi and is declared in include/mathwright.h."
---

The C API lives in `crates/mathwright-ffi` and is declared in the generated header `include/mathwright.h`.
The library builds both `cdylib` and `staticlib` targets.
The optional `jni` feature adds JNI exports in `crates/mathwright-ffi/src/android_jni.rs` for the Android host without changing the C header or `MW_ABI_VERSION`.
Build it with `cargo build --release -p mathwright-ffi --features jni`.

## 0.6.0 baseline and 0.5.0 preview warning

The 0.6.0 release is the clean baseline for C ABI version `1`.
Prebuilt shared-library archives from 0.5.0 were a preview and are not compatible with 0.6.0.
Both releases use `MW_ABI_VERSION = 1` and the same SONAME `libmathwright_ffi.so.1` on Linux and `@rpath/libmathwright_ffi.dylib` on macOS, so the dynamic loader does not distinguish them.
An old 0.5.0 library can load successfully when an application calls only symbols whose names still match.
Every host, C++ wrapper, example and smoke test must check `mw_version_string()` or the `engine_version` and `schemas` fields from `mw_engine_capabilities_json` against expected 0.6.0 and report a mismatch clearly.
Do not treat `mw_abi_version() == 1` or a successful dynamic load as proof of 0.6.0 compatibility.
There is no separate ABI revision function.
After 0.6.0, ABI 1 evolves only additively through new functions, trailing fields in append-only structs and new flag values at the end.
An incompatible change requires ABI 2 and `libmathwright_ffi.so.2` or the platform equivalent.

## Constants

| Name | Value | Meaning |
|---|---|---|
| `MW_ABI_VERSION` | `1` | Current C ABI version |
| `MW_ENGINE_AUTO_DEFAULT_FONTS` | `1` | Select the first registered math and text fonts as defaults |
| `MW_RENDER_VIEWPORT` | `1` | Enable the pixel viewport clip rectangle |
| `MW_RENDER_BACKGROUND` | `2` | Enable the explicit background color |
| `MW_RENDER_PREMULTIPLIED` | `4` | Request premultiplied RGBA raster output |
| `MW_RENDER_INCLUDE_TITLE` | `8` | Include the TeX title in SVG |
| `MW_RENDER_ROLE_IMG_ARIA` | `16` | Emit `role="img"` and `aria-label` in SVG |
| `MW_PIXEL_FORMAT_RGBA8` | `1` | Straight RGBA8 image format |
| `MW_COLOR_SPACE_SRGB` | `1` | sRGB color space |
| `MW_REQUEST_DISPLAY` | `1` | Enable display style for one request |
| `MW_REQUEST_LIMITS` | `2` | Apply the complete request limits override |
| `MW_WRAP_ALIGN_CENTER` | `0` | Center wrapped display lines inside the widest line |
| `MW_WRAP_ALIGN_LEFT` | `1` | Align wrapped display lines to the left edge |
| `MW_DRAW_VIEWPORT` | `1` | Apply the draw-command viewport |
| `MW_DRAW_CULL` | `2` | Drop draw items outside the viewport |
| `MW_INSPECT_DEPTH` | `1` | Set the maximum inspection model depth |
| `MW_INSPECT_LIMIT` | `2` | Set the per-list inspection limit |
| `MW_COLOR_MODE_RESOLVED` | `0` | Resolve colors to explicit CSS values |
| `MW_COLOR_MODE_CURRENT` | `1` | Emit `currentColor` for theme-controlled ink |
| `MW_DRAW_UNITS_PX` | `0` | Draw commands in pixels |
| `MW_DRAW_UNITS_EM` | `1` | Draw commands in root `em` units |
| `MW_DRAW_PAINT_RESOLVED` | `0` | Draw commands with explicit colors |
| `MW_DRAW_PAINT_THEME` | `1` | Draw commands with `currentColor` for default paint |

## Status codes

| Name | Value | Meaning |
|---|---|---|
| `MW_OK` | 0 | Success |
| `MW_ERR_INVALID_ARGUMENT` | 1 | Invalid pointer, option value or malformed input |
| `MW_ERR_PARSE` | 2 | Input syntax error |
| `MW_ERR_UNSUPPORTED` | 3 | Unsupported command, construct or environment |
| `MW_ERR_MISSING_GLYPH` | 4 | Missing math glyph in the registered font |
| `MW_ERR_FONT` | 5 | Font registration or table error |
| `MW_ERR_RESOURCE_LIMIT` | 6 | Resource limit exceeded |
| `MW_ERR_SCENE` | 7 | Scene serialization or validation error |
| `MW_ERR_RENDER` | 8 | Rendering error |
| `MW_ERR_INTERNAL` | 9 | Internal error or caught panic |
| `MW_ERR_IR` | 10 | Math IR validation or conversion error |
| `MW_ERR_FRONTEND` | 11 | Input frontend format or schema error |
| `MW_ERR_IO` | 12 | Host filesystem or environment error |

Statuses are continuous from 0 to 12, and status 12 is `MW_ERR_IO`.
There is no shared cancellation status or cancellation category.

## Types

| Type | Kind | Fields and notes |
|---|---|---|
| `mw_engine_t` | Opaque handle | Created by `mw_engine_create` and destroyed by `mw_engine_destroy` |
| `mw_scene_t` | Opaque immutable handle | Created by layout or deserialization and destroyed by `mw_scene_destroy` |
| `mw_limits_t` | Append-only struct | `struct_size` and 16 `uint64_t` resource limits matching `Limits` |
| `mw_engine_options_t` | Append-only struct | `struct_size`, `abi_version`, `flags` |
| `mw_request_options_t` | Append-only struct | `struct_size`, `format`, `preamble`, `preamble_len`, `flags`, `limits`, `wrap_width`, `wrap_align` |
| `mw_inspection_filter_t` | Append-only struct | `struct_size`, `flags`, `depth`, `limit`, `offset`, `sections`, `section_count` |
| `mw_render_options_t` | Append-only struct | `struct_size`, `px_per_em`, `rgba_color`, `flags`, `color_mode`, `background_rgba`, `precision_digits`, `width_px`, `height_px` and pixel viewport fields |
| `mw_draw_options_t` | Append-only struct | `struct_size`, `px_per_em`, `units`, `paint_mode`, `rgba_color`, `flags`, `precision_digits` and pixel viewport fields |
| `mw_buffer_t` | Output struct | `struct_size`, `data`, `len` |
| `mw_image_t` | Output struct | `struct_size`, `data`, `len`, `width`, `height`, `row_stride`, `pixel_format`, `color_space`, `premultiplied` |
| `mw_error_info_t` | Error snapshot | `struct_size`, `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end`, `line`, `column` |

Option structs are initialized with their init function rather than with zeroed memory.
Every init function sets `struct_size` and documented defaults.
Fields beyond the caller's `struct_size` are ignored for forward compatibility.
`mw_engine_options_init` sets `abi_version` to `MW_ABI_VERSION` and `flags` to zero.
`mw_request_options_init` sets `format` to a static `"tex"` string, empty preamble, zero flags and default limits.
`mw_inspection_filter_init` selects all sections with no depth or list limit.
`mw_render_options_init` sets SVG-friendly defaults with `px_per_em = 1.0`, current-color mode, title and ARIA enabled and three precision digits.
`mw_draw_options_init` sets pixel units, resolved paint, black default color, no viewport and six precision digits.
`mw_limits_init` writes compiled default limits.

`mw_engine_options_t.abi_version = 0` accepts the current ABI version.
A `NULL` engine options pointer uses default limits and explicit default fonts.
Every field of `mw_limits_t` is a literal limit, so zero rejects matching work instead of selecting a default.
`mw_engine_get_limits` writes only fields covered by the caller's `struct_size`, and `mw_engine_set_limits` preserves current values beyond the supplied `struct_size`.
A Scene snapshots engine limits at layout or deserialization.
JSON, Scene, command, MathML, SVG and warning outputs enforce the snapshot's `max_output_bytes`, while raster rendering also enforces `max_dimension_px`, `max_pixels` and `max_font_size_px`.

## Functions

| Function | Purpose |
|---|---|
| `mw_limits_init` | Initialize `mw_limits_t` with compiled defaults |
| `mw_engine_options_init` | Initialize `mw_engine_options_t` |
| `mw_request_options_init` | Initialize `mw_request_options_t` with TeX input |
| `mw_inspection_filter_init` | Initialize `mw_inspection_filter_t` for all sections |
| `mw_render_options_init` | Initialize `mw_render_options_t` with SVG `currentColor` defaults |
| `mw_draw_options_init` | Initialize `mw_draw_options_t` with pixel resolved defaults |
| `mw_engine_create` | Create an engine handle through a status return and out pointer |
| `mw_engine_destroy` | Destroy an engine handle |
| `mw_engine_clear_cache` | Clear all cached layouts in an engine |
| `mw_engine_get_limits` | Write the active resource limits snapshot |
| `mw_engine_set_limits` | Replace resource limits and clear the layout cache |
| `mw_engine_default_limits` | Write the compiled default resource limits |
| `mw_engine_reset_limits` | Reset an engine to compiled default limits and clear the cache |
| `mw_engine_set_limits_profile` | Apply a named limits profile and clear the layout cache |
| `mw_limits_for_profile` | Write limits for a named profile |
| `mw_engine_set_preamble` | Compile and replace or clear the engine TeX preamble |
| `mw_engine_register_font` | Copy font bytes, register a math font and write its id |
| `mw_engine_set_default_math_font` | Select the default math font by id |
| `mw_engine_register_text_font` | Copy font bytes, register a text font and write its id |
| `mw_engine_set_default_text_font` | Select the default text font by id |
| `mw_engine_add_text_font_fallback` | Append a text font to the fallback chain |
| `mw_engine_set_text_font_fallbacks` | Replace the text fallback chain with an ordered list |
| `mw_engine_clear_text_font_fallbacks` | Clear the explicit text fallback chain |
| `mw_engine_fonts_json` | Write the `fonts/1` introspection report |
| `mw_engine_capabilities_json` | Write the host capabilities document as JSON |
| `mw_engine_parse_json` | Parse input bytes in any format and write JSON |
| `mw_engine_inspect_json` | Inspect input bytes and write JSON |
| `mw_engine_inspect_json_filtered` | Inspect input bytes with a filter and write JSON |
| `mw_engine_measure_json` | Measure input bytes and write JSON |
| `mw_engine_validate_json` | Validate input bytes and write JSON |
| `mw_engine_layout_input` | Lay out bytes in any input format into an owned `mw_scene_t` |
| `mw_engine_render_mathml` | Render bytes in any input format to MathML Core with optional warnings |
| `mw_engine_export_text_json` | Export bytes in any input format to canonical TeX, UnicodeMath or OMML JSON |
| `mw_engine_source_regions_json` | Compute absolute source regions in em and write JSON |
| `mw_engine_inline_fragments_json` | Lay out self-contained breakable inline fragments and write `inline-fragments/1` JSON |
| `mw_scene_destroy` | Destroy a Scene handle |
| `mw_scene_metrics` | Write width, ascent and descent in `em` |
| `mw_scene_item_count` | Write the number of paint items |
| `mw_scene_serialize` | Experimental internal Scene serialization as postcard or JSON |
| `mw_scene_deserialize` | Experimental internal Scene deserialization using engine fonts |
| `mw_scene_warnings_json` | Write warnings attached to a laid-out Scene as JSON |
| `mw_scene_to_commands` | Write `draw-commands/1` JSON for Canvas or Path2D hosts |
| `mw_render_svg` | Render to an owned `mw_buffer_t` SVG byte buffer |
| `mw_render_rgba` | Render to an owned `mw_image_t` straight or premultiplied RGBA image |
| `mw_buf_free` | Free an owned buffer with its exact returned length |
| `mw_last_error_info` | Return the structured thread-local error snapshot |
| `mw_abi_version` | Return the numeric ABI version |
| `mw_version_string` | Return the static package version string |

`mw_engine_create(opts, out)` writes `NULL` to `out` on failure and returns a status code.
`MW_ENGINE_AUTO_DEFAULT_FONTS` selects the first registered math and text font as defaults, while the default engine behavior requires explicit `mw_engine_set_default_math_font` and `mw_engine_set_default_text_font` calls.
The implicit `\text{}` fallback to the default math font applies only when no text font is registered or selected.
`mw_engine_add_text_font_fallback`, `mw_engine_set_text_font_fallbacks` and `mw_engine_clear_text_font_fallbacks` manage the ordered text chain, and only text-role fonts are accepted there.
`mw_engine_fonts_json` reports font ids, names, roles, fingerprints, coverage and fallback positions.

`mw_engine_set_preamble(engine, source, len)` accepts binary bytes, compiles and atomically replaces the engine-scoped TeX preamble, while `NULL` with `len == 0` clears it.
Preamble compilation applies only to TeX input, failures keep the previous preamble and cache, and errors carry `format = "tex"`.
Request-scoped preambles use `mw_request_options_t.preamble` and `preamble_len` and do not modify engine state or clear the shared cache.
`mw_engine_set_limits_profile` and `mw_limits_for_profile` accept `default` or `untrusted`.
An unknown profile name returns `MW_ERR_INVALID_ARGUMENT`.

Every request operation takes a non-null `const mw_request_options_t *`.
The format is an explicit string and never `NULL`.
Use `mw_request_options_init` for the default `"tex"` format or set `"auto"` explicitly.
`mw_engine_parse_json`, `mw_engine_validate_json`, `mw_engine_inspect_json`, `mw_engine_inspect_json_filtered`, `mw_engine_measure_json`, `mw_engine_layout_input`, `mw_engine_render_mathml`, `mw_engine_export_text_json`, `mw_engine_source_regions_json` and `mw_engine_inline_fragments_json` share the same request options.
`MW_REQUEST_DISPLAY` enables display style, `preamble` supplies a request-scoped TeX preamble, and `MW_REQUEST_LIMITS` applies the complete `limits` override for that call only. `wrap_width` and `wrap_align` (`MW_WRAP_ALIGN_CENTER` by default or `MW_WRAP_ALIGN_LEFT`) enable opt-in root display row wrapping in `em` only for layout-producing operations: inspect, measure, layout, source regions and their filtered variants. Parse, validate, render MathML, export, speech and inline fragments reject non-zero wrap settings with `MW_ERR_INVALID_ARGUMENT`.
`mw_engine_inspect_json_filtered` accepts `mw_inspection_filter_t` with `sections`, `depth`, `limit` and `offset`, and the `MW_INSPECT_DEPTH` and `MW_INSPECT_LIMIT` flags mark enabled fields.
`mw_engine_layout_input` returns an owned Scene that carries its layout warnings.
Read those warnings with `mw_scene_warnings_json`, which writes a JSON array of `diagnostic/1` entries.
`mw_engine_render_mathml` returns MathML Core through `out` and, when `out_warnings` is non-null, writes the parse and loss warnings as JSON into that buffer.
`mw_engine_export_text_json` accepts a NUL-terminated `target` of `tex`, `unicodemath` or `omml` and writes `{ text, format, losses, warnings }` to `out_json`.
`mw_engine_source_regions_json` lays out the input and writes `{ width, ascent, descent, warnings, regions }` to `out_json`.
Each region carries `block_id`, `ir_node`, `role`, `depth`, a UTF-8 byte `span` and absolute `bounds` in scene `em` with y pointing up.
`mw_engine_inline_fragments_json` writes an `inline-fragments/1` document with self-contained fragment path data, local metrics, UTF-8 byte source spans, gaps and break priorities; C++, JVM, Android and Apple wrappers expose `inline_fragments_json` or `inlineFragments`.
There is no engine-wide warning queue and no warning-take operation.

`mw_scene_serialize` and `mw_scene_deserialize` are internal Scene helpers with no payload portability between package versions.

`mw_scene_to_commands` takes `mw_draw_options_t` and writes `draw-commands/1` JSON with `schema_version`, `units`, `paint`, optional `px_per_em`, `width`, `height`, `ascent`, `descent` and `items` using `d`, `fill`, `stroke` and `stroke_width`.
`units` selects `px` or `em`.
`paint_mode` selects resolved colors or theme colors with `currentColor`.
`precision_digits` is capped at six digits.
The viewport fields are pixels measured from the scene's top-left corner, and `MW_DRAW_CULL` drops items that do not intersect the viewport.

A host-controlled placeholder uses the existing `mw_engine_measure_json` and `mw_scene_to_commands` calls without a new ABI function or response schema.
Set `mw_draw_options_t.units = MW_DRAW_UNITS_EM` and `mw_draw_options_t.paint_mode = MW_DRAW_PAINT_THEME` for theme-controlled vector output.
The measurements and draw commands agree on `width`, `ascent` and `descent`, and draw command items contain no glyph ids or font references.
See the [paragraph composition guide](../../how-to/compose-formulas-in-paragraphs/).

`mw_render_options_t` carries shared SVG and raster options.
`color_mode` accepts `MW_COLOR_MODE_RESOLVED` or `MW_COLOR_MODE_CURRENT`.
`mw_render_options_init` sets current-color mode for SVG, so SVG defaults to `currentColor` just like other hosts.
SVG uses `precision_digits`, `MW_RENDER_INCLUDE_TITLE`, `MW_RENDER_ROLE_IMG_ARIA` and optional `MW_RENDER_BACKGROUND`.
Raster requires resolved colors and rejects `MW_COLOR_MODE_CURRENT` with `MW_ERR_INVALID_ARGUMENT`.
Raster uses `width_px` and `height_px` for explicit sizes, `MW_RENDER_PREMULTIPLIED` for premultiplied alpha and `MW_RENDER_BACKGROUND` for an explicit background.
`rgba_color` is the default resolved color packed as `0xRRGGBBAA`.
The pixel viewport uses `viewport_x` and `viewport_y` from the scene top-left corner with positive `viewport_width` and `viewport_height`.
`mw_render_rgba` fills `mw_image_t` with `width`, `height`, `row_stride`, `pixel_format = MW_PIXEL_FORMAT_RGBA8`, `color_space = MW_COLOR_SPACE_SRGB`, `premultiplied` and `data`.
PDF is feature-gated outside the C ABI, requires resolved colors where the PDF backend is available, and `capabilities.outputs` reflects the outputs actually available in the host.
`mw_engine_capabilities_json` reports host `c-abi`, available outputs, active limits, named limits profiles, thread model and the determinism flag.

Passing `NULL` where a pointer is required returns `MW_ERR_INVALID_ARGUMENT` unless the parameter is explicitly optional.
Every entry point catches Rust panics and converts them to `MW_ERR_INTERNAL`.

## Structured errors

`mw_last_error_info()` returns a pointer to the thread-local `mw_error_info_t` snapshot for the last error on the current thread.
The snapshot carries `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end`, `line` and `column`.
The pointer and its strings remain valid until the next Mathwright call on the same thread.
`span_start` and `span_end` are `-1` when no span exists, `line` and `column` are `0` when absent, and string fields are `NULL` when absent.
`details_json` holds the complete structured detail object, including command, resource-limit and missing-glyph data.
C ABI spans, lines and columns are UTF-8 bytes and Unicode scalar-value columns.

## Memory ownership

Font bytes passed to `mw_engine_register_font` and `mw_engine_register_text_font` are copied during the call and may be freed by the caller afterwards.
Scenes are owned by the caller and must be released with `mw_scene_destroy`.
`mw_buffer_t.data`, `mw_image_t.data` and JSON byte outputs are released with `mw_buf_free(data, len)` using the exact returned length.
Every producer allocates an exact boxed slice, and passing another length is undefined behavior.
`mw_render_svg` returns UTF-8 bytes without a required trailing NUL, and callers that need a C string append one themselves.

## Threading

`mw_engine_t` serializes internal access and may be shared across threads.
`mw_scene_t` is immutable after creation and can be rendered or queried from several threads.
`mw_last_error_info()` is thread-local and remains valid until the next FFI call on that thread.
Independent engines run in parallel and own separate caches.

## Example

See [the C ABI guide](../../how-to/embed-via-c-abi/) for a complete C compile and run example and [the C++ guide](../../how-to/embed-in-cpp/) for the header-only wrapper in `cpp/include/mathwright.hpp`.
