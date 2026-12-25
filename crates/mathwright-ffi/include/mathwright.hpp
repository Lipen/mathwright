#ifndef MATHWRIGHT_HPP
#define MATHWRIGHT_HPP

#include "mathwright.h"

#include <cstddef>
#include <cstdint>
#include <cstring>
#include <limits>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

/// Header-only C++ RAII API for the Mathwright C ABI.
namespace mathwright {

namespace detail {

/// Maps a C ABI status to the shared machine-readable error kind.
inline std::string_view kind_for_status(mw_status status) noexcept {
    switch (status) {
    case MW_OK:
        return "ok";
    case MW_ERR_INVALID_ARGUMENT:
        return "invalid_argument";
    case MW_ERR_PARSE:
        return "parse";
    case MW_ERR_UNSUPPORTED:
        return "unsupported";
    case MW_ERR_MISSING_GLYPH:
        return "missing_glyph";
    case MW_ERR_FONT:
        return "font";
    case MW_ERR_RESOURCE_LIMIT:
        return "resource_limit";
    case MW_ERR_SCENE:
        return "scene";
    case MW_ERR_RENDER:
        return "render";
    case MW_ERR_INTERNAL:
        return "internal";
    case MW_ERR_IR:
        return "ir";
    case MW_ERR_FRONTEND:
        return "frontend";
    case MW_ERR_IO:
        return "io";
    }
    return "internal";
}

} // namespace detail

/// Error thrown when a C ABI call does not return `MW_OK`.
class Error : public std::runtime_error {
public:
    /// Creates an error with a C ABI status code, message and optional structured fields.
    Error(mw_status status, const std::string& message,
          std::optional<size_t> offset = std::nullopt,
          std::string code = {},
          std::string_view kind = {},
          std::string_view stage = {},
          std::optional<std::string> format = std::nullopt,
          std::optional<std::string> path = std::nullopt,
          std::optional<std::string> details_json = std::nullopt,
          uint32_t line = 0,
          uint32_t column = 0,
          std::optional<std::string> command = std::nullopt,
          std::optional<std::string> limit_name = std::nullopt,
          uint64_t limit = 0,
          uint64_t actual = 0,
          uint64_t glyph_font = UINT64_MAX,
          int64_t glyph_code_point = -1,
          uint64_t glyph_id = UINT64_MAX,
          std::optional<std::string> glyph_name = std::nullopt,
          std::optional<std::string> context = std::nullopt,
          std::optional<size_t> span_end = std::nullopt)
        : std::runtime_error(message),
          status_(status),
          offset_(offset),
          span_end_(span_end),
          code_(code.empty() ? std::string(detail::kind_for_status(status)) : std::move(code)),
          kind_(kind.empty() ? std::string(detail::kind_for_status(status)) : std::string(kind)),
          stage_(stage),
          format_(std::move(format)),
          path_(std::move(path)),
          details_json_(std::move(details_json)),
          line_(line),
          column_(column),
          command_(std::move(command)),
          limit_name_(std::move(limit_name)),
          limit_(limit),
          actual_(actual),
          glyph_font_(glyph_font),
          glyph_code_point_(glyph_code_point),
          glyph_id_(glyph_id),
          glyph_name_(std::move(glyph_name)),
          context_(std::move(context)) {}

    /// Returns the numeric Mathwright C ABI status code.
    mw_status status() const noexcept { return status_; }

    /// Returns the stable specific machine-readable error code.
    const std::string& code() const noexcept { return code_; }

    /// Returns the stable machine-readable error kind.
    std::string_view kind() const noexcept { return kind_; }

    /// Returns the processing stage when supplied by the native layer.
    std::string_view stage() const noexcept { return stage_; }

    /// Returns the UTF-8 byte offset of the source span start when supplied.
    std::optional<size_t> offset() const noexcept { return offset_; }

    /// Returns the UTF-8 byte offset of the source span end when supplied.
    std::optional<size_t> span_end() const noexcept { return span_end_; }

    /// Returns the input format when supplied by the native layer.
    const std::optional<std::string>& format() const noexcept { return format_; }

    /// Returns the structured path when supplied by the native layer.
    const std::optional<std::string>& path() const noexcept { return path_; }

    /// Returns the serialized JSON details when supplied by the native layer.
    const std::optional<std::string>& details_json() const noexcept { return details_json_; }

    /// Returns the one-based source line, or zero when absent.
    uint32_t line() const noexcept { return line_; }

    /// Returns the one-based source column, or zero when absent.
    uint32_t column() const noexcept { return column_; }

    /// Returns the unsupported command name when supplied.
    const std::optional<std::string>& command() const noexcept { return command_; }

    /// Returns the resource limit name when supplied.
    const std::optional<std::string>& limit_name() const noexcept { return limit_name_; }

    /// Returns the configured resource limit, or zero.
    uint64_t limit() const noexcept { return limit_; }

    /// Returns the observed value for a resource limit, or zero.
    uint64_t actual() const noexcept { return actual_; }

    /// Returns the missing glyph font id, or UINT64_MAX when absent.
    uint64_t glyph_font() const noexcept { return glyph_font_; }

    /// Returns the missing glyph Unicode code point, or -1 when not a char.
    int64_t glyph_code_point() const noexcept { return glyph_code_point_; }

    /// Returns the missing raw glyph id, or UINT64_MAX when absent.
    uint64_t glyph_id() const noexcept { return glyph_id_; }

    /// Returns the missing glyph name when supplied.
    const std::optional<std::string>& glyph_name() const noexcept { return glyph_name_; }

    /// Returns the missing glyph context when supplied.
    const std::optional<std::string>& context() const noexcept { return context_; }

private:
    mw_status status_;
    std::optional<size_t> offset_;
    std::optional<size_t> span_end_;
    std::string code_;
    std::string kind_;
    std::string stage_;
    std::optional<std::string> format_;
    std::optional<std::string> path_;
    std::optional<std::string> details_json_;
    uint32_t line_ = 0;
    uint32_t column_ = 0;
    std::optional<std::string> command_;
    std::optional<std::string> limit_name_;
    uint64_t limit_ = 0;
    uint64_t actual_ = 0;
    uint64_t glyph_font_ = UINT64_MAX;
    int64_t glyph_code_point_ = -1;
    uint64_t glyph_id_ = UINT64_MAX;
    std::optional<std::string> glyph_name_;
    std::optional<std::string> context_;
};

/// Options for creating an Engine.
///
/// The wrapper fills `mw_engine_options_t` with `mw_engine_options_init`; callers never need to
/// set `struct_size` or flag bits by hand.
struct EngineOptions {
    /// Expected ABI version. Zero accepts the current version.
    uint32_t abi_version = MW_ABI_VERSION;
    /// Select the first registered math and text fonts as defaults.
    bool auto_default_fonts = false;
};

/// Active resource limits mirrored from `mw_limits_t`.
///
/// Every field is a literal limit including zero, unlike any convenience option where zero keeps
/// a default.
struct Limits {
    uint64_t max_input_bytes = 0;
    uint64_t max_scene_items = 0;
    uint64_t max_recursion_depth = 0;
    uint64_t max_depth = 0;
    uint64_t max_nodes = 0;
    uint64_t max_source_map_entries = 0;
    uint64_t max_fonts = 0;
    uint64_t max_font_bytes = 0;
    uint64_t max_grid_rows = 0;
    uint64_t max_grid_columns = 0;
    uint64_t max_output_bytes = 0;
    uint64_t max_assembly_extenders = 0;
    uint64_t max_dimension_px = 0;
    uint64_t max_pixels = 0;
    uint64_t max_font_size_px = 0;
    uint64_t max_cache_entries = 0;
};

/// Request-scoped options shared by parse, validate, inspect, measure, layout and MathML calls.
///
/// The format defaults to canonical TeX. Set `format = "auto"` explicitly to request detection.
/// Request-scoped preamble and limits overrides do not change engine state or clear its cache.
struct RequestOptions {
    /// Explicit input format string; `"tex"` is the default.
    std::string format = "tex";
    /// Lay out or parse in display style.
    bool display = false;
    /// Optional request-scoped TeX preamble source.
    std::optional<std::string> preamble;
    /// Optional complete resource limits override for this request only.
    std::optional<Limits> limits;
};

/// Filtering and pagination options for inspection output.
struct InspectOptions {
    /// Selected sections; empty means all sections.
    std::vector<std::string> sections;
    /// Maximum virtual-model tree depth when set.
    std::optional<uint32_t> depth;
    /// Maximum entries retained in each list when set.
    std::optional<uint32_t> limit;
    /// Number of entries skipped from each list.
    uint32_t offset = 0;
};

/// Optional filter controlling editor trace detail.
struct TraceFilter {
    /// Include the per-item bounds array when true.
    bool include_items = true;
    /// Request text runs when true.
    bool include_text_runs = true;
};

/// Scene serialization formats.
enum class SceneFormat : int {
    /// Binary postcard format.
    Postcard = 0,
    /// JSON format.
    Json = 1,
};

/// Resolved render color mode.
enum class ColorMode : uint32_t {
    /// Use explicit resolved colors.
    Resolved = MW_COLOR_MODE_RESOLVED,
    /// Use theme-aware `currentColor` for default paint.
    Current = MW_COLOR_MODE_CURRENT,
};

/// Units for draw commands.
enum class DrawUnits : uint32_t {
    /// Pixels at `px_per_em`.
    Px = MW_DRAW_UNITS_PX,
    /// Root em units scaled by the host transform.
    Em = MW_DRAW_UNITS_EM,
};

/// Paint mode for draw commands.
enum class DrawPaint : uint32_t {
    /// Explicit resolved CSS hex colors.
    Resolved = MW_DRAW_PAINT_RESOLVED,
    /// Use `currentColor` for default paint.
    Theme = MW_DRAW_PAINT_THEME,
};

/// Raster pixel format.
enum class PixelFormat : uint32_t {
    /// Straight RGBA8 with four bytes per pixel.
    Rgba8 = MW_PIXEL_FORMAT_RGBA8,
};

/// Raster color space.
enum class ColorSpace : uint32_t {
    /// sRGB color space.
    Srgb = MW_COLOR_SPACE_SRGB,
};

/// Named resource limit profiles.
enum class LimitsProfile {
    /// Compiled default limits.
    Default,
    /// Tighter limits for untrusted model and document input.
    Untrusted,
    /// Trusted editor limits with a larger cache and font budget.
    Editor,
};

/// Returns the wire name of a limits profile.
inline const char* limits_profile_name(LimitsProfile profile) noexcept {
    switch (profile) {
    case LimitsProfile::Default:
        return "default";
    case LimitsProfile::Untrusted:
        return "untrusted";
    case LimitsProfile::Editor:
        return "editor";
    }
    return "default";
}

/// Pixel viewport clip rectangle in `RenderOptions` and `DrawOptions`.
struct Viewport {
    /// Left edge in pixels.
    double x = 0.0;
    /// Top edge in pixels, measured from the scene top.
    double y = 0.0;
    /// Viewport width in pixels.
    double width = 0.0;
    /// Viewport height in pixels.
    double height = 0.0;
};

/// Options for rendering a Scene to SVG or raster pixels.
///
/// The wrapper fills `mw_render_options_t` with `mw_render_options_init` and applies these fields.
struct RenderOptions {
    /// Scale in device pixels per em.
    double px_per_em = 1.0;
    /// Default color as `0xRRGGBBAA` in resolved mode.
    uint32_t rgba_color = 0x000000FFu;
    /// Color mode; the default uses `currentColor` for SVG. Raster output requires `Resolved`.
    ColorMode color_mode = ColorMode::Current;
    /// Include the TeX title element in SVG output.
    bool include_title = true;
    /// Emit `role="img"` and `aria-label` in SVG output.
    bool role_img_aria = true;
    /// Optional background color as `0xRRGGBBAA`.
    std::optional<uint32_t> background_rgba;
    /// SVG precision digits, capped at six by the native layer.
    uint32_t precision_digits = 3;
    /// Optional explicit raster width in pixels; zero uses natural width.
    uint32_t width_px = 0;
    /// Optional explicit raster height in pixels; zero uses natural height.
    uint32_t height_px = 0;
    /// Request premultiplied alpha for raster output.
    bool premultiplied = false;
    /// Optional pixel viewport clip.
    std::optional<Viewport> viewport;
};

/// Options for converting a Scene to draw commands.
///
/// The wrapper fills `mw_draw_options_t` with `mw_draw_options_init` and applies these fields.
struct DrawOptions {
    /// Pixel scale for viewport conversion and `px` output.
    double px_per_em = 1.0;
    /// Output coordinate units.
    DrawUnits units = DrawUnits::Px;
    /// Paint mode.
    DrawPaint paint = DrawPaint::Resolved;
    /// Default color as `0xRRGGBBAA` in resolved mode.
    uint32_t rgba_color = 0x000000FFu;
    /// Drop items outside the viewport when true.
    bool cull = false;
    /// Maximum digits after the decimal point, capped at six.
    uint32_t precision_digits = 6;
    /// Optional pixel viewport clip.
    std::optional<Viewport> viewport;
};

/// Scene metrics in em units.
struct SceneMetrics {
    /// Width in em.
    double width = 0.0;
    /// Ascent above the baseline in em.
    double ascent = 0.0;
    /// Descent below the baseline in em.
    double descent = 0.0;
};

/// Straight RGBA raster image with explicit metadata.
struct RgbaImage {
    /// Image width in pixels.
    uint32_t width = 0;
    /// Image height in pixels.
    uint32_t height = 0;
    /// Bytes per row.
    uint32_t row_stride = 0;
    /// Pixel format metadata.
    PixelFormat pixel_format = PixelFormat::Rgba8;
    /// Color space metadata.
    ColorSpace color_space = ColorSpace::Srgb;
    /// Whether alpha is premultiplied.
    bool premultiplied = false;
    /// Pixel bytes in row-major order.
    std::vector<uint8_t> pixels;
};

/// MathML markup with frontend diagnostics returned by the same call.
struct MathmlOutput {
    /// Rendered MathML Core markup.
    std::string markup;
    /// Diagnostics serialized as a JSON array.
    std::string warnings_json;
};

/// Result of hit-testing a scene-space `em` point.
struct HitTestResult {
    /// Deepest block containing the point, or empty on a miss.
    std::optional<uint32_t> block;
    /// Source span start in UTF-8 bytes when the block has a span.
    std::optional<size_t> span_start;
    /// Source span end in UTF-8 bytes when the block has a span.
    std::optional<size_t> span_end;

    /// Returns whether the point hit a block.
    bool hit() const noexcept { return block.has_value(); }
};

/// Returns the C ABI version.
inline uint32_t abi_version() noexcept {
    return mw_abi_version();
}

/// Returns the Mathwright library version string.
inline std::string_view version() noexcept {
    const char* text = mw_version_string();
    return text != nullptr ? std::string_view(text) : std::string_view();
}

namespace detail {

/// Owns a buffer returned by the C ABI until it is copied out.
class BufferGuard {
public:
    BufferGuard(uint8_t* data, size_t size) noexcept : data_(data), size_(size) {}
    BufferGuard(const BufferGuard&) = delete;
    BufferGuard& operator=(const BufferGuard&) = delete;
    ~BufferGuard() {
        if (data_ != nullptr) {
            mw_buf_free(data_, size_);
        }
    }

private:
    uint8_t* data_;
    size_t size_;
};

/// Returns the fallback message when no structured snapshot is available.
inline const char* fallback_error_message() noexcept {
    return "Mathwright operation failed";
}

/// Copies a nullable C string into an optional string.
inline std::optional<std::string> optional_string(const char* value) {
    if (value == nullptr) {
        return std::nullopt;
    }
    return std::string(value);
}

/// Throws Error when the status is not MW_OK.
inline void check(mw_status status, std::string_view input = {}) {
    (void)input;
    if (status == MW_OK) {
        return;
    }
    const mw_error_info_t* info = mw_last_error_info();
    if (info == nullptr) {
        throw Error(status, fallback_error_message());
    }
    const std::string message =
        info->message != nullptr ? std::string(info->message) : fallback_error_message();
    const std::optional<size_t> offset =
        info->span_start >= 0 ? std::optional<size_t>(static_cast<size_t>(info->span_start))
                              : std::nullopt;
    const std::optional<size_t> span_end =
        info->span_end >= 0 ? std::optional<size_t>(static_cast<size_t>(info->span_end))
                            : std::nullopt;
    const std::string code = info->code != nullptr ? std::string(info->code) : std::string();
    const std::string kind = info->kind != nullptr ? std::string(info->kind) : std::string();
    const std::string stage = info->stage != nullptr ? std::string(info->stage) : std::string();
    throw Error(status, message, offset, code, kind, stage, optional_string(info->format),
                optional_string(info->path), optional_string(info->details_json), info->line,
                info->column, optional_string(info->command), optional_string(info->limit_name),
                info->limit, info->actual, info->glyph_font, info->glyph_code_point, info->glyph_id,
                optional_string(info->glyph_name), optional_string(info->context), span_end);
}

/// Converts a string view to input bytes without copying.
inline const uint8_t* bytes(std::string_view text) noexcept {
    return text.empty() ? reinterpret_cast<const uint8_t*>("")
                        : reinterpret_cast<const uint8_t*>(text.data());
}

/// Converts input bytes to a string view without copying.
inline std::string_view text(const uint8_t* data, size_t size) noexcept {
    return data != nullptr ? std::string_view(reinterpret_cast<const char*>(data), size)
                           : std::string_view();
}

/// Converts limits to the C ABI struct using `mw_limits_init`.
inline mw_limits_t to_c(Limits limits) noexcept {
    mw_limits_t raw;
    mw_limits_init(&raw);
    raw.max_input_bytes = limits.max_input_bytes;
    raw.max_scene_items = limits.max_scene_items;
    raw.max_recursion_depth = limits.max_recursion_depth;
    raw.max_depth = limits.max_depth;
    raw.max_nodes = limits.max_nodes;
    raw.max_source_map_entries = limits.max_source_map_entries;
    raw.max_fonts = limits.max_fonts;
    raw.max_font_bytes = limits.max_font_bytes;
    raw.max_grid_rows = limits.max_grid_rows;
    raw.max_grid_columns = limits.max_grid_columns;
    raw.max_output_bytes = limits.max_output_bytes;
    raw.max_assembly_extenders = limits.max_assembly_extenders;
    raw.max_dimension_px = limits.max_dimension_px;
    raw.max_pixels = limits.max_pixels;
    raw.max_font_size_px = limits.max_font_size_px;
    raw.max_cache_entries = limits.max_cache_entries;
    return raw;
}

/// Copies limits from the C ABI struct.
inline Limits from_c(const mw_limits_t& raw) noexcept {
    Limits limits;
    limits.max_input_bytes = raw.max_input_bytes;
    limits.max_scene_items = raw.max_scene_items;
    limits.max_recursion_depth = raw.max_recursion_depth;
    limits.max_depth = raw.max_depth;
    limits.max_nodes = raw.max_nodes;
    limits.max_source_map_entries = raw.max_source_map_entries;
    limits.max_fonts = raw.max_fonts;
    limits.max_font_bytes = raw.max_font_bytes;
    limits.max_grid_rows = raw.max_grid_rows;
    limits.max_grid_columns = raw.max_grid_columns;
    limits.max_output_bytes = raw.max_output_bytes;
    limits.max_assembly_extenders = raw.max_assembly_extenders;
    limits.max_dimension_px = raw.max_dimension_px;
    limits.max_pixels = raw.max_pixels;
    limits.max_font_size_px = raw.max_font_size_px;
    limits.max_cache_entries = raw.max_cache_entries;
    return limits;
}

/// Builds `mw_request_options_t` with `mw_request_options_init` and keeps backing strings alive.
class RequestOptionsHolder {
public:
    explicit RequestOptionsHolder(const RequestOptions& options) : format_(options.format) {
        if (format_.find('\0') != std::string::npos) {
            throw Error(MW_ERR_INVALID_ARGUMENT, "request format must not contain a NUL byte",
                        std::nullopt, "invalid_argument", "invalid_argument", "host");
        }
        mw_request_options_init(&raw_);
        raw_.format = format_.c_str();
        if (options.display) {
            raw_.flags |= MW_REQUEST_DISPLAY;
        }
        if (options.preamble.has_value()) {
            preamble_ = *options.preamble;
            raw_.preamble = preamble_.data();
            raw_.preamble_len = preamble_.size();
        }
        if (options.limits.has_value()) {
            raw_.flags |= MW_REQUEST_LIMITS;
            raw_.limits = to_c(*options.limits);
        }
    }

    RequestOptionsHolder(const RequestOptionsHolder&) = delete;
    RequestOptionsHolder& operator=(const RequestOptionsHolder&) = delete;

    mw_request_options_t* ptr() noexcept { return &raw_; }

private:
    mw_request_options_t raw_{};
    std::string format_;
    std::string preamble_;
};

/// Builds `mw_inspection_filter_t` with `mw_inspection_filter_init`.
class InspectionFilterHolder {
public:
    explicit InspectionFilterHolder(const InspectOptions& options) {
        mw_inspection_filter_init(&raw_);
        if (options.depth.has_value()) {
            raw_.flags |= MW_INSPECT_DEPTH;
            raw_.depth = *options.depth;
        }
        if (options.limit.has_value()) {
            raw_.flags |= MW_INSPECT_LIMIT;
            raw_.limit = *options.limit;
        }
        raw_.offset = options.offset;
        sections_.reserve(options.sections.size());
        for (const std::string& section : options.sections) {
            sections_.push_back(section.c_str());
        }
        if (!sections_.empty()) {
            raw_.sections = sections_.data();
            raw_.section_count = sections_.size();
        }
    }

    InspectionFilterHolder(const InspectionFilterHolder&) = delete;
    InspectionFilterHolder& operator=(const InspectionFilterHolder&) = delete;

    const mw_inspection_filter_t* ptr() const noexcept { return &raw_; }

private:
    mw_inspection_filter_t raw_{};
    std::vector<const char*> sections_;
};

/// Converts render options to the C ABI struct using `mw_render_options_init`.
inline mw_render_options_t to_c(const RenderOptions& options) noexcept {
    mw_render_options_t raw;
    mw_render_options_init(&raw);
    raw.px_per_em = options.px_per_em;
    raw.rgba_color = options.rgba_color;
    raw.flags &= ~static_cast<uint32_t>(MW_RENDER_INCLUDE_TITLE | MW_RENDER_ROLE_IMG_ARIA |
                                        MW_RENDER_BACKGROUND | MW_RENDER_PREMULTIPLIED |
                                        MW_RENDER_VIEWPORT);
    if (options.include_title) {
        raw.flags |= MW_RENDER_INCLUDE_TITLE;
    }
    if (options.role_img_aria) {
        raw.flags |= MW_RENDER_ROLE_IMG_ARIA;
    }
    if (options.premultiplied) {
        raw.flags |= MW_RENDER_PREMULTIPLIED;
    }
    raw.color_mode = static_cast<uint32_t>(options.color_mode);
    if (options.background_rgba.has_value()) {
        raw.flags |= MW_RENDER_BACKGROUND;
        raw.background_rgba = *options.background_rgba;
    }
    raw.precision_digits = options.precision_digits;
    raw.width_px = options.width_px;
    raw.height_px = options.height_px;
    if (options.viewport.has_value()) {
        raw.flags |= MW_RENDER_VIEWPORT;
        raw.viewport_x = options.viewport->x;
        raw.viewport_y = options.viewport->y;
        raw.viewport_width = options.viewport->width;
        raw.viewport_height = options.viewport->height;
    }
    return raw;
}

/// Converts draw options to the C ABI struct using `mw_draw_options_init`.
inline mw_draw_options_t to_c(const DrawOptions& options) noexcept {
    mw_draw_options_t raw;
    mw_draw_options_init(&raw);
    raw.px_per_em = options.px_per_em;
    raw.units = static_cast<uint32_t>(options.units);
    raw.paint_mode = static_cast<uint32_t>(options.paint);
    raw.rgba_color = options.rgba_color;
    raw.flags &= ~static_cast<uint32_t>(MW_DRAW_VIEWPORT | MW_DRAW_CULL);
    if (options.cull) {
        raw.flags |= MW_DRAW_CULL;
    }
    raw.precision_digits = options.precision_digits;
    if (options.viewport.has_value()) {
        raw.flags |= MW_DRAW_VIEWPORT;
        raw.viewport_x = options.viewport->x;
        raw.viewport_y = options.viewport->y;
        raw.viewport_width = options.viewport->width;
        raw.viewport_height = options.viewport->height;
    }
    return raw;
}

/// Converts a trace filter using `mw_trace_filter_init`.
inline mw_trace_filter_t to_c(const TraceFilter& filter) noexcept {
    mw_trace_filter_t raw;
    mw_trace_filter_init(&raw);
    raw.include_items = filter.include_items ? 1u : 0u;
    raw.include_text_runs = filter.include_text_runs ? 1u : 0u;
    return raw;
}

/// Copies an owned C ABI buffer and frees it.
inline std::vector<uint8_t> take_buffer(const mw_buffer_t& buffer) {
    if (buffer.data == nullptr) {
        return {};
    }
    BufferGuard guard(buffer.data, buffer.len);
    return std::vector<uint8_t>(buffer.data, buffer.data + buffer.len);
}

/// Copies an owned C ABI UTF-8 buffer and frees it.
inline std::string take_buffer_string(const mw_buffer_t& buffer) {
    std::vector<uint8_t> bytes = take_buffer(buffer);
    if (bytes.empty()) {
        return {};
    }
    return std::string(reinterpret_cast<const char*>(bytes.data()), bytes.size());
}

/// Copies an owned C ABI image and frees it.
inline std::vector<uint8_t> take_image(const mw_image_t& image) {
    if (image.data == nullptr) {
        return {};
    }
    BufferGuard guard(image.data, image.len);
    return std::vector<uint8_t>(image.data, image.data + image.len);
}

/// Copies and frees a byte buffer.
inline std::vector<uint8_t> take_bytes(uint8_t* data, size_t size) {
    if (data == nullptr) {
        return {};
    }
    BufferGuard guard(data, size);
    return std::vector<uint8_t>(data, data + size);
}

/// Copies and frees a UTF-8 buffer.
inline std::string take_string(uint8_t* data, size_t size) {
    if (data == nullptr) {
        return {};
    }
    BufferGuard guard(data, size);
    return std::string(reinterpret_cast<const char*>(data), size);
}

} // namespace detail

/// RAII owner of a Mathwright Scene.
class Scene {
public:
    Scene(Scene&& other) noexcept : handle_(other.handle_) {
        other.handle_ = nullptr;
    }

    Scene& operator=(Scene&& other) noexcept {
        if (this != &other) {
            reset();
            handle_ = other.handle_;
            other.handle_ = nullptr;
        }
        return *this;
    }

    Scene(const Scene&) = delete;
    Scene& operator=(const Scene&) = delete;

    ~Scene() { reset(); }

    /// Returns scene metrics in em.
    SceneMetrics metrics() const {
        SceneMetrics result;
        detail::check(mw_scene_metrics(handle_, &result.width, &result.ascent, &result.descent));
        return result;
    }

    /// Returns the number of Scene items.
    size_t item_count() const {
        size_t count = 0;
        detail::check(mw_scene_item_count(handle_, &count));
        return count;
    }

    /// Serializes the scene as experimental postcard or JSON bytes.
    std::vector<uint8_t> serialize(SceneFormat format = SceneFormat::Postcard) const {
        uint8_t* data = nullptr;
        size_t size = 0;
        detail::check(mw_scene_serialize(handle_, static_cast<int>(format), &data, &size));
        return detail::take_bytes(data, size);
    }

    /// Returns warnings attached to the laid-out scene as a JSON array.
    std::string warnings_json() const {
        mw_buffer_t buffer{};
        buffer.struct_size = sizeof(buffer);
        detail::check(mw_scene_warnings_json(handle_, &buffer));
        return detail::take_buffer_string(buffer);
    }

    /// Returns the compact `trace/1` editor trace as JSON.
    std::string trace_json(const TraceFilter& filter = {}) const {
        mw_trace_filter_t raw = detail::to_c(filter);
        mw_buffer_t buffer{};
        buffer.struct_size = sizeof(buffer);
        detail::check(mw_scene_trace_json(handle_, &raw, &buffer));
        return detail::take_buffer_string(buffer);
    }

    /// Hit-tests a scene-space point in em with y pointing up.
    HitTestResult hit_test(double x, double y) const {
        uint32_t block = UINT32_MAX;
        int64_t span_start = -1;
        int64_t span_end = -1;
        detail::check(mw_scene_hit_test(handle_, x, y, &block, &span_start, &span_end));
        HitTestResult result;
        if (block != UINT32_MAX) {
            result.block = block;
            if (span_start >= 0) {
                result.span_start = static_cast<size_t>(span_start);
            }
            if (span_end >= 0) {
                result.span_end = static_cast<size_t>(span_end);
            }
        }
        return result;
    }

    /// Returns highlight rectangles for a UTF-8 source byte span as JSON.
    std::string selection_rects_json(size_t span_start, size_t span_end) const {
        uint8_t* data = nullptr;
        size_t size = 0;
        detail::check(mw_scene_selection_rects(handle_, span_start, span_end, &data, &size));
        return detail::take_string(data, size);
    }

    /// Converts the scene to JSON draw commands.
    std::string to_commands(DrawOptions options = {}) const {
        mw_draw_options_t raw = detail::to_c(options);
        uint8_t* data = nullptr;
        size_t size = 0;
        detail::check(mw_scene_to_commands(handle_, &raw, &data, &size));
        return detail::take_string(data, size);
    }

    /// Renders the scene to a complete SVG string.
    std::string render_svg(RenderOptions options = {}) const {
        mw_render_options_t raw = detail::to_c(options);
        mw_buffer_t buffer{};
        buffer.struct_size = sizeof(buffer);
        detail::check(mw_render_svg(handle_, &raw, &buffer));
        return detail::take_buffer_string(buffer);
    }

    /// Renders the scene to RGBA pixels with metadata.
    ///
    /// Raster output requires `RenderOptions::color_mode == ColorMode::Resolved`.
    RgbaImage render_rgba(RenderOptions options = {}) const {
        mw_render_options_t raw = detail::to_c(options);
        mw_image_t image{};
        image.struct_size = sizeof(image);
        detail::check(mw_render_rgba(handle_, &raw, &image));
        RgbaImage result;
        result.width = image.width;
        result.height = image.height;
        result.row_stride = image.row_stride;
        result.pixel_format = static_cast<PixelFormat>(image.pixel_format);
        result.color_space = static_cast<ColorSpace>(image.color_space);
        result.premultiplied = image.premultiplied != 0;
        result.pixels = detail::take_image(image);
        return result;
    }

private:
    explicit Scene(mw_scene_t* handle) noexcept : handle_(handle) {}

    void reset() noexcept {
        if (handle_ != nullptr) {
            mw_scene_destroy(handle_);
            handle_ = nullptr;
        }
    }

    mw_scene_t* handle_ = nullptr;
    friend class Engine;
};

/// RAII owner of a Mathwright engine.
class Engine {
public:
    /// Creates an engine with default or explicit options.
    explicit Engine(const EngineOptions& options = {}) {
        mw_engine_options_t raw;
        mw_engine_options_init(&raw);
        raw.abi_version = options.abi_version;
        raw.flags &= ~static_cast<uint32_t>(MW_ENGINE_AUTO_DEFAULT_FONTS);
        if (options.auto_default_fonts) {
            raw.flags |= MW_ENGINE_AUTO_DEFAULT_FONTS;
        }
        detail::check(mw_engine_create(&raw, &handle_));
        if (handle_ == nullptr) {
            throw Error(MW_ERR_INTERNAL, "internal error: engine creation returned a null handle",
                        std::nullopt, "internal", "internal", "host");
        }
    }

    Engine(Engine&& other) noexcept : handle_(other.handle_) {
        other.handle_ = nullptr;
    }

    Engine& operator=(Engine&& other) noexcept {
        if (this != &other) {
            reset();
            handle_ = other.handle_;
            other.handle_ = nullptr;
        }
        return *this;
    }

    Engine(const Engine&) = delete;
    Engine& operator=(const Engine&) = delete;

    ~Engine() { reset(); }

    /// Clears the layout cache.
    void clear_cache() {
        detail::check(mw_engine_clear_cache(handle_));
    }

    /// Reads the active resource limits.
    Limits limits() const {
        mw_limits_t raw;
        mw_limits_init(&raw);
        detail::check(mw_engine_get_limits(handle_, &raw));
        return detail::from_c(raw);
    }

    /// Replaces resource limits and clears the layout cache.
    void set_limits(Limits limits) {
        mw_limits_t raw = detail::to_c(limits);
        detail::check(mw_engine_set_limits(handle_, &raw));
    }

    /// Returns the compiled default resource limits.
    static Limits default_limits() {
        mw_limits_t raw;
        mw_limits_init(&raw);
        detail::check(mw_engine_default_limits(&raw));
        return detail::from_c(raw);
    }

    /// Resets resource limits to compiled defaults and clears the layout cache.
    void reset_limits() {
        detail::check(mw_engine_reset_limits(handle_));
    }

    /// Applies a named limits profile and clears the layout cache.
    void set_limits_profile(LimitsProfile profile) {
        detail::check(mw_engine_set_limits_profile(handle_, limits_profile_name(profile)));
    }

    /// Applies a named limits profile and clears the layout cache.
    void set_limits_profile(std::string_view profile) {
        std::string name(profile);
        detail::check(mw_engine_set_limits_profile(handle_, name.c_str()));
    }

    /// Returns limits for a named profile.
    static Limits limits_for_profile(LimitsProfile profile) {
        mw_limits_t raw;
        mw_limits_init(&raw);
        detail::check(mw_limits_for_profile(limits_profile_name(profile), &raw));
        return detail::from_c(raw);
    }

    /// Returns limits for a named profile.
    static Limits limits_for_profile(std::string_view profile) {
        mw_limits_t raw;
        mw_limits_init(&raw);
        std::string name(profile);
        detail::check(mw_limits_for_profile(name.c_str(), &raw));
        return detail::from_c(raw);
    }

    /// Replaces or clears the active TeX preamble.
    void set_preamble(std::string_view preamble) {
        detail::check(mw_engine_set_preamble(handle_, preamble.data(), preamble.size()));
    }

    /// Registers an OpenType math font from bytes.
    uint32_t register_font(std::string_view name, const uint8_t* data, size_t size) {
        uint32_t id = 0;
        std::string font_name(name);
        detail::check(mw_engine_register_font(handle_, font_name.c_str(), data, size, &id));
        return id;
    }

    /// Registers an OpenType math font from a byte vector.
    uint32_t register_font(std::string_view name, const std::vector<uint8_t>& data) {
        return register_font(name, data.data(), data.size());
    }

    /// Registers an OpenType math font from a binary string view.
    uint32_t register_font(std::string_view name, std::string_view data) {
        return register_font(name, detail::bytes(data), data.size());
    }

    /// Selects the default math font by id.
    void set_default_math_font(uint32_t id) {
        detail::check(mw_engine_set_default_math_font(handle_, id));
    }

    /// Registers a text font used for `\text{}` shaping from bytes.
    uint32_t register_text_font(std::string_view name, const uint8_t* data, size_t size) {
        uint32_t id = 0;
        std::string font_name(name);
        detail::check(mw_engine_register_text_font(handle_, font_name.c_str(), data, size, &id));
        return id;
    }

    /// Registers a text font from a byte vector.
    uint32_t register_text_font(std::string_view name, const std::vector<uint8_t>& data) {
        return register_text_font(name, data.data(), data.size());
    }

    /// Registers a text font from binary data.
    uint32_t register_text_font(std::string_view name, std::string_view data) {
        return register_text_font(name, detail::bytes(data), data.size());
    }

    /// Selects the default text font by id.
    void set_default_text_font(uint32_t id) {
        detail::check(mw_engine_set_default_text_font(handle_, id));
    }

    /// Adds a text font at the end of the fallback chain.
    void add_text_font_fallback(uint32_t id) {
        detail::check(mw_engine_add_text_font_fallback(handle_, id));
    }

    /// Replaces the text fallback chain with an explicit ordered list.
    void set_text_font_fallbacks(const std::vector<uint32_t>& ids) {
        detail::check(mw_engine_set_text_font_fallbacks(handle_, ids.data(), ids.size()));
    }

    /// Clears the explicit text fallback chain.
    void clear_text_font_fallbacks() {
        detail::check(mw_engine_clear_text_font_fallbacks(handle_));
    }

    /// Returns the compact `fonts/1` report as JSON.
    std::string fonts_json() {
        uint8_t* data = nullptr;
        size_t size = 0;
        detail::check(mw_engine_fonts_json(handle_, &data, &size));
        return detail::take_string(data, size);
    }

    /// Returns capabilities as a JSON string.
    std::string capabilities_json() {
        uint8_t* data = nullptr;
        size_t size = 0;
        detail::check(mw_engine_capabilities_json(handle_, &data, &size));
        return detail::take_string(data, size);
    }

    /// Parses input and returns the parsed JSON envelope.
    std::string parse_json(std::string_view input, const RequestOptions& options = {}) {
        detail::RequestOptionsHolder holder(options);
        uint8_t* data = nullptr;
        size_t size = 0;
        mw_status status = mw_engine_parse_json(handle_, holder.ptr(), detail::bytes(input),
                                                input.size(), &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Inspects input and returns JSON without rendering.
    std::string inspect_json(std::string_view input, const RequestOptions& options = {}) {
        detail::RequestOptionsHolder holder(options);
        uint8_t* data = nullptr;
        size_t size = 0;
        mw_status status = mw_engine_inspect_json(handle_, holder.ptr(), detail::bytes(input),
                                                  input.size(), &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Inspects input with section, depth and pagination filtering.
    std::string inspect_json_filtered(std::string_view input, const InspectOptions& inspect,
                                      const RequestOptions& options = {}) {
        detail::RequestOptionsHolder holder(options);
        detail::InspectionFilterHolder filter(inspect);
        uint8_t* data = nullptr;
        size_t size = 0;
        mw_status status = mw_engine_inspect_json_filtered(
            handle_, holder.ptr(), filter.ptr(), detail::bytes(input), input.size(), &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Inspects input with section, depth and pagination filtering.
    std::string inspect_json(std::string_view input, const RequestOptions& options,
                             const InspectOptions& inspect) {
        return inspect_json_filtered(input, inspect, options);
    }

    /// Measures input and returns JSON without rendering.
    std::string measure_json(std::string_view input, const RequestOptions& options = {}) {
        detail::RequestOptionsHolder holder(options);
        uint8_t* data = nullptr;
        size_t size = 0;
        mw_status status = mw_engine_measure_json(handle_, holder.ptr(), detail::bytes(input),
                                                  input.size(), &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Validates input and returns a validation report as JSON.
    std::string validate_json(std::string_view input, const RequestOptions& options = {}) {
        detail::RequestOptionsHolder holder(options);
        uint8_t* data = nullptr;
        size_t size = 0;
        mw_status status = mw_engine_validate_json(handle_, holder.ptr(), detail::bytes(input),
                                                   input.size(), &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Lays out input in any supported format into a Scene.
    Scene layout(std::string_view input, const RequestOptions& options = {}) {
        detail::RequestOptionsHolder holder(options);
        mw_scene_t* scene = nullptr;
        mw_status status = mw_engine_layout_input(handle_, holder.ptr(), detail::bytes(input),
                                                  input.size(), &scene);
        detail::check(status, input);
        if (scene == nullptr) {
            throw Error(MW_ERR_INTERNAL, "internal error: layout returned a null scene",
                        std::nullopt, "internal", "internal", "host");
        }
        return Scene(scene);
    }

    /// Renders MathML Core markup and frontend diagnostics for input in any supported format.
    MathmlOutput render_mathml(std::string_view input, const RequestOptions& options = {}) {
        detail::RequestOptionsHolder holder(options);
        mw_buffer_t markup{};
        markup.struct_size = sizeof(markup);
        mw_buffer_t warnings{};
        warnings.struct_size = sizeof(warnings);
        mw_status status = mw_engine_render_mathml(handle_, holder.ptr(), detail::bytes(input),
                                                   input.size(), &markup, &warnings);
        if (status != MW_OK) {
            if (markup.data != nullptr) {
                mw_buf_free(markup.data, markup.len);
            }
            if (warnings.data != nullptr) {
                mw_buf_free(warnings.data, warnings.len);
            }
            detail::check(status, input);
        }
        MathmlOutput result;
        result.markup = detail::take_buffer_string(markup);
        result.warnings_json = detail::take_buffer_string(warnings);
        return result;
    }

    /// Deserializes an experimental Scene using the engine's fonts.
    Scene deserialize_scene(const uint8_t* data, size_t size) {
        mw_scene_t* scene = nullptr;
        mw_status status = mw_scene_deserialize(handle_, data, size, &scene);
        detail::check(status, detail::text(data, size));
        if (scene == nullptr) {
            throw Error(MW_ERR_INTERNAL,
                        "internal error: deserialize_scene returned a null scene",
                        std::nullopt, "internal", "internal", "host");
        }
        return Scene(scene);
    }

    /// Deserializes an experimental Scene from a string view.
    Scene deserialize_scene(std::string_view data) {
        return deserialize_scene(detail::bytes(data), data.size());
    }

    /// Lays out input and renders a self-contained SVG string in one call.
    std::string render_svg(std::string_view input, const RequestOptions& request = {},
                           RenderOptions render = {}) {
        return layout(input, request).render_svg(render);
    }

    /// Lays out input and renders RGBA pixels in one call.
    RgbaImage render_rgba(std::string_view input, const RequestOptions& request = {},
                          RenderOptions render = {}) {
        return layout(input, request).render_rgba(render);
    }

    /// Lays out input and returns JSON draw commands in one call.
    std::string to_commands(std::string_view input, const RequestOptions& request = {},
                            DrawOptions draw = {}) {
        return layout(input, request).to_commands(draw);
    }

private:
    void reset() noexcept {
        if (handle_ != nullptr) {
            mw_engine_destroy(handle_);
            handle_ = nullptr;
        }
    }

    mw_engine_t* handle_ = nullptr;
};

} // namespace mathwright

#endif // MATHWRIGHT_HPP
