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

## Status codes

| Name | Value | Meaning |
|---|---|---|
| `MW_OK` | 0 | Success |
| `MW_ERR_INVALID_ARGUMENT` | 1 | Invalid pointer or option value |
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
| `mw_engine_options_t` | Append-only struct | Fields `struct_size`, `abi_version`, `max_cache_entries` |
| `mw_limits_t` | Append-only struct | Fields `struct_size` and 16 `uint64_t` resource limits matching `Limits` |
| `mw_layout_options_t` | Append-only struct | Fields `struct_size`, `flags` |
| `mw_render_options_t` | Append-only struct | Fields `struct_size`, `px_per_em`, `rgba_color` as `0xRRGGBBAA` |
| `mw_error_info_t` | Error snapshot struct | Fields `struct_size`, `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end` |

Every option struct starts with its byte size in `struct_size`.
Fields beyond `struct_size` are ignored for forward compatibility. `abi_version = 0` accepts the current ABI version. `mw_engine_options_t.max_cache_entries = 0` keeps the default cache size, while every field of `mw_limits_t` is a literal limit, so a zero value rejects matching work. `mw_engine_get_limits` writes only fields covered by the caller's `struct_size`, and `mw_engine_set_limits` preserves the current values for fields beyond the supplied `struct_size`.
A Scene snapshots the engine limits at layout or deserialization; JSON, serialized Scene, Canvas command and SVG outputs enforce `max_output_bytes`, while `mw_render_rgba` also enforces the snapshot's `max_dimension_px`, `max_pixels` and `max_font_size_px`.
The C ABI capabilities document reports host `c-abi` with `thread_model.serialized_access = true` because one engine handle serializes calls with an internal mutex.

## Functions

| Function | Purpose |
|---|---|
| `mw_engine_create` | Create an engine handle, or return NULL on invalid options |
| `mw_engine_destroy` | Destroy an engine handle |
| `mw_engine_clear_cache` | Clear all cached layouts in an engine |
| `mw_engine_get_limits` | Write the active resource limits snapshot |
| `mw_engine_set_limits` | Replace resource limits and clear the layout cache |
| `mw_engine_set_preamble` | Compile and replace or clear the active TeX preamble |
| `mw_engine_register_font` | Copy font bytes, register a math font and write its id |
| `mw_engine_set_default_math_font` | Select the default math font by id |
| `mw_engine_layout` | Lay out TeX into an owned `mw_scene_t` |
| `mw_scene_destroy` | Destroy a Scene handle |
| `mw_scene_metrics` | Write width, ascent and descent in `em` |
| `mw_scene_item_count` | Write the number of paint items |
| `mw_scene_serialize` | Serialize as postcard format 0 or JSON format 1 |
| `mw_scene_deserialize` | Deserialize postcard or JSON using the engine fonts |
| `mw_scene_to_commands` | Write JSON draw commands for Canvas or Path2D hosts |
| `mw_render_svg` | Render to a NUL-terminated SVG string |
| `mw_render_rgba` | Render to straight RGBA bytes with width and height outputs |
| `mw_buf_free` | Free an engine-owned buffer with its matching length |
| `mw_last_error` | Return the thread-local error message |
| `mw_last_error_info` | Return the structured thread-local error snapshot |
| `mw_abi_version` | Return the numeric ABI version |
| `mw_version_string` | Return the static package version string |

`mw_engine_set_preamble(engine, source, len)` compiles and atomically replaces the active TeX preamble, while an empty source clears it. `NULL` with `len == 0` clears the preamble, while `NULL` with `len > 0` or invalid UTF-8 returns `MW_ERR_INVALID_ARGUMENT`. A failed compile keeps the previous preamble and cache, and the preamble affects only TeX input.
`mw_engine_capabilities_json` reports host `c-abi`, outputs `svg`, `rgba`, `canvas-commands` and `scene`, the available font, layout, scene, cache and limit operations, active limits and thread model. `mw_engine_parse_json`, `mw_engine_inspect_json`, `mw_engine_measure_json` and `mw_engine_validate_json` accept an explicit format or a NULL format for automatic detection.
The Android JNI host exposes the same schema with host `android-jni` and an empty deviations list.
Passing NULL where a pointer is required returns `MW_ERR_INVALID_ARGUMENT` unless the options pointer is explicitly optional.
Every entry point catches Rust panics and converts them to `MW_ERR_INTERNAL`.

## Structured errors

`mw_last_error_info()` returns a pointer to the thread-local `mw_error_info_t` snapshot for the last error on the current thread.
The snapshot carries `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start` and `span_end`.
The pointer and its strings remain valid until the next Mathwright call on the same thread.
`span_start` and `span_end` are `-1` when no span exists, and `format`, `path` and `details_json` are `NULL` when absent.
`mw_last_error()` remains available and keeps its legacy short message behavior.

## Memory ownership

Font bytes passed to `mw_engine_register_font` are copied during the call and may be freed by the caller afterwards.
Scenes are owned by the caller and must be released with `mw_scene_destroy`.
Arrays returned through `uint8_t **out` or `char **out` are released with `mw_buf_free`.
Pass the exact returned length for byte buffers and `strlen(svg) + 1` for NUL-terminated SVG strings.

## Threading

`mw_engine_t` serializes internal access and may be shared across threads. `mw_scene_t` is immutable after creation and can be rendered from several threads. `mw_last_error()` and `mw_last_error_info()` are thread-local and remain valid until the next FFI call on that thread.

## Example

See [the C ABI guide](../../how-to/embed-via-c-abi/) for a complete C compile and run example and [the C++ guide](../../how-to/embed-in-cpp/) for the header-only wrapper.
