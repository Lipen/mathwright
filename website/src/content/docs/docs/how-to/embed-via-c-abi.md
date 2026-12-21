---
title: "How to embed Mathwright through the C ABI"
description: "The mathwright-ffi crate builds a staticlib and cdylib and generates include/mathwright.h with cbindgen."
---

The `mathwright-ffi` crate builds a `staticlib` and `cdylib` and generates `include/mathwright.h` with cbindgen.
The header is committed and verified in CI.

## Build the library

```sh
cargo build --release -p mathwright-ffi
```

Artifacts are `libmathwright_ffi.so` and `libmathwright_ffi.a` on Linux and `mathwright_ffi.dll` or `.lib` on Windows. `build.rs` writes `include/mathwright.h` during the build.
Run `git diff --exit-code include/mathwright.h` to detect header drift.

## Minimal C program

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    mw_engine_options_t engine_opts = { sizeof(engine_opts), 0, 0 };
    mw_engine_t *engine = mw_engine_create(&engine_opts);
    if (!engine) return 2;

    FILE *file = fopen("fonts/latinmodern-math.otf", "rb");
    if (!file) {
        mw_engine_destroy(engine);
        return 2;
    }
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    rewind(file);
    uint8_t *font = malloc((size_t)size);
    fread(font, 1, (size_t)size, file);
    fclose(file);

    uint32_t id = 0;
    mw_status status = mw_engine_register_font(engine, "lm-math", font, (size_t)size, &id);
    if (status != MW_OK) {
        fprintf(stderr, "%s\n", mw_last_error());
        return 1;
    }
    mw_engine_set_default_math_font(engine, id);

    mw_layout_options_t layout = { sizeof(layout), MW_LAYOUT_DISPLAY };
    mw_scene_t *scene = NULL;
    status = mw_engine_layout(engine, "\\frac{a+b}{c}", &layout, &scene);
    if (status != MW_OK) {
        fprintf(stderr, "%s\n", mw_last_error());
        return 1;
    }

    mw_render_options_t render = { sizeof(render), 32.0, 0x000000FFu };
    char *svg = NULL;
    if (mw_render_svg(scene, &render, &svg) == MW_OK) {
        printf("%s", svg);
        mw_buf_free((uint8_t *)svg, strlen(svg) + 1);
    }

    mw_scene_destroy(scene);
    free(font);
    mw_engine_destroy(engine);
    return 0;
}
```

Compile and run it against the built library.

```sh
cc -std=gnu11 -I include ffi-tests/main.c \
  -L target/debug -lmathwright_ffi -Wl,-rpath,"$PWD/target/debug" \
  -lm -ldl -lpthread -o ffi-smoke
./ffi-smoke
```

## Add the library to a CMake project

A CMake target can include `include/mathwright.h` and link the built `mathwright_ffi` library directly.

```cmake
cmake_minimum_required(VERSION 3.20)
project(math_demo C)

set(MATHWRIGHT_ROOT "/path/to/mathwright")
add_executable(math_demo main.c)
target_include_directories(math_demo PRIVATE "${MATHWRIGHT_ROOT}/include")

find_library(MATHWRIGHT_FFI mathwright_ffi HINTS "${MATHWRIGHT_ROOT}/target/release" REQUIRED)
find_package(Threads REQUIRED)
target_link_libraries(math_demo PRIVATE ${MATHWRIGHT_FFI} Threads::Threads ${CMAKE_DL_LIBS})
if(UNIX AND NOT APPLE)
    target_link_libraries(math_demo PRIVATE m)
endif()
set_target_properties(math_demo PROPERTIES BUILD_RPATH "${MATHWRIGHT_ROOT}/target/release")
```

Configure and build with `cmake -S . -B build -DCMAKE_BUILD_TYPE=Release` and `cmake --build build`.
For static linking add the platform system libraries shown above, while macOS uses the system libraries through `Threads::Threads` and `CMAKE_DL_LIBS`.

## Memory rules

Input font bytes are copied during `mw_engine_register_font`, so the caller may free them right after the call returns.
Buffers returned through `uint8_t **out` or `char **out` are owned by the library and released with `mw_buf_free(pointer, len)`.
Pass the exact length returned through `out_len` for byte buffers, and `strlen(svg) + 1` for NUL-terminated SVG strings.
Scenes are released with `mw_scene_destroy` and engines with `mw_engine_destroy`.

## Option structs and ABI evolution

Every option struct starts with `struct_size`.
New fields are appended and callers pass their struct size.
Fields beyond `struct_size` are ignored, so older callers keep working after a minor upgrade. `mw_engine_options_t.abi_version` of zero accepts the current ABI version. `mw_abi_version()` and `mw_version_string()` report version numbers.

## Threading and panics

`mw_engine_t` may be shared across threads because access is serialized internally. `mw_scene_t` is immutable and can be rendered from many threads at once. `mw_last_error()` returns a thread-local string valid until the next FFI call on that thread.
Every entry point catches Rust panics and returns `MW_ERR_INTERNAL` with an error message.

## Status codes

| Status | Meaning |
|---|---|
| `MW_OK` | Success |
| `MW_ERR_INVALID_ARGUMENT` | Null pointer or malformed option |
| `MW_ERR_PARSE` | TeX syntax error |
| `MW_ERR_UNSUPPORTED` | Unsupported command or environment |
| `MW_ERR_MISSING_GLYPH` | Missing math glyph |
| `MW_ERR_FONT` | Font registration or table error |
| `MW_ERR_RESOURCE_LIMIT` | Limit exceeded |
| `MW_ERR_SCENE` | Scene serialization error |
| `MW_ERR_RENDER` | Backend render error |
| `MW_ERR_INTERNAL` | Internal error or caught panic |
| `MW_ERR_IR` | Math IR validation or conversion error |
| `MW_ERR_FRONTEND` | Input frontend format or schema error |
