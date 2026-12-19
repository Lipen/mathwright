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
    CHECK(memmem(commands, commands_len, "\"items\"", 7) != NULL, "commands contain items");
    mw_buf_free(commands, commands_len);

    mw_scene_t *bad_scene = NULL;
    status = mw_engine_layout(engine, "\\unknowncommand{x}", NULL, &bad_scene);
    CHECK(status == MW_ERR_UNSUPPORTED, "unknown command status");
    CHECK(strstr(mw_last_error(), "unsupported command") != NULL, "last error prefix");
    status = mw_engine_layout(engine, "\\frac{a", NULL, &bad_scene);
    CHECK(status == MW_ERR_PARSE, "parse error status");
    CHECK(strstr(mw_last_error(), "parse error") != NULL, "parse error message");
    status = mw_engine_layout(engine, NULL, NULL, &bad_scene);
    CHECK(status == MW_ERR_INVALID_ARGUMENT, "null argument status");
    status = mw_engine_layout(engine, "x", NULL, NULL);
    CHECK(status == MW_ERR_INVALID_ARGUMENT, "null out status");

    mw_engine_options_t bad_options = {0};
    bad_options.struct_size = sizeof(bad_options);
    bad_options.abi_version = 99;
    CHECK(mw_engine_create(&bad_options) == NULL, "bad abi rejected");
    CHECK(strstr(mw_last_error(), "invalid argument") != NULL, "bad abi message");

    mw_scene_destroy(decoded_binary);
    mw_scene_destroy(decoded);
    mw_scene_destroy(scene);
    mw_engine_destroy(engine);
    free(font_data);
    printf("ffi-smoke: ok\n");
    return 0;
}
