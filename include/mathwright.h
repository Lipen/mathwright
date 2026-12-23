#ifndef MATHWRIGHT_H
#define MATHWRIGHT_H

#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * C ABI version.
 */
#define MW_ABI_VERSION 1

/**
 * Layout flag enabling display style.
 */
#define MW_LAYOUT_DISPLAY 1

/**
 * Engine option selecting the first registered math and text fonts as defaults.
 */
#define MW_ENGINE_AUTO_DEFAULT_FONTS 1

/**
 * Render option enabling the viewport clip rectangle.
 */
#define MW_RENDER_VIEWPORT 1

/**
 * Straight RGBA8 pixel format.
 */
#define MW_PIXEL_FORMAT_RGBA8 1

/**
 * sRGB color space.
 */
#define MW_COLOR_SPACE_SRGB 1

/**
 * Operation status codes.
 */
typedef enum mw_status {
  /**
   * Success.
   */
  MW_OK = 0,
  /**
   * Invalid pointer or option value.
   */
  MW_ERR_INVALID_ARGUMENT = 1,
  /**
   * TeX syntax error.
   */
  MW_ERR_PARSE = 2,
  /**
   * Unsupported TeX command or environment.
   */
  MW_ERR_UNSUPPORTED = 3,
  /**
   * Missing math glyph in the registered font.
   */
  MW_ERR_MISSING_GLYPH = 4,
  /**
   * Font registration or table error.
   */
  MW_ERR_FONT = 5,
  /**
   * Resource limit exceeded.
   */
  MW_ERR_RESOURCE_LIMIT = 6,
  /**
   * Scene serialization or validation error.
   */
  MW_ERR_SCENE = 7,
  /**
   * Rendering error.
   */
  MW_ERR_RENDER = 8,
  /**
   * Internal error or caught panic.
   */
  MW_ERR_INTERNAL = 9,
  /**
   * Math IR validation or conversion error.
   */
  MW_ERR_IR = 10,
  /**
   * Input frontend format or schema error.
   */
  MW_ERR_FRONTEND = 11,
  /**
   * Background operation cancelled by the host.
   */
  MW_ERR_CANCELLED = 12,
  /**
   * Host filesystem or environment error.
   */
  MW_ERR_IO = 13,
} mw_status;

/**
 * Opaque engine handle.
 */
typedef struct mw_engine_t mw_engine_t;

/**
 * Opaque layout scene handle.
 */
typedef struct mw_scene_t mw_scene_t;

/**
 * Engine options struct, append-only with `struct_size`.
 */
typedef struct mw_engine_options_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Expected ABI version, zero accepts the current version.
   */
  uint32_t abi_version;
  /**
   * Maximum cache entries, zero uses the default.
   */
  uint32_t max_cache_entries;
  /**
   * Engine flags (`MW_ENGINE_AUTO_DEFAULT_FONTS`).
   */
  uint32_t flags;
} mw_engine_options_t;

/**
 * Resource limits snapshot, append-only with `struct_size`.
 */
typedef struct mw_limits_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Maximum input source length in bytes.
   */
  uint64_t max_input_bytes;
  /**
   * Maximum number of items in a Scene.
   */
  uint64_t max_scene_items;
  /**
   * Maximum parser recursion depth.
   */
  uint64_t max_recursion_depth;
  /**
   * Maximum Math IR tree depth.
   */
  uint64_t max_depth;
  /**
   * Maximum Math IR node count.
   */
  uint64_t max_nodes;
  /**
   * Maximum source-map entries.
   */
  uint64_t max_source_map_entries;
  /**
   * Maximum number of registered fonts.
   */
  uint64_t max_fonts;
  /**
   * Maximum total registered font bytes.
   */
  uint64_t max_font_bytes;
  /**
   * Maximum grid or matrix rows.
   */
  uint64_t max_grid_rows;
  /**
   * Maximum grid or matrix columns.
   */
  uint64_t max_grid_columns;
  /**
   * Maximum output bytes for serialized artifacts.
   */
  uint64_t max_output_bytes;
  /**
   * Maximum number of glyph extender copies in an assembly.
   */
  uint64_t max_assembly_extenders;
  /**
   * Maximum raster dimension in pixels.
   */
  uint64_t max_dimension_px;
  /**
   * Maximum raster pixel count.
   */
  uint64_t max_pixels;
  /**
   * Maximum font size in pixels.
   */
  uint64_t max_font_size_px;
  /**
   * Maximum layout cache entries kept by an engine.
   */
  uint64_t max_cache_entries;
} mw_limits_t;

/**
 * Layout options struct, append-only with `struct_size`.
 */
typedef struct mw_layout_options_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Layout flags (`MW_LAYOUT_DISPLAY`).
   */
  uint32_t flags;
} mw_layout_options_t;

/**
 * Owned byte buffer returned by C ABI calls.
 */
typedef struct mw_buffer_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Owned bytes freed with `mw_buf_free(data, len)`.
   */
  uint8_t *data;
  /**
   * Number of bytes in `data`.
   */
  size_t len;
} mw_buffer_t;

/**
 * Render options struct, append-only with `struct_size`.
 */
typedef struct mw_render_options_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Scale in device pixels per em.
   */
  double px_per_em;
  /**
   * Default color as `0xRRGGBBAA`.
   */
  uint32_t rgba_color;
  /**
   * Render flags (`MW_RENDER_VIEWPORT`).
   */
  uint32_t flags;
  /**
   * Viewport left edge in pixels.
   */
  double viewport_x;
  /**
   * Viewport top edge in pixels, measured from the scene top.
   */
  double viewport_y;
  /**
   * Viewport width in pixels.
   */
  double viewport_width;
  /**
   * Viewport height in pixels.
   */
  double viewport_height;
} mw_render_options_t;

/**
 * Owned straight RGBA8 image returned by C ABI calls.
 */
typedef struct mw_image_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Owned bytes freed with `mw_buf_free(data, len)`.
   */
  uint8_t *data;
  /**
   * Number of bytes in `data`.
   */
  size_t len;
  /**
   * Image width in pixels.
   */
  uint32_t width;
  /**
   * Image height in pixels.
   */
  uint32_t height;
  /**
   * Bytes per row.
   */
  uint32_t row_stride;
  /**
   * Pixel format, currently `MW_PIXEL_FORMAT_RGBA8`.
   */
  uint32_t pixel_format;
  /**
   * Color space, currently `MW_COLOR_SPACE_SRGB`.
   */
  uint32_t color_space;
  /**
   * Non-zero for premultiplied alpha.
   */
  uint32_t premultiplied;
} mw_image_t;

/**
 * Structured error snapshot returned by [`mw_last_error_info`].
 */
typedef struct mw_error_info_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Numeric status code.
   */
  enum mw_status status;
  /**
   * Stable specific machine-readable error code.
   */
  const char *code;
  /**
   * Coarse error category.
   */
  const char *kind;
  /**
   * Processing stage.
   */
  const char *stage;
  /**
   * Full human-readable error message.
   */
  const char *message;
  /**
   * Input format identifier, or NULL.
   */
  const char *format;
  /**
   * Structured path or JSON pointer, or NULL.
   */
  const char *path;
  /**
   * Serialized JSON details, or NULL.
   */
  const char *details_json;
  /**
   * Source span start in bytes, or -1.
   */
  int64_t span_start;
  /**
   * Source span end in bytes, or -1.
   */
  int64_t span_end;
  /**
   * One-based source line, or 0 when absent.
   */
  uint32_t line;
  /**
   * One-based source column in characters, or 0 when absent.
   */
  uint32_t column;
  /**
   * Unsupported command name, or NULL.
   */
  const char *command;
  /**
   * Resource limit name, or NULL.
   */
  const char *limit_name;
  /**
   * Configured resource limit, or 0.
   */
  uint64_t limit;
  /**
   * Observed value, or 0.
   */
  uint64_t actual;
  /**
   * Missing glyph font id, or UINT64_MAX when absent.
   */
  uint64_t glyph_font;
  /**
   * Missing glyph Unicode code point, or -1 when not a char.
   */
  int64_t glyph_code_point;
  /**
   * Missing raw glyph id, or UINT64_MAX when absent.
   */
  uint64_t glyph_id;
  /**
   * Missing glyph name, or NULL.
   */
  const char *glyph_name;
  /**
   * Missing glyph context, or NULL.
   */
  const char *context;
} mw_error_info_t;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * Creates a new engine and writes its handle to `out`.
 */
enum mw_status mw_engine_create(const struct mw_engine_options_t *opts, struct mw_engine_t **out);

/**
 * Destroys an engine handle.
 */
void mw_engine_destroy(struct mw_engine_t *engine);

/**
 * Clears all cached layouts in an engine.
 */
enum mw_status mw_engine_clear_cache(struct mw_engine_t *engine);

/**
 * Writes the engine's active resource limits.
 */
enum mw_status mw_engine_get_limits(const struct mw_engine_t *engine, struct mw_limits_t *out);

/**
 * Replaces resource limits and clears the layout cache.
 */
enum mw_status mw_engine_set_limits(struct mw_engine_t *engine, const struct mw_limits_t *limits);

/**
 * Writes the compiled default resource limits.
 */
enum mw_status mw_engine_default_limits(struct mw_limits_t *out);

/**
 * Resets an engine to the compiled default resource limits.
 */
enum mw_status mw_engine_reset_limits(struct mw_engine_t *engine);

/**
 * Replaces or clears the active TeX preamble.
 *
 * Passing a null pointer with a zero length clears the preamble.
 * Passing a null pointer with a non-zero length is invalid.
 */
enum mw_status mw_engine_set_preamble(struct mw_engine_t *engine, const char *source, size_t len);

/**
 * Registers an OpenType math font from host-owned bytes.
 */
enum mw_status mw_engine_register_font(struct mw_engine_t *engine,
                                       const char *name,
                                       const uint8_t *data,
                                       size_t len,
                                       uint32_t *out_id);

/**
 * Selects the default math font by id.
 */
enum mw_status mw_engine_set_default_math_font(struct mw_engine_t *engine, uint32_t id);

/**
 * Registers a text font used by `\text{}` from host-owned bytes.
 */
enum mw_status mw_engine_register_text_font(struct mw_engine_t *engine,
                                            const char *name,
                                            const uint8_t *data,
                                            size_t len,
                                            uint32_t *out_id);

/**
 * Selects the default text font by id.
 */
enum mw_status mw_engine_set_default_text_font(struct mw_engine_t *engine, uint32_t id);

/**
 * Writes host capabilities as JSON.
 */
enum mw_status mw_engine_capabilities_json(struct mw_engine_t *engine,
                                           uint8_t **out_json,
                                           size_t *out_len);

/**
 * Parses bytes in any input format and writes the parsed JSON envelope.
 */
enum mw_status mw_engine_parse_json(struct mw_engine_t *engine,
                                    const char *format,
                                    const uint8_t *input,
                                    size_t len,
                                    uint8_t **out_json,
                                    size_t *out_len);

/**
 * Inspects input bytes in any format and writes JSON without rendering.
 */
enum mw_status mw_engine_inspect_json(struct mw_engine_t *engine,
                                      const char *format,
                                      const uint8_t *input,
                                      size_t len,
                                      int display,
                                      uint8_t **out_json,
                                      size_t *out_len);

/**
 * Measures input bytes in any format and writes JSON without rendering.
 */
enum mw_status mw_engine_measure_json(struct mw_engine_t *engine,
                                      const char *format,
                                      const uint8_t *input,
                                      size_t len,
                                      int display,
                                      uint8_t **out_json,
                                      size_t *out_len);

/**
 * Validates input bytes in any format and writes a validation report as JSON.
 */
enum mw_status mw_engine_validate_json(struct mw_engine_t *engine,
                                       const char *format,
                                       const uint8_t *input,
                                       size_t len,
                                       uint8_t **out_json,
                                       size_t *out_len);

/**
 * Lays out bytes in any input format into a scene handle.
 */
enum mw_status mw_engine_layout_input(struct mw_engine_t *engine,
                                      const char *format,
                                      const uint8_t *input,
                                      size_t len,
                                      const struct mw_layout_options_t *opts,
                                      struct mw_scene_t **out);

/**
 * Renders MathML Core markup for input in any supported format.
 */
enum mw_status mw_engine_render_mathml(struct mw_engine_t *engine,
                                       const char *format,
                                       const uint8_t *input,
                                       size_t len,
                                       const struct mw_layout_options_t *opts,
                                       struct mw_buffer_t *out);

/**
 * Returns and clears warnings collected by the most recent layout or MathML parse.
 */
enum mw_status mw_engine_take_warnings_json(struct mw_engine_t *engine, struct mw_buffer_t *out);

/**
 * Destroys a scene handle.
 */
void mw_scene_destroy(struct mw_scene_t *scene);

/**
 * Writes scene metrics in em.
 */
enum mw_status mw_scene_metrics(const struct mw_scene_t *scene,
                                double *width,
                                double *ascent,
                                double *descent);

/**
 * Writes the number of scene items.
 */
enum mw_status mw_scene_item_count(const struct mw_scene_t *scene, size_t *count);

/**
 * Serializes a scene as postcard (format 0) or JSON (format 1).
 */
enum mw_status mw_scene_serialize(const struct mw_scene_t *scene,
                                  int format,
                                  uint8_t **out,
                                  size_t *out_len);

/**
 * Deserializes a scene from postcard or JSON bytes using the engine's fonts.
 */
enum mw_status mw_scene_deserialize(struct mw_engine_t *engine,
                                    const uint8_t *data,
                                    size_t len,
                                    struct mw_scene_t **out);

/**
 * Converts a scene to JSON draw commands for canvas and Path2D hosts.
 */
enum mw_status mw_scene_to_commands(const struct mw_scene_t *scene,
                                    const struct mw_render_options_t *opts,
                                    uint8_t **out_json,
                                    size_t *out_len);

/**
 * Renders a scene to an owned SVG byte buffer freed with `mw_buf_free(data, len)`.
 */
enum mw_status mw_render_svg(const struct mw_scene_t *scene,
                             const struct mw_render_options_t *opts,
                             struct mw_buffer_t *out);

/**
 * Renders a scene to an owned straight RGBA8 image freed with `mw_buf_free(data, len)`.
 */
enum mw_status mw_render_rgba(const struct mw_scene_t *scene,
                              const struct mw_render_options_t *opts,
                              struct mw_image_t *out);

/**
 * Frees a buffer returned by the engine.
 *
 * Producers allocate an exact boxed slice, so `len` must match the returned length exactly.
 * Passing any other length is undefined behavior.
 */
void mw_buf_free(uint8_t *pointer, size_t len);

/**
 * Returns the structured last error snapshot for this thread.
 *
 * The returned pointer and its strings are valid until the next Mathwright call on the same thread.
 */
const struct mw_error_info_t *mw_last_error_info(void);

/**
 * Returns the C ABI version.
 */
uint32_t mw_abi_version(void);

/**
 * Returns a static NUL-terminated version string.
 */
const char *mw_version_string(void);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* MATHWRIGHT_H */
