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

int main(int argc, char **argv) {
    const char *font_path = argc > 1 ? argv[1] : "fonts/latinmodern-math.otf";
    CHECK(mw_abi_version() == MW_ABI_VERSION, "abi version");
    CHECK(mw_version_string() != NULL, "version string");

    size_t font_len = 0;
    uint8_t *font_data = read_file(font_path, &font_len);
    CHECK(font_data != NULL, "font file readable");

    mw_engine_options_t engine_options = {0};
    engine_options.struct_size = sizeof(engine_options);
    engine_options.abi_version = MW_ABI_VERSION;
    engine_options.max_cache_entries = 32;
    mw_engine_t *engine = mw_engine_create(&engine_options);
    CHECK(engine != NULL, "engine created");

    uint32_t font_id = 0;
    mw_status status = mw_engine_register_font(engine, "lm-math", font_data, font_len, &font_id);
    CHECK(status == MW_OK, "font registered");
    CHECK(mw_engine_set_default_math_font(engine, font_id) == MW_OK, "default font set");

    mw_layout_options_t layout_options = {0};
    layout_options.struct_size = sizeof(layout_options);
    layout_options.flags = MW_LAYOUT_DISPLAY;
    mw_scene_t *scene = NULL;
    const char *preamble = "\\newcommand{\\R}{\\mathbb{R}}";
    CHECK(mw_engine_set_preamble(engine, preamble, strlen(preamble)) == MW_OK, "preamble set");
    mw_scene_t *macro_scene = NULL;
    CHECK(mw_engine_layout(engine, "\\R", NULL, &macro_scene) == MW_OK && macro_scene != NULL,
          "preamble macro layout");
    mw_scene_destroy(macro_scene);
    const char *invalid_preamble = "\\newcommand{\\a}{x}\\newcommand{\\a}{y}";
    CHECK(mw_engine_set_preamble(engine, invalid_preamble, strlen(invalid_preamble)) != MW_OK,
          "invalid preamble rejected");
    const mw_error_info_t *preamble_info = mw_last_error_info();
    CHECK(preamble_info != NULL && preamble_info->status != MW_OK, "preamble info status");
    CHECK(preamble_info->stage != NULL && strcmp(preamble_info->stage, "input") == 0,
          "preamble info stage");
    CHECK(preamble_info->format != NULL && strcmp(preamble_info->format, "tex") == 0,
          "preamble info format");
    CHECK(mw_engine_layout(engine, "\\R", NULL, &macro_scene) == MW_OK && macro_scene != NULL,
          "failed preamble install preserves previous preamble");
    mw_scene_destroy(macro_scene);
    CHECK(mw_engine_set_preamble(engine, NULL, 0) == MW_OK, "null zero-length preamble clears");
    CHECK(mw_engine_layout(engine, "\\R", NULL, &macro_scene) == MW_ERR_UNSUPPORTED,
          "cleared preamble removes macro");
    CHECK(mw_engine_set_preamble(engine, NULL, 1) == MW_ERR_INVALID_ARGUMENT,
          "null non-zero preamble rejected");
    const unsigned char bad_utf8[] = {0xFF};
    CHECK(mw_engine_set_preamble(engine, (const char *)bad_utf8, 1) == MW_ERR_INVALID_ARGUMENT,
          "invalid utf8 preamble rejected");
    status = mw_engine_layout(engine, "\\frac{a+b}{c}", &layout_options, &scene);
    CHECK(status == MW_OK, "layout ok");
    CHECK(scene != NULL, "scene handle non-null");

    double width = 0.0;
    double ascent = 0.0;
    double descent = 0.0;
    CHECK(mw_scene_metrics(scene, &width, &ascent, &descent) == MW_OK, "metrics ok");
    CHECK(width > 1.0 && ascent > 0.5 && descent > 0.2, "metrics positive");
    size_t item_count = 0;
    CHECK(mw_scene_item_count(scene, &item_count) == MW_OK, "item count ok");
    CHECK(item_count >= 3, "item count plausible");

    mw_render_options_t render_options = {0};
    render_options.struct_size = sizeof(render_options);
    render_options.px_per_em = 32.0;
    render_options.rgba_color = 0x000000FFu;

    char *svg = NULL;
    status = mw_render_svg(scene, &render_options, &svg);
    CHECK(status == MW_OK, "svg render ok");
    CHECK(svg != NULL, "svg non-null");
    CHECK(strstr(svg, "<svg") != NULL, "svg root element");
    CHECK(strstr(svg, "<path") != NULL, "svg path element");
    CHECK(strstr(svg, "<rect") != NULL, "svg rule element");
    mw_buf_free((uint8_t *)svg, strlen(svg) + 1);

    uint8_t *rgba = NULL;
    uint32_t pixel_width = 0;
    uint32_t pixel_height = 0;
    status = mw_render_rgba(scene, &render_options, &rgba, &pixel_width, &pixel_height);
    CHECK(status == MW_OK, "rgba render ok");
    CHECK(rgba != NULL && pixel_width > 10 && pixel_height > 10, "rgba dimensions");
    int painted = 0;
    size_t pixels = (size_t)pixel_width * (size_t)pixel_height;
    for (size_t i = 0; i < pixels; i++) {
        if (rgba[i * 4 + 3] > 0) {
            painted = 1;
            break;
        }
    }
    CHECK(painted, "rgba has painted pixels");
    mw_buf_free(rgba, pixels * 4);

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

    uint8_t *postcard = NULL;
    size_t postcard_len = 0;
    status = mw_scene_serialize(decoded, 0, &postcard, &postcard_len);
    CHECK(status == MW_OK && postcard != NULL && postcard_len > 8, "scene postcard serialize");
    CHECK(postcard[0] == 'M' && postcard[1] == 'W' && postcard[2] == 'S' && postcard[3] == 'C',
          "postcard magic");
    mw_scene_t *decoded_binary = NULL;
    status = mw_scene_deserialize(engine, postcard, postcard_len, &decoded_binary);
    CHECK(status == MW_OK && decoded_binary != NULL, "postcard deserialize");
    mw_buf_free(postcard, postcard_len);

    uint8_t *commands = NULL;
    size_t commands_len = 0;
    status = mw_scene_to_commands(scene, &render_options, &commands, &commands_len);
    CHECK(status == MW_OK && commands != NULL && commands_len > 0, "draw commands");
    CHECK(memmem(commands, commands_len, "\"items\"", strlen("\"items\"")) != NULL, "commands contain items");
    mw_buf_free(commands, commands_len);

    mw_scene_t *bad_scene = NULL;
    status = mw_engine_layout(engine, "\\unknowncommand{x}", NULL, &bad_scene);
    CHECK(status == MW_ERR_UNSUPPORTED, "unknown command status");
    CHECK(strstr(mw_last_error(), "unsupported command") != NULL, "last error prefix");
    const mw_error_info_t *error_info = mw_last_error_info();
    CHECK(error_info != NULL, "last error info");
    CHECK(error_info->status == MW_ERR_UNSUPPORTED, "unsupported info status");
    CHECK(error_info->kind != NULL && strcmp(error_info->kind, "unsupported") == 0, "unsupported kind");
    CHECK(error_info->code != NULL && strcmp(error_info->code, "unsupported") == 0, "unsupported code");
    CHECK(error_info->stage != NULL && strcmp(error_info->stage, "input") == 0, "unsupported stage");
    CHECK(error_info->format != NULL && strcmp(error_info->format, "tex") == 0, "unsupported format");
    CHECK(error_info->span_start >= 0 && error_info->span_end >= error_info->span_start, "unsupported span");
    CHECK(error_info->details_json != NULL && strstr(error_info->details_json, "unknowncommand") != NULL,
          "unsupported details");
    status = mw_engine_layout(engine, "\\frac{a", NULL, &bad_scene);
    CHECK(status == MW_ERR_PARSE, "parse error status");
    CHECK(strstr(mw_last_error(), "parse error") != NULL, "parse error message");
    error_info = mw_last_error_info();
    CHECK(error_info != NULL && error_info->status == MW_ERR_PARSE, "parse info status");
    CHECK(error_info->kind != NULL && strcmp(error_info->kind, "parse") == 0, "parse kind");
    CHECK(error_info->stage != NULL && strcmp(error_info->stage, "input") == 0, "parse stage");
    CHECK(error_info->format != NULL && strcmp(error_info->format, "tex") == 0, "parse format");
    CHECK(error_info->span_start >= 0, "parse span");
    status = mw_engine_layout(engine, NULL, NULL, &bad_scene);
    CHECK(status == MW_ERR_INVALID_ARGUMENT, "null argument status");
    error_info = mw_last_error_info();
    CHECK(error_info != NULL && error_info->kind != NULL && strcmp(error_info->kind, "invalid_argument") == 0,
          "invalid argument kind");
    CHECK(error_info->stage != NULL && strcmp(error_info->stage, "host") == 0, "invalid argument stage");
    status = mw_engine_layout(engine, "x", NULL, NULL);
    CHECK(status == MW_ERR_INVALID_ARGUMENT, "null out status");

    uint8_t *frontend_json = NULL;
    size_t frontend_len = 0;
    status = mw_engine_parse_json(engine, "ast-json", (const uint8_t *)"{}", 2,
                                  &frontend_json, &frontend_len);
    CHECK(status == MW_ERR_FRONTEND, "frontend status");
    error_info = mw_last_error_info();
    CHECK(error_info != NULL && error_info->status == MW_ERR_FRONTEND, "frontend info status");
    CHECK(error_info->kind != NULL && strcmp(error_info->kind, "frontend") == 0, "frontend kind");
    CHECK(error_info->code != NULL && strcmp(error_info->code, "ast_json_schema") == 0, "frontend code");
    CHECK(error_info->format != NULL && strcmp(error_info->format, "ast-json") == 0, "frontend format");
    CHECK(error_info->path != NULL && strcmp(error_info->path, "/input_schema") == 0, "frontend path");
    CHECK(error_info->span_start == -1 && error_info->span_end == -1, "frontend absent span");

    mw_engine_options_t bad_options = {0};
    bad_options.struct_size = sizeof(bad_options);
    bad_options.abi_version = 99;
    CHECK(mw_engine_create(&bad_options) == NULL, "bad abi rejected");
    CHECK(strstr(mw_last_error(), "invalid argument") != NULL, "bad abi message");

    uint8_t *capabilities = NULL;
    size_t capabilities_len = 0;
    status = mw_engine_capabilities_json(engine, &capabilities, &capabilities_len);
    CHECK(status == MW_OK && capabilities != NULL, "capabilities json");
    CHECK(memmem(capabilities, capabilities_len, "\"schema_version\":\"capabilities/1\"", strlen("\"schema_version\":\"capabilities/1\"")) != NULL,
          "capabilities schema");
    CHECK(memmem(capabilities, capabilities_len, "\"host\":\"c-abi\"", strlen("\"host\":\"c-abi\"")) != NULL,
          "capabilities host");
    CHECK(memmem(capabilities, capabilities_len, "\"format\":\"omml\"", strlen("\"format\":\"omml\"")) != NULL,
          "capabilities omml input");
    CHECK(memmem(capabilities, capabilities_len, "\"serialized_access\":true", strlen("\"serialized_access\":true")) != NULL,
          "capabilities thread model");
    mw_buf_free(capabilities, capabilities_len);

    const char *tex_formula = "\\frac{a+b}{c}";
    uint8_t *parsed_json = NULL;
    size_t parsed_len = 0;
    status = mw_engine_parse_json(engine, "tex", (const uint8_t *)tex_formula,
                                  strlen(tex_formula), &parsed_json, &parsed_len);
    CHECK(status == MW_OK && parsed_json != NULL, "parse json");
    CHECK(memmem(parsed_json, parsed_len, "\"format\":\"tex\"", strlen("\"format\":\"tex\"")) != NULL, "parse format");
    mw_buf_free(parsed_json, parsed_len);

    const char *omml_formula =
        "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:r><m:t>x</m:t></m:r></m:oMath>";
    uint8_t *omml_json = NULL;
    size_t omml_len = 0;
    status = mw_engine_parse_json(engine, "omml", (const uint8_t *)omml_formula,
                                  strlen(omml_formula), &omml_json, &omml_len);
    CHECK(status == MW_OK && omml_json != NULL, "omml parse json");
    CHECK(memmem(omml_json, omml_len, "\"format\":\"omml\"", strlen("\"format\":\"omml\"")) != NULL,
          "omml parse format");
    mw_buf_free(omml_json, omml_len);

    uint8_t *measured_json = NULL;
    size_t measured_len = 0;
    status = mw_engine_measure_json(engine, "tex", (const uint8_t *)"x^2", 3, 0,
                                    &measured_json, &measured_len);
    CHECK(status == MW_OK && measured_json != NULL, "measure json");
    CHECK(memmem(measured_json, measured_len, "\"width\"", strlen("\"width\"")) != NULL, "measure width");
    mw_buf_free(measured_json, measured_len);

    uint8_t *valid_json = NULL;
    size_t valid_len = 0;
    status = mw_engine_validate_json(engine, "tex", (const uint8_t *)"x+1", 3,
                                     &valid_json, &valid_len);
    CHECK(status == MW_OK && valid_json != NULL, "validate valid json");
    CHECK(memmem(valid_json, valid_len, "\"valid\":true", strlen("\"valid\":true")) != NULL, "validate true");
    mw_buf_free(valid_json, valid_len);

    uint8_t *invalid_json = NULL;
    size_t invalid_len = 0;
    status = mw_engine_validate_json(engine, "tex", (const uint8_t *)"\\frac{", 6,
                                     &invalid_json, &invalid_len);
    CHECK(status == MW_OK && invalid_json != NULL, "validate invalid json");
    CHECK(memmem(invalid_json, invalid_len, "\"valid\":false", strlen("\"valid\":false")) != NULL, "validate false");
    mw_buf_free(invalid_json, invalid_len);

    uint8_t *inspected_json = NULL;
    size_t inspected_len = 0;
    status = mw_engine_inspect_json(engine, "tex", (const uint8_t *)"x^2", 3, 0,
                                    &inspected_json, &inspected_len);
    CHECK(status == MW_OK && inspected_json != NULL, "inspect json");
    CHECK(memmem(inspected_json, inspected_len, "\"font_metrics\"", strlen("\"font_metrics\"")) != NULL,
          "inspect font metrics");
    mw_buf_free(inspected_json, inspected_len);

    mw_limits_t limits = {0};
    limits.struct_size = sizeof(limits);
    CHECK(mw_engine_get_limits(engine, &limits) == MW_OK, "get limits");
    CHECK(limits.max_cache_entries == 32, "cache limit from engine options");
    CHECK(limits.max_input_bytes > 4, "default input limit");
    CHECK(mw_engine_clear_cache(engine) == MW_OK, "clear cache");

    mw_limits_t tight = limits;
    tight.max_input_bytes = 4;
    CHECK(mw_engine_set_limits(engine, &tight) == MW_OK, "set limits");
    const char *too_long = "x+y+z";
    uint8_t *limit_json = NULL;
    size_t limit_len = 0;
    status = mw_engine_parse_json(engine, "tex", (const uint8_t *)too_long,
                                  strlen(too_long), &limit_json, &limit_len);
    CHECK(status == MW_ERR_RESOURCE_LIMIT, "input limit status");
    CHECK(limit_json == NULL, "limit failure leaves output null");
    CHECK(mw_engine_set_limits(engine, &limits) == MW_OK, "restore limits");

    mw_limits_t output_tight = limits;
    output_tight.max_output_bytes = 8;
    CHECK(mw_engine_set_limits(engine, &output_tight) == MW_OK, "set output limit");
    uint8_t *small_json = NULL;
    size_t small_len = 0;
    status = mw_engine_capabilities_json(engine, &small_json, &small_len);
    CHECK(status == MW_ERR_RESOURCE_LIMIT, "output limit status");
    CHECK(small_json == NULL, "output limit leaves pointer null");
    CHECK(mw_engine_set_limits(engine, &limits) == MW_OK, "restore limits after output");

    mw_limits_t raster_tight = limits;
    raster_tight.max_pixels = 1;
    CHECK(mw_engine_set_limits(engine, &raster_tight) == MW_OK, "set raster limit");
    mw_scene_t *limited_scene = NULL;
    status = mw_engine_layout(engine, tex_formula, NULL, &limited_scene);
    CHECK(status == MW_OK && limited_scene != NULL, "layout under raster limit");
    mw_render_options_t render_opts = {0};
    render_opts.struct_size = sizeof(render_opts);
    render_opts.px_per_em = 24.0;
    render_opts.rgba_color = 0x000000FFu;
    uint8_t *limited_bytes = NULL;
    uint32_t limited_width = 0;
    uint32_t limited_height = 0;
    status = mw_render_rgba(
        limited_scene, &render_opts, &limited_bytes, &limited_width, &limited_height);
    CHECK(status == MW_ERR_RESOURCE_LIMIT, "raster limit status");
    CHECK(limited_bytes == NULL, "raster limit leaves pointer null");
    status = mw_render_rgba(scene, &render_opts, &limited_bytes, &limited_width, &limited_height);
    CHECK(status == MW_OK && limited_bytes != NULL, "scene snapshot keeps previous limits");
    mw_buf_free(limited_bytes, (size_t)limited_width * (size_t)limited_height * 4);
    mw_scene_destroy(limited_scene);
    CHECK(mw_engine_set_limits(engine, &limits) == MW_OK, "restore limits after raster");

    mw_scene_destroy(decoded_binary);
    mw_scene_destroy(decoded);
    mw_scene_destroy(scene);
    mw_engine_destroy(engine);
    free(font_data);
    printf("ffi-smoke: ok\n");
    return 0;
}
