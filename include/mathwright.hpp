#ifndef MATHWRIGHT_HPP
#define MATHWRIGHT_HPP

#include "mathwright.h"

#include <cstddef>
#include <cstdint>
#include <cstring>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

/// Header-only C++ RAII API for the Mathwright C ABI.
namespace mathwright {

/// Error thrown when a C ABI call does not return `MW_OK`.
class Error : public std::runtime_error {
public:
    /// Creates an error with a C ABI status code and message.
    Error(mw_status status, const std::string& message)
        : std::runtime_error(message), status_(status) {}

    /// Returns the Mathwright C ABI status code.
    mw_status status() const noexcept { return status_; }

private:
    mw_status status_;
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

/// Throws Error when the status is not MW_OK.
inline void check(mw_status status) {
    if (status != MW_OK) {
        throw Error(status, last_error_message());
    }
}

/// Converts a string view to input bytes without copying.
inline const uint8_t* bytes(std::string_view text) noexcept {
    return text.empty() ? reinterpret_cast<const uint8_t*>("")
                        : reinterpret_cast<const uint8_t*>(text.data());
}

/// Converts layout options to the C ABI struct.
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
    mw_limits_t limits() const {
        mw_limits_t raw{};
        raw.struct_size = sizeof(raw);
        detail::check(mw_engine_get_limits(handle_, &raw));
        return raw;
    }

    /// Replaces resource limits and clears the layout cache.
    void set_limits(mw_limits_t limits) {
        limits.struct_size = sizeof(limits);
        detail::check(mw_engine_set_limits(handle_, &limits));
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
        detail::check(mw_engine_parse_json(handle_, format_name.c_str(), detail::bytes(input),
                                           input.size(), &data, &size));
        return detail::take_string(data, size);
    }

    /// Inspects input and returns JSON without rendering.
    std::string inspect_json(std::string_view format, std::string_view input, bool display = false) {
        uint8_t* data = nullptr;
        size_t size = 0;
        std::string format_name(format);
        detail::check(mw_engine_inspect_json(handle_, format_name.c_str(), detail::bytes(input),
                                             input.size(), display ? 1 : 0, &data, &size));
        return detail::take_string(data, size);
    }

    /// Measures input and returns JSON without rendering.
    std::string measure_json(std::string_view format, std::string_view input, bool display = false) {
        uint8_t* data = nullptr;
        size_t size = 0;
        std::string format_name(format);
        detail::check(mw_engine_measure_json(handle_, format_name.c_str(), detail::bytes(input),
                                             input.size(), display ? 1 : 0, &data, &size));
        return detail::take_string(data, size);
    }

    /// Validates input and returns a validation report as JSON.
    std::string validate_json(std::string_view format, std::string_view input) {
        uint8_t* data = nullptr;
        size_t size = 0;
        std::string format_name(format);
        detail::check(mw_engine_validate_json(handle_, format_name.c_str(), detail::bytes(input),
                                              input.size(), &data, &size));
        return detail::take_string(data, size);
    }

    /// Lays out a TeX formula into a Scene.
    Scene layout(std::string_view tex, LayoutOptions options = {}) {
        mw_layout_options_t raw = detail::to_c(options);
        mw_scene_t* scene = nullptr;
        std::string formula(tex);
        detail::check(mw_engine_layout(handle_, formula.c_str(), &raw, &scene));
        if (scene == nullptr) {
            throw Error(MW_ERR_INTERNAL, "layout returned a null scene");
        }
        return Scene(scene);
    }

    /// Deserializes a Scene using the engine's fonts.
    Scene deserialize_scene(const uint8_t* data, size_t size) {
        mw_scene_t* scene = nullptr;
        detail::check(mw_scene_deserialize(handle_, data, size, &scene));
        if (scene == nullptr) {
            throw Error(MW_ERR_INTERNAL, "deserialize_scene returned a null scene");
        }
        return Scene(scene);
    }

    /// Deserializes a Scene from a string view.
    Scene deserialize_scene(std::string_view data) {
        return deserialize_scene(detail::bytes(data), data.size());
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
