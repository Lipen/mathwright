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
 * Engine option selecting the first registered math and text fonts as defaults.
 */
#define MW_ENGINE_AUTO_DEFAULT_FONTS 1

/**
 * Render option enabling the viewport clip rectangle.
 */
#define MW_RENDER_VIEWPORT 1

/**
 * Render option enabling an explicit background color.
 */
#define MW_RENDER_BACKGROUND 2

/**
 * Render option requesting premultiplied raster output.
 */
#define MW_RENDER_PREMULTIPLIED 4

/**
 * SVG option including the TeX title element.
 */
#define MW_RENDER_INCLUDE_TITLE 8

/**
 * SVG option emitting `role="img"` and `aria-label`.
 */
#define MW_RENDER_ROLE_IMG_ARIA 16

/**
 * Straight RGBA8 pixel format.
 */
#define MW_PIXEL_FORMAT_RGBA8 1

/**
 * sRGB color space.
 */
#define MW_COLOR_SPACE_SRGB 1

/**
 * Request option enabling display style.
 */
#define MW_REQUEST_DISPLAY 1

/**
 * Request option enabling a complete limits override.
 */
#define MW_REQUEST_LIMITS 2

/**
 * Wrapped display lines are centered inside the widest line.
 */
#define MW_WRAP_ALIGN_CENTER 0

/**
 * Wrapped display lines start at the left edge.
 */
#define MW_WRAP_ALIGN_LEFT 1

/**
 * Draw option enabling a pixel viewport.
 */
#define MW_DRAW_VIEWPORT 1

/**
 * Draw option dropping items outside the viewport.
 */
#define MW_DRAW_CULL 2

/**
 * Inspection filter option setting maximum model depth.
 */
#define MW_INSPECT_DEPTH 1

/**
 * Inspection filter option setting per-list limit.
 */
#define MW_INSPECT_LIMIT 2

/**
 * Resolved color mode.
 */
#define MW_COLOR_MODE_RESOLVED 0

/**
 * Theme-aware `currentColor` mode.
 */
#define MW_COLOR_MODE_CURRENT 1

/**
 * Draw commands in pixels.
 */
#define MW_DRAW_UNITS_PX 0

/**
 * Draw commands in root em units.
 */
#define MW_DRAW_UNITS_EM 1

/**
 * Draw commands with resolved colors.
 */
#define MW_DRAW_PAINT_RESOLVED 0

/**
 * Draw commands using `currentColor` for default paint.
 */
#define MW_DRAW_PAINT_THEME 1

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
   * Input syntax or schema error.
   */
  MW_ERR_PARSE = 2,
  /**
   * Unsupported input command, construct or environment.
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
   * Host filesystem or environment error.
   */
  MW_ERR_IO = 12,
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
   * Engine flags (`MW_ENGINE_AUTO_DEFAULT_FONTS`).
   */
  uint32_t flags;
} mw_engine_options_t;

/**
 * Request options shared by parse, validate, inspect, measure, layout and MathML operations.
 */
typedef struct mw_request_options_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Explicit input format string; `"tex"` is the default set by `mw_request_options_init`.
   */
  const char *format;
  /**
   * Optional request-scoped TeX preamble source.
   */
  const char *preamble;
  /**
   * Length of the request-scoped preamble in bytes.
   */
  size_t preamble_len;
  /**
   * Request flags (`MW_REQUEST_DISPLAY`, `MW_REQUEST_LIMITS`).
   */
  uint32_t flags;
  /**
   * Optional request-scoped limits override when `MW_REQUEST_LIMITS` is set.
   */
  struct mw_limits_t limits;
  /**
   * Optional display row wrapping width in `em`; `0` disables wrapping.
   */
  double wrap_width;
  /**
   * Display wrap alignment (`MW_WRAP_ALIGN_CENTER` or `MW_WRAP_ALIGN_LEFT`).
   */
  uint32_t wrap_align;
} mw_request_options_t;

/**
 * Inspection filtering and pagination options.
 */
typedef struct mw_inspection_filter_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Filter flags (`MW_INSPECT_DEPTH`, `MW_INSPECT_LIMIT`).
   */
  uint32_t flags;
  /**
   * Maximum virtual-model tree depth when `MW_INSPECT_DEPTH` is set.
   */
  uint32_t depth;
  /**
   * Maximum entries per list when `MW_INSPECT_LIMIT` is set.
   */
  uint32_t limit;
  /**
   * Number of entries skipped from each list.
   */
  uint32_t offset;
  /**
   * Selected sections; empty means all sections.
   */
  const char *const *sections;
  /**
   * Number of entries in `sections`.
   */
  size_t section_count;
} mw_inspection_filter_t;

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
   * Render flags.
   */
  uint32_t flags;
  /**
   * Color mode (`MW_COLOR_MODE_RESOLVED` or `MW_COLOR_MODE_CURRENT`).
   */
  uint32_t color_mode;
  /**
   * Background color as `0xRRGGBBAA` when `MW_RENDER_BACKGROUND` is set.
   */
  uint32_t background_rgba;
  /**
   * SVG precision digits.
   */
  uint32_t precision_digits;
  /**
   * Optional explicit raster width in pixels, or zero for natural width.
   */
  uint32_t width_px;
  /**
   * Optional explicit raster height in pixels, or zero for natural height.
   */
  uint32_t height_px;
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
 * Draw command options for `mw_scene_to_commands`.
 */
typedef struct mw_draw_options_t {
  /**
   * Size of this struct in bytes.
   */
  size_t struct_size;
  /**
   * Pixel scale used for viewport conversion and `px` output.
   */
  double px_per_em;
  /**
   * Output units (`MW_DRAW_UNITS_PX` or `MW_DRAW_UNITS_EM`).
   */
  uint32_t units;
  /**
   * Paint mode (`MW_DRAW_PAINT_RESOLVED` or `MW_DRAW_PAINT_THEME`).
   */
  uint32_t paint_mode;
  /**
   * Default color as `0xRRGGBBAA` in resolved mode.
   */
  uint32_t rgba_color;
  /**
   * Draw flags (`MW_DRAW_VIEWPORT`, `MW_DRAW_CULL`).
   */
  uint32_t flags;
  /**
   * Maximum digits after the decimal point, capped at six.
   */
  uint32_t precision_digits;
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
} mw_draw_options_t;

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
   * Concise human-readable error message.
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
} mw_error_info_t;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * Initializes `mw_limits_t` with the compiled defaults.
 */
void mw_limits_init(struct mw_limits_t *out);

/**
 * Initializes `mw_engine_options_t` with documented defaults.
 */
void mw_engine_options_init(struct mw_engine_options_t *out);

/**
 * Initializes `mw_request_options_t` with TeX input and default flags.
 */
void mw_request_options_init(struct mw_request_options_t *out);

/**
 * Initializes `mw_inspection_filter_t` to include all sections.
 */
void mw_inspection_filter_init(struct mw_inspection_filter_t *out);

/**
 * Initializes `mw_render_options_t` with SVG-friendly `currentColor` defaults.
 */
void mw_render_options_init(struct mw_render_options_t *out);

/**
 * Initializes `mw_draw_options_t` with pixel, resolved-color defaults.
 */
void mw_draw_options_init(struct mw_draw_options_t *out);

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
 * Applies a named limits profile and clears the layout cache.
 */
enum mw_status mw_engine_set_limits_profile(struct mw_engine_t *engine, const char *profile);

/**
 * Writes limits for a named profile.
 */
enum mw_status mw_limits_for_profile(const char *profile, struct mw_limits_t *out);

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
 * Adds a text font at the end of the fallback chain.
 */
enum mw_status mw_engine_add_text_font_fallback(struct mw_engine_t *engine, uint32_t id);

/**
 * Replaces the text fallback chain with an explicit ordered list.
 */
enum mw_status mw_engine_set_text_font_fallbacks(struct mw_engine_t *engine,
                                                 const uint32_t *ids,
                                                 size_t count);

/**
 * Clears the explicit text fallback chain.
 */
enum mw_status mw_engine_clear_text_font_fallbacks(struct mw_engine_t *engine);

/**
 * Writes the compact `fonts/1` report as JSON.
 */
enum mw_status mw_engine_fonts_json(struct mw_engine_t *engine,
                                    uint8_t **out_json,
                                    size_t *out_len);

/**
 * Writes host capabilities as JSON.
 */
enum mw_status mw_engine_capabilities_json(struct mw_engine_t *engine,
                                           uint8_t **out_json,
                                           size_t *out_len);

/**
 * Parses bytes in any input format and writes the parsed JSON result.
 */
enum mw_status mw_engine_parse_json(struct mw_engine_t *engine,
                                    const struct mw_request_options_t *opts,
                                    const uint8_t *input,
                                    size_t len,
                                    uint8_t **out_json,
                                    size_t *out_len);

/**
 * Inspects input bytes in any format and writes JSON without rendering.
 */
enum mw_status mw_engine_inspect_json(struct mw_engine_t *engine,
                                      const struct mw_request_options_t *opts,
                                      const uint8_t *input,
                                      size_t len,
                                      uint8_t **out_json,
                                      size_t *out_len);

/**
 * Inspects input bytes with an inspection filter and writes filtered JSON.
 */
enum mw_status mw_engine_inspect_json_filtered(struct mw_engine_t *engine,
                                               const struct mw_request_options_t *opts,
                                               const struct mw_inspection_filter_t *filter,
                                               const uint8_t *input,
                                               size_t len,
                                               uint8_t **out_json,
                                               size_t *out_len);

/**
 * Measures input bytes in any format and writes JSON without rendering.
 */
enum mw_status mw_engine_measure_json(struct mw_engine_t *engine,
                                      const struct mw_request_options_t *opts,
                                      const uint8_t *input,
                                      size_t len,
                                      uint8_t **out_json,
                                      size_t *out_len);

/**
 * Validates input bytes in any format and writes a validation report as JSON.
 */
enum mw_status mw_engine_validate_json(struct mw_engine_t *engine,
                                       const struct mw_request_options_t *opts,
                                       const uint8_t *input,
                                       size_t len,
                                       uint8_t **out_json,
                                       size_t *out_len);

/**
 * Lays out bytes in any input format into a scene handle.
 */
enum mw_status mw_engine_layout_input(struct mw_engine_t *engine,
                                      const struct mw_request_options_t *opts,
                                      const uint8_t *input,
                                      size_t len,
                                      struct mw_scene_t **out);

/**
 * Renders MathML Core markup for input in any supported format.
 *
 * Returns parsed warnings as JSON in `out_warnings` when that pointer is non-null.
 */
enum mw_status mw_engine_render_mathml(struct mw_engine_t *engine,
                                       const struct mw_request_options_t *opts,
                                       const uint8_t *input,
                                       size_t len,
                                       struct mw_buffer_t *out,
                                       struct mw_buffer_t *out_warnings);

/**
 * Exports input in any supported format to canonical TeX, UnicodeMath or OMML JSON.
 *
 * `target` accepts `tex`, `unicodemath` or `omml`. The JSON result contains
 * `text`, `format`, `losses` and `warnings`.
 */
enum mw_status mw_engine_export_text_json(struct mw_engine_t *engine,
                                          const struct mw_request_options_t *opts,
                                          const char *target,
                                          const uint8_t *input,
                                          size_t len,
                                          uint8_t **out_json,
                                          size_t *out_len);

/**
 * Builds a neutral `speech/1` plan and basic English speech text for any supported input format.
 *
 * The JSON result contains `text`, `document` and `warnings`.
 * The operation returns a semantic speech plan and reference English text, not synthesized audio.
 */
enum mw_status mw_engine_speech_json(struct mw_engine_t *engine,
                                     const struct mw_request_options_t *opts,
                                     const uint8_t *input,
                                     size_t len,
                                     uint8_t **out_json,
                                     size_t *out_len);

/**
 * Computes absolute source regions for input in any format.
 *
 * Returns JSON with `width`, `ascent`, `descent`, `warnings` and `regions`.
 * Region `span` offsets are UTF-8 bytes and `bounds` are scene `em` with y pointing up.
 */
enum mw_status mw_engine_source_regions_json(struct mw_engine_t *engine,
                                             const struct mw_request_options_t *opts,
                                             const uint8_t *input,
                                             size_t len,
                                             uint8_t **out_json,
                                             size_t *out_len);

/**
 * Lays out input as self-contained breakable inline fragments.
 *
 * Returns `inline-fragments/1` JSON. Only the root row is split and nested constructs stay atomic.
 */
enum mw_status mw_engine_inline_fragments_json(struct mw_engine_t *engine,
                                               const struct mw_request_options_t *opts,
                                               const uint8_t *input,
                                               size_t len,
                                               uint8_t **out_json,
                                               size_t *out_len);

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
 * Writes warnings attached to a laid-out scene as JSON.
 */
enum mw_status mw_scene_warnings_json(const struct mw_scene_t *scene, struct mw_buffer_t *out);

/**
 * Converts a scene to JSON draw commands for canvas and Path2D hosts.
 */
enum mw_status mw_scene_to_commands(const struct mw_scene_t *scene,
                                    const struct mw_draw_options_t *opts,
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
