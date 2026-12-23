---
title: "How to embed Mathwright through the C ABI"
description: "Build the Mathwright staticlib or cdylib and call it from C with the generated header."
---

The `mathwright-ffi` crate builds a `staticlib` and `cdylib` and generates `include/mathwright.h` with cbindgen.
The header is committed and verified in CI.
For the header-only C++ wrapper with RAII types, CMake and Meson support, see [Embed in C++](../embed-in-cpp/).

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

## TeX preamble

`mw_engine_set_preamble(engine, source, len)` compiles and atomically replaces the active bounded TeX preamble on one engine.
An empty source, or `NULL` with `len == 0`, clears the preamble, while `NULL` with `len > 0` and invalid UTF-8 return `MW_ERR_INVALID_ARGUMENT`.
A failed compile preserves the previous preamble and layout cache.
The preamble affects only TeX input and does not change parsing for MathML, UnicodeMath, Typst math, OMML or AST JSON.
Installing the same preamble again is a no-op that preserves the cache, while a changed preamble clears cached layouts.

```c
const char *preamble = "\\newcommand{\\R}{\\mathbb{R}}";
status = mw_engine_set_preamble(engine, preamble, strlen(preamble));
if (status != MW_OK) {
    fprintf(stderr, "%s\n", mw_last_error());
    return 1;
}
```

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
`mw_last_error_info()` returns a structured thread-local `mw_error_info_t` snapshot with status, code, kind, stage, message, format, path, details JSON and byte span, valid until the next call on the same thread.
Every entry point catches Rust panics and returns `MW_ERR_INTERNAL` with a structured error snapshot.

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
| `MW_ERR_CANCELLED` | Background operation cancelled by the host |
| `MW_ERR_IO` | Host filesystem or environment error |
