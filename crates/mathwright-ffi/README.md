# mathwright-ffi

C ABI and JNI exports for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/matrix-light.svg">
  <img src="../../website/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses">
</picture>

This crate builds the shared and static libraries behind Mathwright's C, C++, JVM, Android, Apple and OpenHarmony hosts.
It ships the generated `include/mathwright.h` header and the C++ wrapper `include/mathwright.hpp`.

## Build

```sh
cargo build --release -p mathwright-ffi
```

The build produces `libmathwright_ffi.so` and `libmathwright_ffi.a` on Linux and `mathwright_ffi.dll` or `.lib` on Windows.
Enable the `jni` feature for Android JNI exports without changing the C header.

```sh
cargo build --release -p mathwright-ffi --features jni
```

Android cross-builds pass `--target aarch64-linux-android` or `--target x86_64-linux-android` through the Android Gradle project in `android/`.

## C example

```c
#include <mathwright.h>

mw_engine_options_t engine_opts;
mw_engine_options_init(&engine_opts);
engine_opts.flags = MW_ENGINE_AUTO_DEFAULT_FONTS;
mw_engine_t *engine = NULL;
mw_status status = mw_engine_create(&engine_opts, &engine);

if (status == MW_OK) {
    status = mw_engine_register_font(engine, "lm-math", font_bytes, len, &font_id);
}
if (status == MW_OK) {
    mw_request_options_t request;
    mw_request_options_init(&request);
    status = mw_engine_layout_input(engine, &request, tex, tex_len, &scene);
    if (status != MW_OK) {
        const mw_error_info_t *info = mw_last_error_info();
        fprintf(stderr, "%s\n", info != NULL && info->message != NULL ? info->message : "mathwright error");
    }
}
```

All option structs start with `struct_size` and are initialized by `mw_engine_options_init`, `mw_limits_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init` and `mw_draw_options_init`.
Request options carry the explicit format, request-scoped preamble and optional limits override.

## Surface

| Area | Contract |
|---|---|
| Operations | `mw_engine_layout_input`, parse, validate, inspect, measure, MathML and render entry points using `mw_request_options_t` |
| Rendering | SVG plain text, straight RGBA with raster metadata, `draw-commands/1` and MathML |
| Fonts | Math and text font registration, default selection, ordered fallback chains and `mw_engine_fonts_json` |
| Limits | Literal `mw_limits_t` fields, per-request overrides, named `default` and `untrusted` profiles and `capabilities/1` |
| Threading | Opaque handles own their memory, one handle serializes calls, independent engines run in parallel and panics are caught at every entry point |

`mw_last_error_info()` returns a thread-local `mw_error_info_t` snapshot with `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, byte span, line and column.
Limit, command and glyph details live in `details_json`.
`MW_ERR_IO` is status `12`.

SVG defaults to `currentColor`, while raster rendering requires `MW_COLOR_MODE_RESOLVED` and reports `row_stride`, `pixel_format`, `color_space` and `premultiplied`.
Warnings return with results: `mw_scene_warnings_json` reads Scene warnings and `mw_engine_render_mathml` writes parsed warnings to its optional output buffer.
Release buffers with `mw_buf_free`, Scenes with `mw_scene_destroy` and engines with `mw_engine_destroy`.

See the [C API reference](https://lipen.github.io/mathwright/docs/reference/c-api/), [embed via C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) and [embed in C++](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/).
