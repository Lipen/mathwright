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

## Prebuilt packages

GitHub Releases provide shared-library archives for Linux x64, Windows x64, macOS x64/arm64 and OpenHarmony arm64/x64.
Linux arm64/musl, Android/iOS C ABI archives, staticlib, manifest, SBOM and signing are intentionally excluded from the first prebuilt wave.
Each archive contains `include/mathwright.h`, `include/mathwright.hpp`, the shared library, `lib/cmake/Mathwright`, `lib/pkgconfig/mathwright.pc`, Latin Modern Math and Roman fonts, and project and font licenses.
Linux x64 ships `libmathwright_ffi.so.1` with a `libmathwright_ffi.so` symlink, macOS uses `@rpath/libmathwright_ffi.dylib`, and OHOS uses unversioned `libmathwright_ffi.so`.

```sh
tar -xzf mathwright-0.4.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.4.0-linux-x64"
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" pkg-config --cflags --libs mathwright
```

`Mathwright::mathwright` from CMake and `dependency('mathwright')` from Meson use the installed prefix without Rust.
The archive also contains `share/mathwright/fonts/latinmodern-math.otf` and `share/mathwright/fonts/lmroman10-regular.otf` for explicit registration.

## Minimal C program

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void print_error(void) {
    const mw_error_info_t *info = mw_last_error_info();
    if (info != NULL && info->message != NULL) {
        fprintf(stderr, "%s\n", info->message);
    }
}

int main(void) {
    mw_engine_options_t engine_opts = {0};
    engine_opts.struct_size = sizeof(engine_opts);
    engine_opts.abi_version = MW_ABI_VERSION;
    engine_opts.flags = MW_ENGINE_AUTO_DEFAULT_FONTS;
    mw_engine_t *engine = NULL;
    mw_status status = mw_engine_create(&engine_opts, &engine);
    if (status != MW_OK) {
        print_error();
        return 1;
    }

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
    status = mw_engine_register_font(engine, "lm-math", font, (size_t)size, &id);
    if (status != MW_OK) {
        print_error();
        mw_engine_destroy(engine);
        free(font);
        return 1;
    }

    mw_layout_options_t layout = {0};
    layout.struct_size = sizeof(layout);
    layout.flags = MW_LAYOUT_DISPLAY;
    const char *tex = "\\frac{a+b}{c}";
    mw_scene_t *scene = NULL;
    status = mw_engine_layout_input(
        engine, "tex", (const uint8_t *)tex, strlen(tex), &layout, &scene);
    if (status != MW_OK) {
        print_error();
        mw_engine_destroy(engine);
        free(font);
        return 1;
    }

    mw_render_options_t render = {0};
    render.struct_size = sizeof(render);
    render.px_per_em = 32.0;
    render.rgba_color = 0x000000FFu;
    mw_buffer_t svg = {0};
    if (mw_render_svg(scene, &render, &svg) == MW_OK) {
        fwrite(svg.data, 1, svg.len, stdout);
        mw_buf_free(svg.data, svg.len);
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

## Text fonts and defaults

`mw_engine_register_font` registers a math font, while `mw_engine_register_text_font` registers a text font used by `\text{}`.
`mw_engine_set_default_math_font` and `mw_engine_set_default_text_font` select explicit defaults.
`MW_ENGINE_AUTO_DEFAULT_FONTS` in `mw_engine_options_t.flags` selects the first registered math and text font automatically, matching the N-API hosts.
When no text font is registered, `\text{}` falls back to the default math font.

## TeX preamble

`mw_engine_set_preamble(engine, source, len)` compiles and atomically replaces the active bounded TeX preamble on one engine.
An empty source, or `NULL` with `len == 0`, clears the preamble, while `NULL` with `len > 0` and invalid UTF-8 return `MW_ERR_INVALID_ARGUMENT`.
A failed compile preserves the previous preamble and layout cache, and preamble errors carry `format = "tex"`.
The preamble affects only TeX input and does not change parsing for MathML, UnicodeMath, Typst math, OMML or AST JSON.
Installing the same preamble again preserves the cache, while a changed preamble clears cached layouts.

```c
const char *preamble = "\\newcommand{\\R}{\\mathbb{R}}";
status = mw_engine_set_preamble(engine, preamble, strlen(preamble));
if (status != MW_OK) {
    print_error();
    return 1;
}
```

## Memory rules

Input font bytes are copied during `mw_engine_register_font` and `mw_engine_register_text_font`, so the caller may free them right after the call returns.
`mw_buffer_t.data`, `mw_image_t.data` and JSON byte outputs are owned by the library and released with `mw_buf_free(data, len)`.
Pass the exact returned length. Every producer allocates an exact boxed slice, and passing another length is undefined behavior.
`mw_render_svg` returns UTF-8 bytes without a required trailing NUL, and callers that need a C string append one themselves.
Scenes are released with `mw_scene_destroy` and engines with `mw_engine_destroy`.

## Option structs and ABI evolution

Every option struct starts with `struct_size`.
New fields are appended and callers pass their struct size.
Fields beyond `struct_size` are ignored, so older callers keep working after a minor upgrade. `mw_engine_options_t.abi_version` of zero accepts the current ABI version. `mw_abi_version()` and `mw_version_string()` report version numbers.
`mw_render_options_t` carries a pixel viewport rectangle when `flags` includes `MW_RENDER_VIEWPORT`.

## Threading and panics

`mw_engine_t` may be shared across threads because access is serialized internally. `mw_scene_t` is immutable and can be rendered from many threads at once.
`mw_last_error_info()` returns a structured thread-local `mw_error_info_t` snapshot with status, code, kind, stage, full message, format, path, details JSON, byte span, line, column, command, limit, glyph and context fields, valid until the next call on the same thread.
Every entry point catches Rust panics and returns `MW_ERR_INTERNAL` with a structured error snapshot.

## Status codes

| Status | Meaning |
|---|---|
| `MW_OK` | Success |
| `MW_ERR_INVALID_ARGUMENT` | Null pointer, malformed option or empty input |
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
