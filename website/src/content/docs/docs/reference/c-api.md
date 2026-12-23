---
title: "C API reference"
description: "The C API lives in crates/mathwright-ffi and is declared in the generated header include/mathwright.h."
---

The C API lives in `crates/mathwright-ffi` and is declared in the generated header `include/mathwright.h`.
The library builds both `cdylib` and `staticlib` targets.
The optional `jni` feature adds JNI exports in `crates/mathwright-ffi/src/android_jni.rs` for the Android host without changing the C header or `MW_ABI_VERSION`.
Build it with `cargo build --release -p mathwright-ffi --features jni`.

## Constants

| Name | Value | Meaning |
|---|---|---|
| `MW_ABI_VERSION` | `1` | Current C ABI version |
| `MW_LAYOUT_DISPLAY` | `1` | Layout flag enabling display style |
| `MW_ENGINE_AUTO_DEFAULT_FONTS` | `1` | Select first registered math and text fonts as defaults |
| `MW_RENDER_VIEWPORT` | `1` | Enable the pixel viewport clip rectangle |
| `MW_PIXEL_FORMAT_RGBA8` | `1` | Straight RGBA8 image format |
| `MW_COLOR_SPACE_SRGB` | `1` | sRGB color space |

## Status codes

| Name | Value | Meaning |
|---|---|---|
| `MW_OK` | 0 | Success |
| `MW_ERR_INVALID_ARGUMENT` | 1 | Invalid pointer, option value or empty input |
| `MW_ERR_PARSE` | 2 | TeX syntax error |
| `MW_ERR_UNSUPPORTED` | 3 | Unsupported TeX command or environment |
| `MW_ERR_MISSING_GLYPH` | 4 | Missing math glyph in the registered font |
| `MW_ERR_FONT` | 5 | Font registration or table error |
| `MW_ERR_RESOURCE_LIMIT` | 6 | Resource limit exceeded |
| `MW_ERR_SCENE` | 7 | Scene serialization or validation error |
| `MW_ERR_RENDER` | 8 | Rendering error |
| `MW_ERR_INTERNAL` | 9 | Internal error or caught panic |
| `MW_ERR_IR` | 10 | Math IR validation or conversion error |
| `MW_ERR_FRONTEND` | 11 | Input frontend format or schema error |
| `MW_ERR_CANCELLED` | 12 | Background operation cancelled by the host |
| `MW_ERR_IO` | 13 | Host filesystem or environment error |

## Types

| Type | Kind | Notes |
|---|---|---|
| `mw_engine_t` | Opaque handle | Created by `mw_engine_create` and destroyed by `mw_engine_destroy` |
| `mw_scene_t` | Opaque read-only handle | Created by layout or deserialization and destroyed by `mw_scene_destroy` |
| `mw_engine_options_t` | Append-only struct | Fields `struct_size`, `abi_version`, `max_cache_entries` and `flags` |
| `mw_limits_t` | Append-only struct | Fields `struct_size` and 16 `uint64_t` resource limits matching `Limits` |
| `mw_layout_options_t` | Append-only struct | Fields `struct_size` and `flags` |
| `mw_render_options_t` | Append-only struct | Fields `struct_size`, `px_per_em`, `rgba_color`, `flags` and pixel viewport fields |
| `mw_buffer_t` | Output struct | Fields `struct_size`, `data` and `len` |
| `mw_image_t` | Output struct | Fields `struct_size`, `data`, `len`, `width`, `height`, `row_stride`, `pixel_format`, `color_space` and `premultiplied` |
| `mw_error_info_t` | Error snapshot struct | Fields `struct_size`, `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end` and direct diagnostic fields |

Every option struct starts with its byte size in `struct_size`.
Fields beyond `struct_size` are ignored for forward compatibility. `abi_version = 0` accepts the current ABI version. `mw_engine_options_t.max_cache_entries = 0` keeps the default cache size, while every field of `mw_limits_t` is a literal limit, so a zero value rejects matching work. `mw_engine_get_limits` writes only fields covered by the caller's `struct_size`, and `mw_engine_set_limits` preserves the current values for fields beyond the supplied `struct_size`.
`mw_render_options_t` uses a pixel viewport: `viewport_x` and `viewport_y` are measured from the scene's top-left corner, and `viewport_width` and `viewport_height` must be positive.
A Scene snapshots the engine limits at layout or deserialization. JSON, serialized Scene, Canvas command, MathML, SVG and warning outputs enforce `max_output_bytes`, while `mw_render_rgba` also enforces the snapshot's `max_dimension_px`, `max_pixels` and `max_font_size_px`.
The C ABI capabilities document reports host `c-abi` with `thread_model.serialized_access = true` because one engine handle serializes calls with an internal mutex.

## Functions

| Function | Purpose |
|---|---|
| `mw_engine_create` | Create an engine handle through a status return and out pointer |
| `mw_engine_destroy` | Destroy an engine handle |
| `mw_engine_clear_cache` | Clear all cached layouts in an engine |
| `mw_engine_get_limits` | Write the active resource limits snapshot |
| `mw_engine_set_limits` | Replace resource limits and clear the layout cache |
| `mw_engine_default_limits` | Write the compiled default resource limits |
| `mw_engine_reset_limits` | Reset an engine to compiled default limits and clear the cache |
| `mw_engine_set_preamble` | Compile and replace or clear the active TeX preamble |
| `mw_engine_register_font` | Copy font bytes, register a math font and write its id |
| `mw_engine_register_text_font` | Copy font bytes, register a text font and write its id |
| `mw_engine_set_default_math_font` | Select the default math font by id |
| `mw_engine_set_default_text_font` | Select the default text font by id |
| `mw_engine_layout_input` | Lay out bytes in any input format into an owned `mw_scene_t` |
| `mw_engine_render_mathml` | Render bytes in any input format to MathML Core markup |
| `mw_engine_take_warnings_json` | Take and clear warnings from the last layout or MathML call as JSON |
| `mw_engine_capabilities_json` | Write the host capabilities document as JSON |
| `mw_engine_parse_json` | Parse input bytes in any format and write JSON |
| `mw_engine_inspect_json` | Inspect input bytes and write JSON |
| `mw_engine_measure_json` | Measure input bytes and write JSON |
| `mw_engine_validate_json` | Validate input bytes and write JSON |
| `mw_scene_destroy` | Destroy a Scene handle |
| `mw_scene_metrics` | Write width, ascent and descent in `em` |
| `mw_scene_item_count` | Write the number of paint items |
| `mw_scene_serialize` | Serialize as postcard format 0 or JSON format 1 |
| `mw_scene_deserialize` | Deserialize postcard or JSON using the engine fonts |
| `mw_scene_to_commands` | Write JSON draw commands for Canvas or Path2D hosts |
| `mw_render_svg` | Render to an owned `mw_buffer_t` SVG byte buffer |
| `mw_render_rgba` | Render to an owned `mw_image_t` straight RGBA image |
| `mw_buf_free` | Free an owned buffer with its exact returned length |
| `mw_last_error_info` | Return the structured thread-local error snapshot |
| `mw_abi_version` | Return the numeric ABI version |
| `mw_version_string` | Return the static package version string |

`mw_engine_create(opts, out)` writes `NULL` to `out` on failure and returns a status code. It accepts `NULL` options with default limits and explicit default fonts.
`MW_ENGINE_AUTO_DEFAULT_FONTS` selects the first registered math and text font as defaults, while the default engine behavior requires explicit `set_default_math_font` and `set_default_text_font` calls. When no text font is registered, `\text{}` falls back to the default math font.
`mw_engine_set_preamble(engine, source, len)` accepts binary bytes, compiles and atomically replaces the active TeX preamble, while `NULL` with `len == 0` clears it. Preamble compilation applies only to TeX input, failures keep the previous preamble and cache, and errors carry `format = "tex"`.
`mw_engine_layout_input(engine, format, input, len, opts, out_scene)` requires a non-empty input buffer. A `NULL` format uses automatic detection. The same bytes, format and options use the engine layout cache, and TeX layout uses the active preamble. `mw_engine_render_mathml` uses the same input and preamble rules and returns UTF-8 MathML through `mw_buffer_t`.
`mw_engine_take_warnings_json` returns the warnings collected by the last successful layout or MathML call as a JSON array and clears the stored warnings.
`mw_engine_capabilities_json` reports host `c-abi`, outputs `svg`, `rgba`, `canvas-commands`, `scene` and `mathml`, the available font, layout, warning, scene, cache and limit operations, active limits and thread model.
Passing NULL where a pointer is required returns `MW_ERR_INVALID_ARGUMENT` unless the pointer is explicitly optional.
Every entry point catches Rust panics and converts them to `MW_ERR_INTERNAL`.

## Structured errors

`mw_last_error_info()` returns a pointer to the thread-local `mw_error_info_t` snapshot for the last error on the current thread.
The snapshot carries `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end`, `line`, `column`, `command`, `limit_name`, `limit`, `actual`, `glyph_font`, `glyph_code_point`, `glyph_id`, `glyph_name` and `context`.
The pointer and its strings remain valid until the next Mathwright call on the same thread.
`span_start` and `span_end` are `-1` when no span exists, `line` and `column` are `0` when absent, `format`, `path`, `details_json`, `command`, `limit_name`, `glyph_name` and `context` are `NULL` when absent, and `glyph_font` and `glyph_id` are `UINT64_MAX` when absent.
`details_json` keeps the complete structured detail object while the direct fields make common diagnostics accessible without a JSON parser.

## Memory ownership

Font bytes passed to `mw_engine_register_font` and `mw_engine_register_text_font` are copied during the call and may be freed by the caller afterwards.
Scenes are owned by the caller and must be released with `mw_scene_destroy`.
`mw_buffer_t.data`, `mw_image_t.data` and JSON byte outputs are released with `mw_buf_free(data, len)` using the exact returned length. Every producer allocates an exact boxed slice, and passing another length is undefined behavior.
`mw_render_svg` returns UTF-8 bytes without a required trailing NUL, and callers that need a C string append one themselves.

## Threading

`mw_engine_t` serializes internal access and may be shared across threads. `mw_scene_t` is immutable after creation and can be rendered from several threads. `mw_last_error_info()` is thread-local and remains valid until the next FFI call on that thread.

## Example

See [the C ABI guide](../../how-to/embed-via-c-abi/) for a complete C compile and run example and [the C++ guide](../../how-to/embed-in-cpp/) for the header-only wrapper.
