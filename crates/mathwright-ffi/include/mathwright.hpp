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
    }
    return "internal";
}

} // namespace detail

/// Error thrown when a C ABI call does not return `MW_OK`.
class Error : public std::runtime_error {
public:
    /// Creates an error with a C ABI status code, message and optional byte offset.
    Error(mw_status status, const std::string& message,
          std::optional<size_t> offset = std::nullopt)
        : std::runtime_error(message), status_(status), offset_(offset) {}

    /// Returns the numeric Mathwright C ABI status code.
    mw_status status() const noexcept { return status_; }

    /// Returns the stable machine-readable error kind.
    std::string_view kind() const noexcept { return detail::kind_for_status(status_); }

    /// Returns the byte offset when the native layer supplied one.
    std::optional<size_t> offset() const noexcept { return offset_; }

private:
    mw_status status_;
    std::optional<size_t> offset_;
};

/// Options for creating an Engine.
struct EngineOptions {
    /// Expected ABI version. Zero accepts the current version.
    uint32_t abi_version = MW_ABI_VERSION;
    /// Maximum cache entries. Zero keeps the default cache size.
    uint32_t max_cache_entries = 0;
};

/// Options for laying out a formula.
struct LayoutOptions {
    /// Lay out in display style.
    bool display = false;
};

/// Options for rendering or converting a Scene.
struct RenderOptions {
    /// Scale in device pixels per em.
    double px_per_em = 24.0;
    /// Default color as `0xRRGGBBAA`.
    uint32_t rgba_color = 0x000000FFu;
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

/// Straight RGBA raster image.
struct RgbaImage {
    /// Image width in pixels.
    uint32_t width = 0;
    /// Image height in pixels.
    uint32_t height = 0;
    /// Straight RGBA bytes in row-major order.
    std::vector<uint8_t> pixels;
};

/// Active resource limits mirrored from `mw_limits_t`.
///
/// Every field is a literal limit including zero, unlike `EngineOptions::max_cache_entries`
/// where zero keeps the default.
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

/// Scene serialization formats.
enum class SceneFormat : int {
    /// Binary postcard format.
    Postcard = 0,
    /// JSON format.
    Json = 1,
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

/// Returns the thread-local C ABI error message.
inline const char* last_error_message() noexcept {
    const char* message = mw_last_error();
    return (message != nullptr && message[0] != '\0') ? message : "Mathwright operation failed";
}

/// Parses a decimal number after an ASCII case-insensitive keyword.
inline std::optional<size_t> parse_number_after(std::string_view message,
                                                std::string_view keyword) {
    if (keyword.empty() || message.size() < keyword.size()) {
        return std::nullopt;
    }
    for (size_t pos = 0; pos + keyword.size() <= message.size(); ++pos) {
        size_t index = 0;
        for (; index < keyword.size(); ++index) {
            char current = message[pos + index];
            if (current >= 'A' && current <= 'Z') {
                current = static_cast<char>(current - 'A' + 'a');
            }
            if (current != keyword[index]) {
                break;
            }
        }
        if (index != keyword.size()) {
            continue;
        }
        size_t at = pos + keyword.size();
        while (at < message.size() && (message[at] == ' ' || message[at] == '\t')) {
            ++at;
        }
        if (at >= message.size() || message[at] < '0' || message[at] > '9') {
            continue;
        }
        size_t value = 0;
        while (at < message.size() && message[at] >= '0' && message[at] <= '9') {
            size_t digit = static_cast<size_t>(message[at] - '0');
            if (value > (std::numeric_limits<size_t>::max() - digit) / 10) {
                return std::nullopt;
            }
            value = value * 10 + digit;
            ++at;
        }
        return value;
    }
    return std::nullopt;
}

/// Reads an unsigned decimal integer from a string view.
inline bool read_decimal(std::string_view text, size_t& position, size_t& value) {
    if (position >= text.size() || text[position] < '0' || text[position] > '9') {
        return false;
    }
    value = 0;
    while (position < text.size() && text[position] >= '0' && text[position] <= '9') {
        size_t digit = static_cast<size_t>(text[position] - '0');
        if (value > (std::numeric_limits<size_t>::max() - digit) / 10) {
            return false;
        }
        value = value * 10 + digit;
        ++position;
    }
    return true;
}

/// Converts a 1-based line and column into a byte offset.
inline std::optional<size_t> byte_offset_from_line_col(std::string_view input,
                                                        size_t line,
                                                        size_t column) {
    if (line == 0 || column == 0) {
        return std::nullopt;
    }
    size_t index = 0;
    size_t current_line = 1;
    while (current_line < line) {
        if (index >= input.size()) {
            return std::nullopt;
        }
        if (input[index] == '\n') {
            ++current_line;
        }
        ++index;
    }
    size_t current_column = 1;
    while (current_column < column) {
        if (index >= input.size()) {
            return std::nullopt;
        }
        unsigned char byte = static_cast<unsigned char>(input[index]);
        size_t width = 1;
        if ((byte & 0xE0u) == 0xC0u) {
            width = 2;
        } else if ((byte & 0xF0u) == 0xE0u) {
            width = 3;
        } else if ((byte & 0xF8u) == 0xF0u) {
            width = 4;
        }
        index += width;
        if (index > input.size()) {
            return std::nullopt;
        }
        ++current_column;
    }
    return index;
}

/// Extracts a byte offset from a parse error with line and column.
inline std::optional<size_t> parse_parse_offset(std::string_view message,
                                                std::string_view input) {
    const std::string_view prefix = "parse error at ";
    size_t position = message.find(prefix);
    if (position == std::string_view::npos) {
        return std::nullopt;
    }
    position += prefix.size();
    size_t line = 0;
    if (!read_decimal(message, position, line) || position >= message.size() ||
        message[position] != ':') {
        return std::nullopt;
    }
    ++position;
    size_t column = 0;
    if (!read_decimal(message, position, column) || position >= message.size() ||
        message[position] != ':') {
        return std::nullopt;
    }
    return byte_offset_from_line_col(input, line, column);
}

/// Extracts a byte offset from the native message and optional input.
inline std::optional<size_t> parse_offset(std::string_view message, std::string_view input) {
    if (auto offset = parse_number_after(message, "byte")) {
        return offset;
    }
    if (auto offset = parse_number_after(message, "offset")) {
        return offset;
    }
    return parse_parse_offset(message, input);
}

/// Throws Error when the status is not MW_OK.
inline void check(mw_status status, std::string_view input = {}) {
    if (status != MW_OK) {
        const std::string message = last_error_message();
        throw Error(status, message, parse_offset(message, input));
    }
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

/// Converts layout options to the C ABI struct.
inline mw_limits_t to_c(Limits limits) noexcept {
    mw_limits_t raw{};
    raw.struct_size = sizeof(raw);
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

inline mw_layout_options_t to_c(LayoutOptions options) noexcept {
    mw_layout_options_t raw{};
    raw.struct_size = sizeof(raw);
    raw.flags = options.display ? MW_LAYOUT_DISPLAY : 0;
    return raw;
}

/// Converts render options to the C ABI struct.
inline mw_render_options_t to_c(RenderOptions options) noexcept {
    mw_render_options_t raw{};
    raw.struct_size = sizeof(raw);
    raw.px_per_em = options.px_per_em;
    raw.rgba_color = options.rgba_color;
    return raw;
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

/// Copies and frees a NUL-terminated string.
inline std::string take_c_string(char* data) {
    if (data == nullptr) {
        return {};
    }
    size_t size = std::strlen(data);
    BufferGuard guard(reinterpret_cast<uint8_t*>(data), size + 1);
    return std::string(data, size);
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

    /// Serializes the scene as postcard or JSON bytes.
    std::vector<uint8_t> serialize(SceneFormat format = SceneFormat::Postcard) const {
        uint8_t* data = nullptr;
        size_t size = 0;
        detail::check(mw_scene_serialize(handle_, static_cast<int>(format), &data, &size));
        return detail::take_bytes(data, size);
    }

    /// Converts the scene to JSON draw commands.
    std::string to_commands(RenderOptions options = {}) const {
        mw_render_options_t raw = detail::to_c(options);
        uint8_t* data = nullptr;
        size_t size = 0;
        detail::check(mw_scene_to_commands(handle_, &raw, &data, &size));
        return detail::take_string(data, size);
    }

    /// Renders the scene to a complete SVG string.
    std::string render_svg(RenderOptions options = {}) const {
        mw_render_options_t raw = detail::to_c(options);
        char* data = nullptr;
        detail::check(mw_render_svg(handle_, &raw, &data));
        return detail::take_c_string(data);
    }

    /// Renders the scene to straight RGBA pixels.
    RgbaImage render_rgba(RenderOptions options = {}) const {
        mw_render_options_t raw = detail::to_c(options);
        uint8_t* data = nullptr;
        uint32_t width = 0;
        uint32_t height = 0;
        detail::check(mw_render_rgba(handle_, &raw, &data, &width, &height));
        RgbaImage image;
        image.width = width;
        image.height = height;
        if (data != nullptr) {
            size_t size = static_cast<size_t>(width) * static_cast<size_t>(height) * 4u;
            detail::BufferGuard guard(data, size);
            image.pixels.assign(data, data + size);
        }
        return image;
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
        mw_engine_options_t raw{};
        raw.struct_size = sizeof(raw);
        raw.abi_version = options.abi_version;
        raw.max_cache_entries = options.max_cache_entries;
        handle_ = mw_engine_create(&raw);
        if (handle_ == nullptr) {
            throw Error(MW_ERR_INVALID_ARGUMENT, detail::last_error_message());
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
        mw_limits_t raw{};
        raw.struct_size = sizeof(raw);
        detail::check(mw_engine_get_limits(handle_, &raw));
        return detail::from_c(raw);
    }

    /// Replaces resource limits and clears the layout cache.
    void set_limits(Limits limits) {
        mw_limits_t raw = detail::to_c(limits);
        detail::check(mw_engine_set_limits(handle_, &raw));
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

    /// Returns capabilities as a JSON string.
    std::string capabilities_json() {
        uint8_t* data = nullptr;
        size_t size = 0;
        detail::check(mw_engine_capabilities_json(handle_, &data, &size));
        return detail::take_string(data, size);
    }

    /// Parses input and returns the parsed JSON envelope.
    std::string parse_json(std::string_view format, std::string_view input) {
        uint8_t* data = nullptr;
        size_t size = 0;
        std::string format_name(format);
        mw_status status = mw_engine_parse_json(handle_, format_name.c_str(),
                                                detail::bytes(input), input.size(), &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Inspects input and returns JSON without rendering.
    std::string inspect_json(std::string_view format, std::string_view input, bool display = false) {
        uint8_t* data = nullptr;
        size_t size = 0;
        std::string format_name(format);
        mw_status status = mw_engine_inspect_json(handle_, format_name.c_str(),
                                                 detail::bytes(input), input.size(),
                                                 display ? 1 : 0, &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Measures input and returns JSON without rendering.
    std::string measure_json(std::string_view format, std::string_view input, bool display = false) {
        uint8_t* data = nullptr;
        size_t size = 0;
        std::string format_name(format);
        mw_status status = mw_engine_measure_json(handle_, format_name.c_str(),
                                                 detail::bytes(input), input.size(),
                                                 display ? 1 : 0, &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Validates input and returns a validation report as JSON.
    std::string validate_json(std::string_view format, std::string_view input) {
        uint8_t* data = nullptr;
        size_t size = 0;
        std::string format_name(format);
        mw_status status = mw_engine_validate_json(handle_, format_name.c_str(),
                                                   detail::bytes(input), input.size(),
                                                   &data, &size);
        detail::check(status, input);
        return detail::take_string(data, size);
    }

    /// Lays out a TeX formula into a Scene.
    Scene layout(std::string_view tex, LayoutOptions options = {}) {
        mw_layout_options_t raw = detail::to_c(options);
        mw_scene_t* scene = nullptr;
        std::string formula(tex);
        mw_status status = mw_engine_layout(handle_, formula.c_str(), &raw, &scene);
        detail::check(status, tex);
        if (scene == nullptr) {
            throw Error(MW_ERR_INTERNAL, "layout returned a null scene");
        }
        return Scene(scene);
    }

    /// Deserializes a Scene using the engine's fonts.
    Scene deserialize_scene(const uint8_t* data, size_t size) {
        mw_scene_t* scene = nullptr;
        mw_status status = mw_scene_deserialize(handle_, data, size, &scene);
        detail::check(status, detail::text(data, size));
        if (scene == nullptr) {
            throw Error(MW_ERR_INTERNAL, "deserialize_scene returned a null scene");
        }
        return Scene(scene);
    }

    /// Deserializes a Scene from a string view.
    Scene deserialize_scene(std::string_view data) {
        return deserialize_scene(detail::bytes(data), data.size());
    }

    /// Lays out input and renders a self-contained SVG string in one call.
    std::string render_svg(std::string_view input, LayoutOptions layout = {},
                           RenderOptions render = {}) {
        return this->layout(input, layout).render_svg(render);
    }

    /// Lays out input and renders straight RGBA pixels in one call.
    RgbaImage render_rgba(std::string_view input, LayoutOptions layout = {},
                          RenderOptions render = {}) {
        return this->layout(input, layout).render_rgba(render);
    }

    /// Lays out input and returns JSON draw commands in one call.
    std::string to_commands(std::string_view input, LayoutOptions layout = {},
                            RenderOptions render = {}) {
        return this->layout(input, layout).to_commands(render);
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
