#include <mathwright.hpp>

#include <cmath>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <iterator>
#include <stdexcept>
#include <string>
#include <vector>

namespace {

void require(bool condition, const char* message) {
    if (!condition) {
        throw std::runtime_error(message);
    }
}

std::vector<uint8_t> read_file(const char* path) {
    std::ifstream file(path, std::ios::binary);
    if (!file) {
        throw std::runtime_error(std::string("cannot read font: ") + path);
    }
    return std::vector<uint8_t>(std::istreambuf_iterator<char>(file),
                                std::istreambuf_iterator<char>());
}

void run(const char* font_path) {
    require(mathwright::abi_version() == MW_ABI_VERSION, "abi version");
    require(!mathwright::version().empty(), "version string");

    std::vector<uint8_t> font = read_file(font_path);
    mathwright::Engine engine;
    uint32_t font_id = engine.register_font("lm-math", font);
    engine.set_default_math_font(font_id);

    std::string capabilities = engine.capabilities_json();
    require(capabilities.find("\"schema_version\":\"capabilities/1\"") != std::string::npos,
            "capabilities schema");
    require(capabilities.find("\"host\":\"c-abi\"") != std::string::npos, "capabilities host");
    require(capabilities.find("\"engine_version\":\"" + std::string(mathwright::version()) + "\"") !=
                std::string::npos,
            "capabilities engine version");
    require(capabilities.find("\"limits_profiles\":[") != std::string::npos,
            "capabilities limits profiles");
    require(capabilities.find("\"name\":\"untrusted\"") != std::string::npos &&
                capabilities.find("\"name\":\"editor\"") == std::string::npos,
            "capabilities limits profile names");
    require(capabilities.find("\"features\"") == std::string::npos &&
                capabilities.find("\"operations\"") == std::string::npos &&
                capabilities.find("\"deviations\"") == std::string::npos &&
                capabilities.find("\"internal\"") == std::string::npos &&
                capabilities.find("\"error_codes\"") == std::string::npos &&
                capabilities.find("\"warning_codes\"") == std::string::npos,
            "capabilities omit removed sections");
    require(capabilities.find("\"font_metrics\"") == std::string::npos,
            "capabilities omit font metrics schema");
    require(capabilities.find("\"speech\"") != std::string::npos,
            "capabilities report speech output");
    std::string speech = engine.speech_json("\\frac{a+b}{c}");
    require(speech.find("\"schema_version\":\"speech/1\"") != std::string::npos,
            "speech schema version");
    require(speech.find("\"text\":\"") != std::string::npos && speech.find("\"warnings\"") != std::string::npos,
            "speech envelope");

    std::string fragments = engine.inline_fragments_json("a+b=c");
    require(fragments.find("\"schema_version\":\"inline-fragments/1\"") != std::string::npos,
            "inline fragments schema");
    require(fragments.find("\"break_before\":\"priority\"") != std::string::npos,
            "inline fragments break priority");
    require(fragments.find("\"paths\"") != std::string::npos, "inline fragments paths");

    engine.set_preamble("\\newcommand{\\R}{\\mathbb{R}}");
    require(engine.layout("\\R").metrics().width > 0.1, "preamble macro layout");
    bool invalid_preamble = false;
    try {
        engine.set_preamble("\\newcommand{\\a}{x}\\newcommand{\\a}{y}");
    } catch (const mathwright::Error& error) {
        invalid_preamble = error.kind() == "frontend" || error.kind() == "parse" ||
                           error.status() == MW_ERR_FRONTEND || error.status() == MW_ERR_PARSE;
    }
    require(invalid_preamble, "invalid preamble rejected");
    require(engine.layout("\\R").metrics().width > 0.1,
            "failed preamble install preserves previous preamble");
    engine.set_preamble(std::string_view{});
    bool preamble_cleared = false;
    try {
        (void)engine.layout("\\R");
    } catch (const mathwright::Error& error) {
        preamble_cleared = error.status() == MW_ERR_UNSUPPORTED;
    }
    require(preamble_cleared, "empty preamble cleared macros");

    mathwright::RequestOptions request_preamble;
    request_preamble.preamble = "\\newcommand{\\R}{\\mathbb{R}}";
    require(engine.layout("\\R", request_preamble).metrics().width > 0.1,
            "request-scoped preamble layout");
    bool request_preamble_leaked = false;
    try {
        (void)engine.layout("\\R");
    } catch (const mathwright::Error& error) {
        request_preamble_leaked = error.status() == MW_ERR_UNSUPPORTED;
    }
    require(request_preamble_leaked, "request preamble does not change engine preamble");

    mathwright::RequestOptions display;
    display.display = true;
    mathwright::Scene scene = engine.layout("\\frac{a+b}{c} = \\sqrt{x^2 + y^2}", display);
    mathwright::SceneMetrics metrics = scene.metrics();
    require(metrics.width > 1.0, "layout width");
    require(metrics.ascent > 0.5, "layout ascent");
    require(metrics.descent > 0.1, "layout descent");
    require(scene.item_count() >= 3, "scene item count");

    mathwright::RequestOptions auto_request;
    auto_request.format = "auto";
    require(engine.layout("<math><mi>x</mi></math>", auto_request).metrics().width > 0.1,
            "explicit auto format layout");
    require(engine.layout("<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
                          [] {
                              mathwright::RequestOptions options;
                              options.format = "mathml";
                              return options;
                          }())
                    .metrics()
                    .width > 0.1,
            "explicit mathml layout");

    mathwright::RenderOptions render;
    render.px_per_em = 32.0;
    std::string default_svg = scene.render_svg(render);
    require(default_svg.find("<svg") != std::string::npos, "svg root");
    require(default_svg.find("<path") != std::string::npos, "svg path");
    require(default_svg.find("currentColor") != std::string::npos,
            "svg defaults to currentColor");
    mathwright::RenderOptions resolved = render;
    resolved.color_mode = mathwright::ColorMode::Resolved;
    resolved.rgba_color = 0x112233FFu;
    resolved.background_rgba = 0xFFFFFFFFu;
    resolved.precision_digits = 2;
    std::string resolved_svg = scene.render_svg(resolved);
    require(resolved_svg.find("currentColor") == std::string::npos,
            "resolved svg has no currentColor");
    require(resolved_svg.find("#112233") != std::string::npos, "resolved svg color");
    require(resolved_svg.find("fill=\"#ffffff\"") != std::string::npos ||
                resolved_svg.find("<rect") != std::string::npos,
            "resolved svg background");

    mathwright::RenderOptions raster = render;
    raster.color_mode = mathwright::ColorMode::Resolved;
    raster.rgba_color = 0x000000FFu;
    mathwright::RgbaImage image = scene.render_rgba(raster);
    require(image.width > 10 && image.height > 10, "rgba dimensions");
    require(image.row_stride == image.width * 4u, "rgba row stride");
    require(image.pixel_format == mathwright::PixelFormat::Rgba8, "rgba pixel format");
    require(image.color_space == mathwright::ColorSpace::Srgb, "rgba color space");
    require(!image.premultiplied, "rgba straight alpha by default");
    require(image.pixels.size() == static_cast<size_t>(image.height) * image.row_stride,
            "rgba byte count");
    bool painted = false;
    for (size_t index = 3; index < image.pixels.size(); index += 4) {
        if (image.pixels[index] != 0) {
            painted = true;
            break;
        }
    }
    require(painted, "rgba painted pixels");

    mathwright::RenderOptions raster_explicit = raster;
    raster_explicit.width_px = 120;
    raster_explicit.height_px = 80;
    raster_explicit.premultiplied = true;
    raster_explicit.background_rgba = 0xFFFFFF00u;
    mathwright::RgbaImage sized = scene.render_rgba(raster_explicit);
    require(sized.width == 120 && sized.height == 80, "explicit raster size");
    require(sized.row_stride == 120 * 4u, "explicit raster row stride");
    require(sized.premultiplied, "premultiplied raster flag");
    require(sized.pixels.size() == static_cast<size_t>(120u * 80u * 4u),
            "explicit raster byte count");

    std::vector<uint8_t> json = scene.serialize(mathwright::SceneFormat::Json);
    require(!json.empty(), "scene json");
    mathwright::Scene decoded = engine.deserialize_scene(json.data(), json.size());
    mathwright::SceneMetrics decoded_metrics = decoded.metrics();
    require(std::fabs(decoded_metrics.width - metrics.width) < 1e-9, "decoded scene width");

    std::vector<uint8_t> postcard = decoded.serialize(mathwright::SceneFormat::Postcard);
    require(postcard.size() > 8 && postcard[0] == 'M' && postcard[1] == 'W', "scene postcard");

    mathwright::DrawOptions draw;
    draw.px_per_em = 32.0;
    std::string px_commands = scene.to_commands(draw);
    require(px_commands.find("\"schema_version\":\"draw-commands/1\"") != std::string::npos,
            "draw commands schema version");
    require(px_commands.find("\"units\":\"px\"") != std::string::npos, "draw commands px units");
    require(px_commands.find("\"paint\":\"resolved\"") != std::string::npos,
            "draw commands resolved paint");
    require(px_commands.find("\"items\"") != std::string::npos, "draw commands items");
    mathwright::DrawOptions theme;
    theme.units = mathwright::DrawUnits::Em;
    theme.paint = mathwright::DrawPaint::Theme;
    theme.precision_digits = 6;
    std::string theme_commands = scene.to_commands(theme);
    require(theme_commands.find("\"units\":\"em\"") != std::string::npos, "draw commands em units");
    require(theme_commands.find("\"paint\":\"theme\"") != std::string::npos,
            "draw commands theme paint");
    require(theme_commands.find("currentColor") != std::string::npos,
            "draw commands currentColor");

    mathwright::Placeholder placeholder = engine.placeholder("\\frac{a+b}{c}");
    require(placeholder.metrics.width > 0.0 && placeholder.metrics.ascent > 0.0 &&
                placeholder.metrics.descent > 0.0,
            "placeholder metrics");
    require(placeholder.draw_commands.find("\"schema_version\":\"draw-commands/1\"") !=
                std::string::npos,
            "placeholder draw commands schema");
    require(placeholder.draw_commands.find("\"units\":\"em\"") != std::string::npos,
            "placeholder draw commands em units");
    require(placeholder.draw_commands.find("\"paint\":\"theme\"") != std::string::npos,
            "placeholder draw commands theme paint");
    require(placeholder.draw_commands.find("currentColor") != std::string::npos,
            "placeholder draw commands currentColor");
    require(placeholder.draw_commands.find("\"glyph\"") == std::string::npos &&
                placeholder.draw_commands.find("\"font\"") == std::string::npos,
            "placeholder draw commands have no glyph or font fields");

    require(scene.warnings_json().find("[") != std::string::npos, "scene warnings json");

    std::string source_regions = engine.source_regions_json("\\frac{a+b}{c} == \\sqrt{x}");
    require(source_regions.find("\"regions\"") != std::string::npos, "source regions list");
    require(source_regions.find("\"role\":\"row\"") != std::string::npos, "source region role");
    require(source_regions.find("\"bounds\"") != std::string::npos, "source region bounds");
    require(source_regions.find("\"warnings\"") != std::string::npos, "source region warnings");

    mathwright::RequestOptions mathml_request;
    mathml_request.display = true;
    mathwright::MathmlOutput mathml = engine.render_mathml("x^2", mathml_request);
    require(mathml.markup.find("<math") != std::string::npos, "mathml render");
    require(mathml.warnings_json.find("[") != std::string::npos, "mathml warnings json");

    require(mathwright::Engine::default_limits().max_input_bytes > 4, "default limits");

    std::string parse_json = engine.parse_json("x^2");
    require(parse_json.find("\"format\":\"tex\"") != std::string::npos, "parse json");
    require(parse_json.find("\"schema_version\":\"parsed-input/1\"") != std::string::npos,
            "parse schema version");
    require(engine.inspect_json("x^2").find("\"fonts\"") != std::string::npos,
            "inspect json");
    mathwright::InspectOptions inspect_filter;
    inspect_filter.sections = {"document"};
    inspect_filter.limit = 1;
    std::string filtered_inspect = engine.inspect_json("x^2", mathwright::RequestOptions{},
                                                       inspect_filter);
    require(filtered_inspect.find("\"document\"") != std::string::npos,
            "filtered inspect includes document");
    require(filtered_inspect.find("\"fonts\"") == std::string::npos,
            "filtered inspect omits fonts");
    require(filtered_inspect.find("\"pagination\"") != std::string::npos,
            "filtered inspect pagination");
    require(engine.measure_json("x^2").find("\"width\"") != std::string::npos, "measure json");
    require(engine.validate_json("\\frac{").find("\"valid\":false") != std::string::npos,
            "validate invalid");

    uint32_t text_id = engine.register_text_font("lm-text", font);
    uint32_t fallback_id = engine.register_text_font("lm-text-alt", font);
    engine.set_default_text_font(text_id);
    engine.add_text_font_fallback(fallback_id);
    std::string fonts = engine.fonts_json();
    require(fonts.find("\"schema_version\":\"fonts/1\"") != std::string::npos, "fonts schema");
    require(fonts.find("\"role\":\"math\"") != std::string::npos, "fonts math role");
    require(fonts.find("\"role\":\"text\"") != std::string::npos, "fonts text role");
    require(fonts.find("\"text_font_fallbacks\":[" + std::to_string(fallback_id) + "]") !=
                std::string::npos,
            "fonts fallback chain");
    engine.set_text_font_fallbacks({fallback_id});
    engine.clear_text_font_fallbacks();

    mathwright::Limits limits = engine.limits();
    require(limits.max_input_bytes > 4, "default input limit");
    mathwright::Limits tight = limits;
    tight.max_input_bytes = 3;
    engine.set_limits(tight);
    bool limit_thrown = false;
    try {
        (void)engine.layout("x+y+z");
    } catch (const mathwright::Error& error) {
        limit_thrown = error.status() == MW_ERR_RESOURCE_LIMIT &&
                       error.details_json().has_value() &&
                       error.details_json()->find("\"limit_name\":\"input_bytes\"") !=
                           std::string::npos;
    }
    require(limit_thrown, "resource limit error");
    engine.set_limits(limits);
    engine.clear_cache();

    mathwright::RequestOptions request_limited;
    request_limited.limits = tight;
    bool request_limit_thrown = false;
    try {
        (void)engine.layout("x+y+z", request_limited);
    } catch (const mathwright::Error& error) {
        request_limit_thrown = error.status() == MW_ERR_RESOURCE_LIMIT;
    }
    require(request_limit_thrown, "request limits override");
    require(engine.limits().max_input_bytes == limits.max_input_bytes,
            "request limits do not change engine limits");

    mathwright::Limits untrusted =
        mathwright::Engine::limits_for_profile(mathwright::LimitsProfile::Untrusted);
    require(untrusted.max_pixels < limits.max_pixels, "untrusted profile tighter");
    engine.set_limits_profile(mathwright::LimitsProfile::Untrusted);
    require(engine.limits().max_pixels == untrusted.max_pixels, "limits profile applied");
    engine.reset_limits();
    require(engine.limits().max_input_bytes == mathwright::Engine::default_limits().max_input_bytes,
            "reset limits restores defaults");

    bool error_thrown = false;
    try {
        (void)engine.layout("\\unknowncommand{x}");
    } catch (const mathwright::Error& error) {
        error_thrown = error.status() == MW_ERR_UNSUPPORTED &&
                       error.kind() == "unsupported" &&
                       error.code() == "unsupported" &&
                       error.stage() == "input" &&
                       error.format().has_value() && *error.format() == "tex" &&
                       error.offset().has_value() && *error.offset() == 0 &&
                       error.span_end().has_value() && *error.span_end() == 0 &&
                       error.line() == 1 && error.column() == 1 &&
                       error.details_json().has_value() &&
                       error.details_json()->find("\"command\":\"unknowncommand\"") !=
                           std::string::npos &&
                       std::string(error.what()).find("unsupported command") != std::string::npos;
    }
    require(error_thrown, "error status, kind, code, stage, format and message");

    bool parse_offset_ok = false;
    try {
        (void)engine.layout("\\frac{a");
    } catch (const mathwright::Error& error) {
        parse_offset_ok = error.status() == MW_ERR_PARSE &&
                          error.kind() == "parse" &&
                          error.code() == "parse" &&
                          error.stage() == "input" &&
                          error.format().has_value() && *error.format() == "tex" &&
                          error.offset().has_value() && *error.offset() == 5 &&
                          error.span_end().has_value() && *error.span_end() == 5 &&
                          error.line() == 1 && error.column() == 6;
    }
    require(parse_offset_ok, "parse error offset");

    std::cout << "cpp-smoke: ok\n";
}

} // namespace

int main(int argc, char** argv) {
    try {
        run(argc > 1 ? argv[1] : "fonts/latinmodern-math.otf");
        return 0;
    } catch (const std::exception& error) {
        std::cerr << "cpp-smoke: " << error.what() << "\n";
        return 1;
    }
}
