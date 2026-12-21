# mathwright-ffi

C ABI for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Rendered formula: two by two matrix with entries a, b, c, d in parentheses">
</picture>

The crate builds `staticlib` and `cdylib` targets and ships the generated header at `include/mathwright.h`.
A header-only RAII wrapper lives at `include/mathwright.hpp`, and `cmake/MathwrightConfig.cmake` provides a `Mathwright::mathwright` CMake target.
Working C++ smoke projects for CMake and Meson live in `ffi-tests/cpp/`.
Every entry point catches Rust panics and reports failures through `mw_status` plus the thread-local `mw_last_error()` message.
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

mw_engine_options_t engine_opts = { sizeof(engine_opts), 0, 0 };
mw_engine_t *engine = mw_engine_create(&engine_opts);
mw_status status = mw_engine_register_font(engine, "lm-math", font_bytes, len, &font_id);
if (status != MW_OK) {
    fprintf(stderr, "%s\n", mw_last_error());
}
```

Scenes snapshot engine limits at layout and deserialization; JSON, Scene, SVG and Canvas outputs reject results over `max_output_bytes`, and `mw_render_rgba` applies the snapshot's raster dimension, pixel and font-size limits.
Buffers returned by the library are released with `mw_buf_free`, Scenes with `mw_scene_destroy` and engines with `mw_engine_destroy`.
Engine limits and cache control are exposed through `mw_engine_get_limits`, `mw_engine_set_limits` and `mw_engine_clear_cache`. `mw_limits_t` fields are literal limits including zero, unlike `mw_engine_options_t.max_cache_entries` where zero keeps the default cache size.
Status codes are shared with every other Mathwright host, including `MW_ERR_PARSE`, `MW_ERR_MISSING_GLYPH`, `MW_ERR_IR` and `MW_ERR_FRONTEND`.

See the [C API reference](https://lipen.github.io/mathwright/docs/reference/c-api/) and [embed via C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/).
