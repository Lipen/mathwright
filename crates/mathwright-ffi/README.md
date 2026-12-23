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

mw_engine_options_t engine_opts = {0};
engine_opts.struct_size = sizeof(engine_opts);
engine_opts.abi_version = MW_ABI_VERSION;
engine_opts.flags = MW_ENGINE_AUTO_DEFAULT_FONTS;
mw_engine_t *engine = NULL;
mw_status status = mw_engine_create(&engine_opts, &engine);
uint32_t font_id = 0;
if (status == MW_OK) {
    status = mw_engine_register_font(engine, "lm-math", font_bytes, len, &font_id);
}
if (status != MW_OK) {
    const mw_error_info_t *info = mw_last_error_info();
    fprintf(stderr, "%s\n", info != NULL && info->message != NULL ? info->message : "mathwright error");
}
```

Scenes snapshot engine limits at layout and deserialization; JSON, Scene, SVG and Canvas outputs reject results over `max_output_bytes`, and `mw_render_rgba` applies the snapshot's raster dimension, pixel and font-size limits.
Buffers returned by the library are released with `mw_buf_free`, Scenes with `mw_scene_destroy` and engines with `mw_engine_destroy`.
Engine limits and cache control are exposed through `mw_engine_get_limits`, `mw_engine_set_limits` and `mw_engine_clear_cache`. `mw_limits_t` fields are literal limits including zero, unlike `mw_engine_options_t.max_cache_entries` where zero keeps the default cache size.
`mw_engine_set_preamble(engine, source, len)` compiles and atomically replaces the active TeX preamble, while an empty source or `NULL` with `len == 0` clears it, and the C++ wrapper exposes `Engine::set_preamble(std::string_view)`.
Status codes are shared with every other Mathwright host, including `MW_ERR_PARSE`, `MW_ERR_MISSING_GLYPH`, `MW_ERR_IR`, `MW_ERR_FRONTEND`, `MW_ERR_CANCELLED` and `MW_ERR_IO`.
`mw_last_error_info()` returns the structured thread-local `mw_error_info_t` snapshot with status, code, kind, stage, full message, format, path, details JSON, byte span, line, column, command, limit, glyph and context fields.
`mw_engine_layout_input` lays out bytes in any input format, `mw_engine_register_text_font` registers a text font, `mw_engine_render_mathml` returns MathML through `mw_buffer_t`, and `mw_render_svg`/`mw_render_rgba` fill `mw_buffer_t` and `mw_image_t` structures.

See the [C API reference](https://lipen.github.io/mathwright/docs/reference/c-api/) and [embed via C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/).
