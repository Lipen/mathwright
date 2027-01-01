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

## Host-controlled placeholder

For a host-owned paragraph engine, compose `mw_engine_measure_json` with a laid-out Scene and `mw_scene_to_commands`.
Use `MW_DRAW_UNITS_EM` and `MW_DRAW_PAINT_THEME` to get self-contained `draw-commands/1` paths in `em` with `currentColor` paint and no glyph ids.
The measurements and command geometry agree on `width`, `ascent` and `descent`, so the host can create a baseline-aligned placeholder and paint paths with its own Skia, Canvas or CoreGraphics backend.
See [compose formulas in paragraphs](https://lipen.github.io/mathwright/docs/how-to/compose-formulas-in-paragraphs/).

## C example

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>

static int report_error(const char *what, enum mw_status status) {
    const struct mw_error_info_t *info = mw_last_error_info();
    fprintf(stderr, "%s failed (%d): %s\n", what, (int)status,
            info != NULL && info->message != NULL ? info->message : "unknown error");
    return 1;
}

int main(int argc, char **argv) {
    const char *font_path = argc > 1 ? argv[1] : "fonts/latinmodern-math.otf";
    FILE *font_file = fopen(font_path, "rb");
    if (font_file == NULL) {
        perror(font_path);
        return 1;
    }
    fseek(font_file, 0, SEEK_END);
    long font_size = ftell(font_file);
    fseek(font_file, 0, SEEK_SET);
    if (font_size <= 0) {
        fclose(font_file);
        return 1;
    }
    uint8_t *font_bytes = malloc((size_t)font_size);
    if (font_bytes == NULL || fread(font_bytes, 1, (size_t)font_size, font_file) != (size_t)font_size) {
        free(font_bytes);
        fclose(font_file);
        return 1;
    }
    fclose(font_file);

    mw_engine_t *engine = NULL;
    mw_scene_t *scene = NULL;
    mw_buffer_t svg = {sizeof(svg), NULL, 0};
    int exit_code = 1;

    mw_engine_options_t engine_opts;
    mw_engine_options_init(&engine_opts);
    engine_opts.flags = MW_ENGINE_AUTO_DEFAULT_FONTS;
    mw_status status = mw_engine_create(&engine_opts, &engine);
    if (status != MW_OK) {
        free(font_bytes);
        return report_error("mw_engine_create", status);
    }

    uint32_t font_id = 0;
    status = mw_engine_register_font(engine, "lm-math", font_bytes, (size_t)font_size, &font_id);
    free(font_bytes);
    if (status != MW_OK) {
        report_error("mw_engine_register_font", status);
        goto cleanup;
    }

    const char formula[] = "\\frac{a+b}{c}";
    mw_request_options_t request;
    mw_request_options_init(&request);
    request.flags = MW_REQUEST_DISPLAY;
    status = mw_engine_layout_input(
        engine, &request, (const uint8_t *)formula, sizeof(formula) - 1, &scene);
    if (status != MW_OK) {
        report_error("mw_engine_layout_input", status);
        goto cleanup;
    }

    mw_render_options_t render;
    mw_render_options_init(&render);
    render.px_per_em = 32.0;
    status = mw_render_svg(scene, &render, &svg);
    if (status != MW_OK) {
        report_error("mw_render_svg", status);
        goto cleanup;
    }

    fwrite(svg.data, 1, svg.len, stdout);
    exit_code = 0;

cleanup:
    if (svg.data != NULL) {
        mw_buf_free(svg.data, svg.len);
    }
    mw_scene_destroy(scene);
    mw_engine_destroy(engine);
    return exit_code;
}
```

Compile and run it after building the library:

```sh
cc -std=c11 -Wall -Wextra -Icrates/mathwright-ffi/include example.c -Ltarget/release -lmathwright_ffi -o example
LD_LIBRARY_PATH=target/release ./example fonts/latinmodern-math.otf > formula.svg
```

All option structs start with `struct_size` and are initialized by `mw_engine_options_init`, `mw_limits_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init` and `mw_draw_options_init`.
Request options carry the explicit format, request-scoped preamble and optional limits override. `wrap_width` and `wrap_align` (`MW_WRAP_ALIGN_CENTER` by default or `MW_WRAP_ALIGN_LEFT`) apply only to layout-producing operations, while parse, validate, render MathML, export and speech reject wrap settings.

## Surface

| Area | Contract |
|---|---|
| Operations | `mw_engine_layout_input`, parse, validate, inspect, measure, source regions, MathML and text export entry points using `mw_request_options_t` |
| Rendering | SVG plain text, straight RGBA with raster metadata, `draw-commands/1` and MathML |
| Fonts | Math and text font registration, default selection, ordered fallback chains and `mw_engine_fonts_json` |
| Limits | Literal `mw_limits_t` fields, per-request overrides, named `default` and `untrusted` profiles and `capabilities/1` |
| Threading | Opaque handles own their memory, one handle serializes calls, independent engines run in parallel and panics are caught at every entry point |

`mw_last_error_info()` returns a thread-local `mw_error_info_t` snapshot with `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, byte span, line and column.
Limit, command and glyph details live in `details_json`.
`MW_ERR_IO` is status `12`.

SVG defaults to `currentColor`, while raster rendering requires `MW_COLOR_MODE_RESOLVED` and reports `row_stride`, `pixel_format`, `color_space` and `premultiplied`.
Warnings return with results: `mw_scene_warnings_json` reads Scene warnings, `mw_engine_render_mathml` writes parsed warnings to its optional output buffer, and `mw_engine_export_text_json` includes `warnings` with canonical `text`, `format` and `losses`.
`mw_engine_source_regions_json` returns `{ width, ascent, descent, warnings, regions }` with UTF-8 byte spans and absolute `em` bounds.
Release buffers with `mw_buf_free`, Scenes with `mw_scene_destroy` and engines with `mw_engine_destroy`.

See the [C API reference](https://lipen.github.io/mathwright/docs/reference/c-api/), [embed via C ABI](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) and [embed in C++](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/).
