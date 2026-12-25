#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "mathwright.h"

#define CHECK(condition, message)                                                \
    do {                                                                         \
        if (!(condition)) {                                                      \
            fprintf(stderr, "ffi-smoke: %s (line %d)\n", message, __LINE__);     \
            return 1;                                                            \
        }                                                                        \
    } while (0)

static uint8_t *read_file(const char *path, size_t *out_len) {
    FILE *file = fopen(path, "rb");
    if (!file) {
        return NULL;
    }
    if (fseek(file, 0, SEEK_END) != 0) {
        fclose(file);
        return NULL;
    }
    long size = ftell(file);
    if (size <= 0) {
        fclose(file);
        return NULL;
    }
    rewind(file);
    uint8_t *data = (uint8_t *)malloc((size_t)size);
    if (!data) {
        fclose(file);
        return NULL;
    }
    size_t read = fread(data, 1, (size_t)size, file);
    fclose(file);
    if (read != (size_t)size) {
        free(data);
        return NULL;
    }
    *out_len = (size_t)size;
    return data;
}

static mw_request_options_t request_options(const char *format, uint32_t flags) {
    mw_request_options_t options;
    mw_request_options_init(&options);
    options.format = format;
    options.flags = flags;
    return options;
}

static mw_status layout_input(
    mw_engine_t *engine,
    const char *format,
    const uint8_t *input,
    size_t len,
    const mw_request_options_t *options,
    mw_scene_t **out) {
    mw_request_options_t defaults;
    if (!options) {
        defaults = request_options(format, 0);
        options = &defaults;
    }
    return mw_engine_layout_input(engine, options, input, len, out);
}

static mw_status layout_tex(
    mw_engine_t *engine,
    const char *tex,
    const mw_request_options_t *options,
    mw_scene_t **out) {
    return layout_input(engine, "tex", (const uint8_t *)tex, strlen(tex), options, out);
}

static int buffer_contains(const mw_buffer_t *buffer, const char *needle) {
    if (!buffer->data) {
        return 0;
    }
    return memmem(buffer->data, buffer->len, needle, strlen(needle)) != NULL;
}

int main(int argc, char **argv) {
    const char *math_font_path = argc > 1 ? argv[1] : "fonts/latinmodern-math.otf";
    const char *text_font_path = argc > 2 ? argv[2] : "fonts/lmroman10-regular.otf";
    CHECK(mw_abi_version() == MW_ABI_VERSION, "abi version");
    CHECK(mw_version_string() != NULL, "version string");

    size_t math_len = 0;
    uint8_t *math_data = read_file(math_font_path, &math_len);
    CHECK(math_data != NULL, "math font readable");
    size_t text_len = 0;
    uint8_t *text_data = read_file(text_font_path, &text_len);
    CHECK(text_data != NULL, "text font readable");

    mw_engine_options_t engine_options;
    mw_engine_options_init(&engine_options);
    engine_options.abi_version = MW_ABI_VERSION;
    engine_options.flags = MW_ENGINE_AUTO_DEFAULT_FONTS;
    mw_engine_t *engine = NULL;
    mw_status status = mw_engine_create(&engine_options, &engine);
    CHECK(status == MW_OK && engine != NULL, "engine created");

    uint32_t font_id = 0;
    CHECK(mw_engine_register_font(engine, "lm-math", math_data, math_len, &font_id) == MW_OK,
          "math font registered");
    uint32_t text_font_id = 0;
    CHECK(mw_engine_register_text_font(engine, "lm-text", text_data, text_len, &text_font_id) == MW_OK,
          "text font registered");
    CHECK(mw_engine_set_default_math_font(engine, font_id) == MW_OK, "math default accepted");
    CHECK(mw_engine_set_default_text_font(engine, text_font_id) == MW_OK, "text default accepted");

    mw_limits_t initial_limits;
    mw_limits_init(&initial_limits);
    initial_limits.max_cache_entries = 32;
    CHECK(mw_engine_set_limits(engine, &initial_limits) == MW_OK, "initial cache limit accepted");
    mw_limits_t configured_limits;
    mw_limits_init(&configured_limits);
    CHECK(mw_engine_get_limits(engine, &configured_limits) == MW_OK, "get configured limits");
    CHECK(configured_limits.max_cache_entries == 32, "cache limit from limits struct");

    mw_request_options_t display = request_options("tex", MW_REQUEST_DISPLAY);
    mw_scene_t *scene = NULL;
    const char *preamble = "\\newcommand{\\R}{\\mathbb{R}}";
    CHECK(mw_engine_set_preamble(engine, preamble, strlen(preamble)) == MW_OK,
          "preamble set");
    mw_scene_t *macro_scene = NULL;
    CHECK(layout_tex(engine, "\\R", NULL, &macro_scene) == MW_OK && macro_scene != NULL,
          "preamble macro layout");
    mw_scene_destroy(macro_scene);
    const char *invalid_preamble = "\\newcommand{\\a}{x}\\newcommand{\\a}{y}";
    CHECK(mw_engine_set_preamble(engine, invalid_preamble, strlen(invalid_preamble)) != MW_OK,
          "invalid preamble rejected");
    const mw_error_info_t *info = mw_last_error_info();
    CHECK(info != NULL && info->status != MW_OK, "preamble info status");
    CHECK(info->stage != NULL && strcmp(info->stage, "input") == 0, "preamble info stage");
    CHECK(info->format != NULL && strcmp(info->format, "tex") == 0, "preamble info format");
    CHECK(layout_tex(engine, "\\R", NULL, &macro_scene) == MW_OK && macro_scene != NULL,
          "failed preamble install preserves previous preamble");
    mw_scene_destroy(macro_scene);
    CHECK(mw_engine_set_preamble(engine, NULL, 0) == MW_OK, "null zero-length preamble clears");
    CHECK(layout_tex(engine, "\\R", NULL, &macro_scene) == MW_ERR_UNSUPPORTED,
          "cleared preamble removes macro");
    CHECK(mw_engine_set_preamble(engine, NULL, 1) == MW_ERR_INVALID_ARGUMENT,
          "null non-zero preamble rejected");
    const unsigned char bad_utf8[] = {0xFF};
    CHECK(mw_engine_set_preamble(engine, (const char *)bad_utf8, 1) == MW_ERR_INVALID_ARGUMENT,
          "invalid utf8 preamble rejected");

    status = layout_tex(engine, "\\frac{a+b}{c}", &display, &scene);
    CHECK(status == MW_OK && scene != NULL, "layout ok");
    status = layout_tex(engine, "\\text{hello} $x^2$", NULL, &macro_scene);
    CHECK(status == MW_OK && macro_scene != NULL, "text plus math layout");
    mw_scene_destroy(macro_scene);
    status = layout_tex(engine, "", NULL, &macro_scene);
    CHECK(status == MW_ERR_INVALID_ARGUMENT, "empty input rejected");
    CHECK(macro_scene == NULL, "empty input leaves scene null");

    const char *mathml_input = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
    mw_request_options_t mathml_request = request_options("mathml", 0);
    status = layout_input(
        engine,
        "mathml",
        (const uint8_t *)mathml_input,
        strlen(mathml_input),
        &mathml_request,
        &macro_scene);
    CHECK(status == MW_OK && macro_scene != NULL, "mathml layout input");
    mw_scene_destroy(macro_scene);

    double width = 0.0;
    double ascent = 0.0;
    double descent = 0.0;
    CHECK(mw_scene_metrics(scene, &width, &ascent, &descent) == MW_OK, "metrics ok");
    CHECK(width > 1.0 && ascent > 0.5 && descent > 0.2, "metrics positive");
    size_t item_count = 0;
    CHECK(mw_scene_item_count(scene, &item_count) == MW_OK, "item count ok");
    CHECK(item_count >= 3, "item count plausible");

    mw_render_options_t svg_options;
    mw_render_options_init(&svg_options);
    svg_options.px_per_em = 32.0;
    mw_buffer_t svg = {0};
    status = mw_render_svg(scene, &svg_options, &svg);
    CHECK(status == MW_OK && svg.data != NULL && svg.len > 0, "svg render ok");
    CHECK(buffer_contains(&svg, "<svg") && buffer_contains(&svg, "<path"), "svg root and path");
    CHECK(buffer_contains(&svg, "currentColor"), "svg default currentColor");
    mw_buf_free(svg.data, svg.len);

    mw_render_options_t render_options = svg_options;
    render_options.color_mode = MW_COLOR_MODE_RESOLVED;
    render_options.rgba_color = 0x000000FFu;

    mw_image_t image = {0};
    status = mw_render_rgba(scene, &render_options, &image);
    CHECK(status == MW_OK && image.data != NULL, "rgba render ok");
    CHECK(image.width > 10 && image.height > 10, "rgba dimensions");
    CHECK(image.row_stride == image.width * 4 && image.pixel_format == MW_PIXEL_FORMAT_RGBA8 &&
              image.color_space == MW_COLOR_SPACE_SRGB && image.premultiplied == 0,
          "rgba metadata");
    int painted = 0;
    for (size_t i = 0; i < image.width * image.height; i++) {
        if (image.data[i * 4 + 3] > 0) {
            painted = 1;
            break;
        }
    }
    CHECK(painted, "rgba has painted pixels");
    mw_buf_free(image.data, image.len);

    mw_render_options_t viewport_options = render_options;
    viewport_options.flags = MW_RENDER_VIEWPORT;
    viewport_options.viewport_x = 0.0;
    viewport_options.viewport_y = 0.0;
    viewport_options.viewport_width = 16.0;
    viewport_options.viewport_height = 16.0;
    mw_image_t clipped = {0};
    status = mw_render_rgba(scene, &viewport_options, &clipped);
    CHECK(status == MW_OK && clipped.data != NULL, "viewport rgba render");
    CHECK(clipped.width <= 16 && clipped.height <= 16, "viewport dimensions");
    mw_buf_free(clipped.data, clipped.len);

    mw_draw_options_t draw_options;
    mw_draw_options_init(&draw_options);
    draw_options.px_per_em = 32.0;
    draw_options.rgba_color = 0x000000FFu;
    size_t commands_len = 0;
    uint8_t *commands_json = NULL;
    status = mw_scene_to_commands(scene, &draw_options, &commands_json, &commands_len);
    CHECK(status == MW_OK && commands_json != NULL, "draw commands");
    CHECK(memmem(commands_json, commands_len, "\"schema_version\":\"draw-commands/1\"",
                 strlen("\"schema_version\":\"draw-commands/1\"")) != NULL,
          "commands schema version");
    CHECK(memmem(commands_json, commands_len, "\"units\":\"px\"", strlen("\"units\":\"px\"")) != NULL,
          "commands units");
    CHECK(memmem(commands_json, commands_len, "\"paint\":\"resolved\"",
                 strlen("\"paint\":\"resolved\"")) != NULL,
          "commands paint");
    CHECK(memmem(commands_json, commands_len, "\"px_per_em\":32", strlen("\"px_per_em\":32")) != NULL,
          "commands px_per_em");
    CHECK(memmem(commands_json, commands_len, "\"ascent\"", strlen("\"ascent\"")) != NULL,
          "commands ascent");
    mw_buf_free(commands_json, commands_len);

    mw_buffer_t mathml = {0};
    mw_buffer_t mathml_warnings = {0};
    const char *tex_formula = "\\frac{a+b}{c}";
    status = mw_engine_render_mathml(
        engine,
        &display,
        (const uint8_t *)tex_formula,
        strlen(tex_formula),
        &mathml,
        &mathml_warnings);
    CHECK(status == MW_OK && mathml.data != NULL && mathml.len > 0, "mathml render");
    CHECK(buffer_contains(&mathml, "<math"), "mathml root");
    CHECK(mathml_warnings.data != NULL && mathml_warnings.len >= 2 && mathml_warnings.data[0] == '[',
          "mathml warnings json");
    mw_buf_free(mathml.data, mathml.len);
    mw_buf_free(mathml_warnings.data, mathml_warnings.len);

    mw_buffer_t warnings = {0};
    status = mw_scene_warnings_json(scene, &warnings);
    CHECK(status == MW_OK && warnings.data != NULL, "scene warnings json");
    CHECK(warnings.len >= 2 && warnings.data[0] == '[', "scene warnings json array");
    mw_buf_free(warnings.data, warnings.len);

    mw_trace_filter_t trace_filter;
    mw_trace_filter_init(&trace_filter);
    mw_buffer_t trace = {0};
    status = mw_scene_trace_json(scene, &trace_filter, &trace);
    CHECK(status == MW_OK && trace.data != NULL && trace.len > 0, "trace json");
    CHECK(buffer_contains(&trace, "\"schema_version\":\"trace/1\""), "trace schema");
    CHECK(buffer_contains(&trace, "\"units\":\"em\""), "trace units");
    mw_buf_free(trace.data, trace.len);

    uint32_t hit_block = 0;
    int64_t hit_start = -2;
    int64_t hit_end = -2;
    status = mw_scene_hit_test(scene, 0.1, 0.2, &hit_block, &hit_start, &hit_end);
    CHECK(status == MW_OK && hit_block != UINT32_MAX, "scene hit test");
    uint8_t *rects_json = NULL;
    size_t rects_len = 0;
    status = mw_scene_selection_rects(scene, 0, 1, &rects_json, &rects_len);
    CHECK(status == MW_OK && rects_json != NULL && rects_len >= 2 && rects_json[0] == '[',
          "selection rects json");
    mw_buf_free(rects_json, rects_len);

    uint8_t *json = NULL;
    size_t json_len = 0;
    status = mw_scene_serialize(scene, 1, &json, &json_len);
    CHECK(status == MW_OK && json != NULL && json_len > 0, "scene json serialize");
    uint8_t *json_copy = (uint8_t *)malloc(json_len);
    CHECK(json_copy != NULL, "json copy allocation");
    memcpy(json_copy, json, json_len);
    mw_buf_free(json, json_len);
    mw_scene_t *decoded = NULL;
    status = mw_scene_deserialize(engine, json_copy, json_len, &decoded);
    CHECK(status == MW_OK && decoded != NULL, "scene deserialize");
    free(json_copy);
    double decoded_width = 0.0;
    double decoded_ascent = 0.0;
    double decoded_descent = 0.0;
    CHECK(mw_scene_metrics(decoded, &decoded_width, &decoded_ascent, &decoded_descent) == MW_OK,
          "decoded metrics");
    CHECK(fabs(decoded_width - width) < 1e-9, "decoded width matches");
    mw_scene_destroy(decoded);

    mw_scene_t *bad_scene = NULL;
    status = layout_tex(engine, "\\unknowncommand{x}", NULL, &bad_scene);
    CHECK(status == MW_ERR_UNSUPPORTED, "unknown command status");
    info = mw_last_error_info();
    CHECK(info != NULL && info->status == MW_ERR_UNSUPPORTED, "unsupported info status");
    CHECK(info->kind != NULL && strcmp(info->kind, "unsupported") == 0, "unsupported kind");
    CHECK(info->code != NULL && strcmp(info->code, "unsupported") == 0, "unsupported code");
    CHECK(info->stage != NULL && strcmp(info->stage, "input") == 0, "unsupported stage");
    CHECK(info->format != NULL && strcmp(info->format, "tex") == 0, "unsupported format");
    CHECK(info->details_json != NULL &&
              strstr(info->details_json, "\"command\":\"unknowncommand\"") != NULL,
          "unsupported command details");
    status = layout_tex(engine, "\\frac{a", NULL, &bad_scene);
    CHECK(status == MW_ERR_PARSE, "parse error status");
    info = mw_last_error_info();
    CHECK(info != NULL && info->status == MW_ERR_PARSE, "parse info status");
    CHECK(info->kind != NULL && strcmp(info->kind, "parse") == 0, "parse kind");
    CHECK(info->line == 1 && info->column >= 1, "parse line and column");
    CHECK(info->span_start >= 0, "parse span");
    status = layout_input(engine, "tex", NULL, 1, NULL, &bad_scene);
    CHECK(status == MW_ERR_INVALID_ARGUMENT, "null input argument status");
    status = layout_tex(engine, "x", NULL, NULL);
    CHECK(status == MW_ERR_INVALID_ARGUMENT, "null out status");

    mw_request_options_t ast_request = request_options("ast-json", 0);
    uint8_t *frontend_json = NULL;
    size_t frontend_len = 0;
    status = mw_engine_parse_json(
        engine,
        &ast_request,
        (const uint8_t *)"{}",
        2,
        &frontend_json,
        &frontend_len);
    CHECK(status == MW_ERR_FRONTEND, "frontend status");
    info = mw_last_error_info();
    CHECK(info != NULL && info->status == MW_ERR_FRONTEND, "frontend info status");
    CHECK(info->code != NULL && strcmp(info->code, "ast_json_schema") == 0, "frontend code");
    CHECK(info->format != NULL && strcmp(info->format, "ast-json") == 0, "frontend format");
    CHECK(info->path != NULL && strcmp(info->path, "/input_schema") == 0, "frontend path");
    CHECK(info->span_start == -1 && info->span_end == -1, "frontend absent span");

    mw_engine_options_t bad_options;
    mw_engine_options_init(&bad_options);
    bad_options.abi_version = 99;
    mw_engine_t *bad_engine = (mw_engine_t *)1;
    CHECK(mw_engine_create(&bad_options, &bad_engine) == MW_ERR_INVALID_ARGUMENT, "bad abi rejected");
    CHECK(bad_engine == NULL, "bad abi clears out handle");

    uint8_t *capabilities = NULL;
    size_t capabilities_len = 0;
    status = mw_engine_capabilities_json(engine, &capabilities, &capabilities_len);
    CHECK(status == MW_OK && capabilities != NULL, "capabilities json");
    CHECK(memmem(capabilities, capabilities_len, "\"schema_version\":\"capabilities/1\"",
                 strlen("\"schema_version\":\"capabilities/1\"")) != NULL,
          "capabilities schema");
    CHECK(memmem(capabilities, capabilities_len, "\"host\":\"c-abi\"", strlen("\"host\":\"c-abi\"")) != NULL,
          "capabilities host");
    CHECK(memmem(capabilities, capabilities_len, "\"mathml\"", strlen("\"mathml\"")) != NULL,
          "capabilities mathml");
    CHECK(memmem(capabilities, capabilities_len, "\"limits_profiles\"",
                 strlen("\"limits_profiles\"")) != NULL,
          "capabilities limits profiles");
    mw_buf_free(capabilities, capabilities_len);

    const char *omml_formula =
        "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:r><m:t>x</m:t></m:r></m:oMath>";
    mw_request_options_t omml_request = request_options("omml", 0);
    uint8_t *omml_json = NULL;
    size_t omml_len = 0;
    status = mw_engine_parse_json(
        engine,
        &omml_request,
        (const uint8_t *)omml_formula,
        strlen(omml_formula),
        &omml_json,
        &omml_len);
    CHECK(status == MW_OK && omml_json != NULL, "omml parse json");
    mw_buf_free(omml_json, omml_len);

    mw_limits_t limits;
    mw_limits_init(&limits);
    CHECK(mw_engine_get_limits(engine, &limits) == MW_OK, "get limits");
    CHECK(limits.max_cache_entries == 32, "cache limit from configured limits");
    mw_limits_t defaults;
    mw_limits_init(&defaults);
    CHECK(mw_engine_default_limits(&defaults) == MW_OK, "default limits");
    CHECK(defaults.max_input_bytes > 4, "default input limit");
    CHECK(mw_engine_set_limits_profile(engine, "untrusted") == MW_OK, "set untrusted profile");
    mw_limits_t untrusted;
    mw_limits_init(&untrusted);
    CHECK(mw_engine_get_limits(engine, &untrusted) == MW_OK, "get untrusted limits");
    CHECK(untrusted.max_output_bytes == 1024 * 1024, "untrusted profile output limit");
    CHECK(mw_engine_set_limits_profile(engine, "unknown") == MW_ERR_INVALID_ARGUMENT,
          "unknown profile rejected");
    CHECK(mw_engine_reset_limits(engine) == MW_OK, "reset limits");
    mw_limits_t after_reset;
    mw_limits_init(&after_reset);
    CHECK(mw_engine_get_limits(engine, &after_reset) == MW_OK, "get limits after reset");
    CHECK(after_reset.max_cache_entries == defaults.max_cache_entries, "reset restored defaults");
    CHECK(mw_engine_clear_cache(engine) == MW_OK, "clear cache");

    mw_limits_t tight = defaults;
    tight.max_input_bytes = 4;
    CHECK(mw_engine_set_limits(engine, &tight) == MW_OK, "set input limit");
    const char *too_long = "x+y+z";
    mw_request_options_t parse_request = request_options("tex", 0);
    uint8_t *limit_json = NULL;
    size_t limit_len = 0;
    status = mw_engine_parse_json(
        engine,
        &parse_request,
        (const uint8_t *)too_long,
        strlen(too_long),
        &limit_json,
        &limit_len);
    CHECK(status == MW_ERR_RESOURCE_LIMIT, "input limit status");
    CHECK(limit_json == NULL, "limit failure leaves output null");
    info = mw_last_error_info();
    CHECK(info != NULL && info->details_json != NULL, "limit details present");
    CHECK(strstr(info->details_json, "\"limit_name\":\"input_bytes\"") != NULL,
          "limit name");
    CHECK(strstr(info->details_json, "\"limit\":4") != NULL, "limit value");
    CHECK(strstr(info->details_json, "\"actual\":") != NULL, "limit actual");
    CHECK(mw_engine_set_limits(engine, &defaults) == MW_OK, "restore limits");

    mw_limits_t raster_tight = defaults;
    raster_tight.max_pixels = 1;
    CHECK(mw_engine_set_limits(engine, &raster_tight) == MW_OK, "set raster limit");
    mw_scene_t *limited_scene = NULL;
    status = layout_tex(engine, tex_formula, NULL, &limited_scene);
    CHECK(status == MW_OK && limited_scene != NULL, "layout under raster limit");
    mw_image_t limited_image = {0};
    status = mw_render_rgba(limited_scene, &render_options, &limited_image);
    CHECK(status == MW_ERR_RESOURCE_LIMIT, "raster limit status");
    CHECK(limited_image.data == NULL, "raster limit leaves image data null");
    status = mw_render_rgba(scene, &render_options, &limited_image);
    CHECK(status == MW_OK && limited_image.data != NULL, "scene snapshot keeps previous limits");
    mw_buf_free(limited_image.data, limited_image.len);
    mw_scene_destroy(limited_scene);
    CHECK(mw_engine_set_limits(engine, &defaults) == MW_OK, "restore limits after raster");

    mw_scene_destroy(scene);
    mw_engine_destroy(engine);
    free(math_data);
    free(text_data);
    printf("ffi-smoke: ok\n");
    return 0;
}
