---
title: "How to embed Mathwright through the C ABI"
description: "Build the Mathwright staticlib or cdylib and call the 0.6.0 C ABI from C with the generated header."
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

GitHub Releases provide shared-library archives for Linux x64/arm64, Windows x64, macOS x64/arm64 and OpenHarmony arm64/x64.
Each archive contains `include/mathwright.h`, `include/mathwright.hpp`, the shared library, `lib/cmake/Mathwright`, `lib/pkgconfig/mathwright.pc`, Latin Modern Math and Roman fonts, and project and font licenses.
Linux x64 and arm64 ship `libmathwright_ffi.so.1` with a `libmathwright_ffi.so` symlink, macOS uses `@rpath/libmathwright_ffi.dylib`, and OHOS uses unversioned `libmathwright_ffi.so`.

```sh
tar -xzf mathwright-0.13.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.13.0-linux-x64"
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" pkg-config --cflags --libs mathwright
```

`Mathwright::mathwright` from CMake and `dependency('mathwright')` from Meson use the installed prefix without Rust.
The archive also contains `share/mathwright/fonts/latinmodern-math.otf` and `share/mathwright/fonts/lmroman10-regular.otf` for explicit registration.

Prebuilt 0.5.0 artifacts were a preview and are not compatible with 0.6.0.
Both releases use `MW_ABI_VERSION = 1` and the same `.so.1` or `@rpath/libmathwright_ffi.dylib` name, so an old 0.5.0 library can still load when symbol names happen to match.
Always check `mw_version_string()` or the `engine_version` and `schemas` fields from `mw_engine_capabilities_json` against expected 0.6.0 and fail clearly on mismatch.

## Minimal C program

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void print_error(void) {
    const mw_error_info_t *info = mw_last_error_info();
    if (info != NULL && info->message != NULL) {
        fprintf(stderr, "%s (code=%s stage=%s details=%s)\n",
                info->message,
                info->code != NULL ? info->code : "",
                info->stage != NULL ? info->stage : "",
                info->details_json != NULL ? info->details_json : "");
    }
}

int main(void) {
    if (strcmp(mw_version_string(), "0.6.0") != 0) {
        fprintf(stderr, "expected Mathwright 0.6.0, loaded %s\n", mw_version_string());
        return 3;
    }

    mw_engine_options_t engine_opts;
    mw_engine_options_init(&engine_opts);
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

    mw_request_options_t request;
    mw_request_options_init(&request);
    request.flags = MW_REQUEST_DISPLAY;
    const char *tex = "\\frac{a+b}{c}";
    mw_scene_t *scene = NULL;
    status = mw_engine_layout_input(
        engine, &request, (const uint8_t *)tex, strlen(tex), &scene);
    if (status != MW_OK) {
        print_error();
        mw_engine_destroy(engine);
        free(font);
        return 1;
    }

    mw_render_options_t render;
    mw_render_options_init(&render);
    render.px_per_em = 32.0;
    render.color_mode = MW_COLOR_MODE_RESOLVED;
    render.rgba_color = 0x000000FFu;
    mw_buffer_t svg = {0};
    if (mw_render_svg(scene, &render, &svg) == MW_OK) {
        fwrite(svg.data, 1, svg.len, stdout);
        mw_buf_free(svg.data, svg.len);
    }

    mw_buffer_t warnings = {0};
    if (mw_scene_warnings_json(scene, &warnings) == MW_OK) {
        mw_buf_free(warnings.data, warnings.len);
    }

    mw_scene_destroy(scene);
    free(font);
    mw_engine_destroy(engine);
    return 0;
}
```

Save the program above as `ffi-smoke.c`, then compile and run it against the release library.

```sh
cc -std=gnu11 -I include ffi-smoke.c \
  -L target/release -lmathwright_ffi -Wl,-rpath,"$PWD/target/release" \
  -lm -ldl -lpthread -o ffi-smoke
./ffi-smoke
```

## Text fonts and fallback

`mw_engine_register_font` registers a math font, while `mw_engine_register_text_font` registers a text font used by `\text{}`.
`mw_engine_set_default_math_font` and `mw_engine_set_default_text_font` select explicit defaults.
`MW_ENGINE_AUTO_DEFAULT_FONTS` in `mw_engine_options_t.flags` selects the first registered math and text font automatically.
`mw_engine_add_text_font_fallback`, `mw_engine_set_text_font_fallbacks` and `mw_engine_clear_text_font_fallbacks` manage the ordered text chain, which accepts only text-role fonts.
When no text font is registered or selected, `\text{}` falls back to the default math font.
`mw_engine_fonts_json` writes the `fonts/1` report with roles, fingerprints, metrics, coverage and fallback positions.

## TeX preamble

`mw_engine_set_preamble(engine, source, len)` compiles and atomically replaces the engine-scoped bounded TeX preamble.
An empty source, or `NULL` with `len == 0`, clears the preamble, while `NULL` with `len > 0` and invalid UTF-8 return `MW_ERR_INVALID_ARGUMENT`.
A failed compile preserves the previous preamble and layout cache, and preamble errors carry `format = "tex"`.
The preamble affects only TeX input and does not change parsing for MathML, UnicodeMath, AsciiMath, Typst math, OMML or AST JSON.
Installing the same preamble again preserves the cache, while a changed preamble clears cached layouts.
Request-scoped preambles use `mw_request_options_t.preamble` and `preamble_len`. A positive `mw_request_options_t.wrap_width` with `mw_request_options_t.wrap_align` (`MW_WRAP_ALIGN_CENTER` by default or `MW_WRAP_ALIGN_LEFT`) enables opt-in root display row wrapping in `em` for layout-producing operations without mutating engine state or clearing the shared cache; non-layout operations reject wrap settings.

```c
const char *preamble = "\\newcommand{\\R}{\\mathbb{R}}";
status = mw_engine_set_preamble(engine, preamble, strlen(preamble));
if (status != MW_OK) {
    print_error();
    return 1;
}
```

## Requests, limits and profiles

`mw_engine_parse_json`, `mw_engine_validate_json`, `mw_engine_inspect_json`, `mw_engine_inspect_json_filtered`, `mw_engine_measure_json`, `mw_engine_layout_input` and `mw_engine_render_mathml` take a non-null `mw_request_options_t`.
Always call `mw_request_options_init` and set an explicit `format` string such as `"tex"` or `"auto"`.
`MW_REQUEST_DISPLAY` enables display style, and `MW_REQUEST_LIMITS` applies a complete per-call limits override without modifying engine limits.
`mw_engine_set_limits_profile` and `mw_limits_for_profile` support `default` and `untrusted`.
`mw_inspection_filter_t` plus `mw_engine_inspect_json_filtered` select sections and limit depth, offset and per-list counts.
Layout warnings belong to the Scene and are read with `mw_scene_warnings_json`, while MathML warnings return through the optional `out_warnings` buffer of `mw_engine_render_mathml`.

## Memory rules

Input font bytes are copied during `mw_engine_register_font` and `mw_engine_register_text_font`, so the caller may free them right after the call returns.
`mw_buffer_t.data`, `mw_image_t.data` and JSON byte outputs are owned by the library and released with `mw_buf_free(data, len)`.
Pass the exact returned length. Every producer allocates an exact boxed slice, and passing another length is undefined behavior.
`mw_render_svg` returns UTF-8 bytes without a required trailing NUL, and callers that need a C string append one themselves.
Scenes are released with `mw_scene_destroy` and engines with `mw_engine_destroy`.

## Option structs and ABI evolution

Every option struct starts with `struct_size` and is initialized by its init function rather than with zeroed memory.
The init functions are `mw_limits_init`, `mw_engine_options_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init` and `mw_draw_options_init`.
New fields are appended and callers pass their struct size.
Fields beyond `struct_size` are ignored, so older callers keep working after an additive upgrade.
`mw_engine_options_t.abi_version` of zero accepts the current ABI version.
`mw_abi_version()` reports the ABI number, while `mw_version_string()` and capabilities report the package version and schema versions needed to reject a mismatched 0.5.0 preview library.
`mw_render_options_t` carries a pixel viewport rectangle when `flags` includes `MW_RENDER_VIEWPORT`.
`mw_render_options_init` selects SVG `currentColor`, while `mw_render_rgba` requires `MW_COLOR_MODE_RESOLVED`.

## Threading and panics

`mw_engine_t` may be shared across threads because access is serialized internally. `mw_scene_t` is immutable and can be rendered from many threads at once.
`mw_last_error_info()` returns a structured thread-local `mw_error_info_t` snapshot with `status`, `code`, `kind`, `stage`, a concise `message`, `format`, `path`, `details_json`, the byte span (`span_start`/`span_end`), `line` and `column`, valid until the next call on the same thread. Kind-specific values such as command, limit and glyph details live inside `details_json`.
Every entry point catches Rust panics and returns `MW_ERR_INTERNAL` with a structured error snapshot.

## Status codes

| Status | Meaning |
|---|---|
| `MW_OK` | Success |
| `MW_ERR_INVALID_ARGUMENT` | Null pointer, malformed option or empty input |
| `MW_ERR_PARSE` | Input syntax error |
| `MW_ERR_UNSUPPORTED` | Unsupported command, construct or environment |
| `MW_ERR_MISSING_GLYPH` | Missing math glyph |
| `MW_ERR_FONT` | Font registration or table error |
| `MW_ERR_RESOURCE_LIMIT` | Limit exceeded |
| `MW_ERR_SCENE` | Scene serialization or validation error |
| `MW_ERR_RENDER` | Backend render error |
| `MW_ERR_INTERNAL` | Internal error or caught panic |
| `MW_ERR_IR` | Math IR validation or conversion error |
| `MW_ERR_FRONTEND` | Input frontend format or schema error |
| `MW_ERR_IO` | Host filesystem or environment error |
