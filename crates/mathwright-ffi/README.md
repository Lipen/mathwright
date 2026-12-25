# mathwright-ffi

C ABI for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/matrix-light.svg">
  <img src="../../website/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses">
</picture>

The crate builds `staticlib` and `cdylib` targets and ships the generated header at `include/mathwright.h`.
A header-only RAII wrapper is shipped at `include/mathwright.hpp`.
The repository also contains `cpp/` with `MathwrightConfig.cmake` for the `Mathwright::mathwright` CMake target and CMake/Meson smoke projects.
Every entry point catches Rust panics and reports failures through `mw_status` plus the thread-local `mw_last_error_info()` snapshot.
Opaque handles own their Rust memory, and option structs start with `struct_size` so fields can be appended without breaking older callers.

## Build

```sh
cargo build --release -p mathwright-ffi
```

The artifacts are `libmathwright_ffi.so` and `libmathwright_ffi.a` on Linux and `mathwright_ffi.dll` or `.lib` on Windows.
The optional `jni` feature adds JNI exports for the Android host without changing the C header:

```sh
cargo build --release -p mathwright-ffi --features jni
```

Android builds pass `--target aarch64-linux-android` or `--target x86_64-linux-android` through the Android Gradle project in `android/`.

## Example

```c
#include <mathwright.h>

mw_engine_options_t engine_opts;
mw_engine_options_init(&engine_opts);
engine_opts.flags = MW_ENGINE_AUTO_DEFAULT_FONTS;
mw_engine_t *engine = NULL;
mw_status status = mw_engine_create(&engine_opts, &engine);
uint32_t font_id = 0;
if (status == MW_OK) {
    status = mw_engine_register_font(engine, "lm-math", font_bytes, len, &font_id);
}
mw_request_options_t request;
mw_request_options_init(&request);
uint32_t scene_count = 0;
mw_scene_t *scene = NULL;
if (status == MW_OK) {
    status = mw_engine_layout_input(engine, &request, tex, tex_len, &scene);
}
if (status != MW_OK) {
    const mw_error_info_t *info = mw_last_error_info();
    fprintf(stderr, "%s\n", info != NULL && info->message != NULL ? info->message : "mathwright error");
}
```

Option structs are initialized with `mw_engine_options_init`, `mw_limits_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init`, `mw_draw_options_init` and `mw_trace_filter_init`.
Request options carry the explicit format string, request-scoped preamble source and optional limits override, and parse, validate, inspect, measure, layout and MathML rendering all consume them.
Scenes snapshot effective request limits at layout, and `mw_scene_to_commands`, `mw_render_svg` and `mw_render_rgba` use scene snapshots.
SVG defaults to `currentColor`, while raster output requires `MW_COLOR_MODE_RESOLVED` and reports `row_stride`, `pixel_format`, `color_space` and `premultiplied`.
Draw commands use `mw_draw_options_t` for `px` or `em` units, resolved or theme paint, viewport culling and precision.
Warnings are attached to results: `mw_scene_warnings_json` reads scene warnings, `mw_engine_render_mathml` writes parsed warnings to its optional warnings buffer, and parse, inspect, measure and validate JSON include diagnostics.
Limits profiles are available through `mw_engine_set_limits_profile`, `mw_limits_for_profile` and `capabilities.limits_profiles`.
Font roles and fallback chains use `mw_engine_add_text_font_fallback`, `mw_engine_set_text_font_fallbacks`, `mw_engine_clear_text_font_fallbacks` and `mw_engine_fonts_json`.
Editor geometry uses `mw_scene_trace_json`, `mw_scene_hit_test` and `mw_scene_selection_rects`.
`mw_last_error_info()` returns the thread-local `mw_error_info_t` snapshot with status, code, kind, stage, concise message, format, path, details JSON, byte span, line and column.
Limit, command and glyph data live in `details_json` rather than duplicate C fields.
Status codes are shared with every other Mathwright host, including `MW_ERR_PARSE`, `MW_ERR_MISSING_GLYPH`, `MW_ERR_IR`, `MW_ERR_FRONTEND` and `MW_ERR_IO`, where `MW_ERR_IO` is `12` and cancellation is host-local.
The 0.5.0 prebuilt C ABI archives were a preview. They used ABI version 1 and the same `.so.1` and `@rpath/libmathwright_ffi.dylib` names, so consumers must rebuild against 0.6.0 and verify `mw_version_string()` or capabilities instead of trusting `MW_ABI_VERSION` alone.
Buffers returned by the library are released with `mw_buf_free`, Scenes with `mw_scene_destroy` and engines with `mw_engine_destroy`.

See the [C API reference](https://lipen.github.io/mathwright/docs/reference/c-api/) and [embed via C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/).
