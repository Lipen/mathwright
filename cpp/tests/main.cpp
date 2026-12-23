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
    mathwright::EngineOptions engine_options;
    engine_options.max_cache_entries = 16;
    mathwright::Engine engine(engine_options);

    uint32_t font_id = engine.register_font("lm-math", font);
    engine.set_default_math_font(font_id);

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

    mathwright::LayoutOptions display;
    display.display = true;
    mathwright::Scene scene = engine.layout("\\frac{a+b}{c} = \\sqrt{x^2 + y^2}", display);
    mathwright::SceneMetrics metrics = scene.metrics();
    require(metrics.width > 1.0, "layout width");
    require(metrics.ascent > 0.5, "layout ascent");
    require(metrics.descent > 0.1, "layout descent");
    require(scene.item_count() >= 3, "scene item count");

    mathwright::RenderOptions render;
    render.px_per_em = 32.0;
    std::string svg = scene.render_svg(render);
    require(svg.find("<svg") != std::string::npos, "svg root");
    require(svg.find("<path") != std::string::npos, "svg path");

    mathwright::RgbaImage image = scene.render_rgba(render);
    require(image.width > 10 && image.height > 10, "rgba dimensions");
    require(image.pixels.size() == static_cast<size_t>(image.width) * image.height * 4u,
            "rgba byte count");
    bool painted = false;
    for (size_t index = 3; index < image.pixels.size(); index += 4) {
        if (image.pixels[index] != 0) {
            painted = true;
            break;
        }
    }
    require(painted, "rgba painted pixels");

    std::vector<uint8_t> json = scene.serialize(mathwright::SceneFormat::Json);
    require(!json.empty(), "scene json");
    mathwright::Scene decoded = engine.deserialize_scene(json.data(), json.size());
    mathwright::SceneMetrics decoded_metrics = decoded.metrics();
    require(std::fabs(decoded_metrics.width - metrics.width) < 1e-9, "decoded scene width");

    std::vector<uint8_t> postcard = decoded.serialize(mathwright::SceneFormat::Postcard);
    require(postcard.size() > 8 && postcard[0] == 'M' && postcard[1] == 'W', "scene postcard");

    std::string commands = scene.to_commands(render);
    require(commands.find("\"items\"") != std::string::npos, "canvas commands");
    require(commands.find("\"schemaVersion\":\"draw-commands/1\"") != std::string::npos,
            "canvas commands schema version");
    mathwright::Scene format_scene = engine.layout("\\frac{a}{b}", "tex", display);
    require(format_scene.metrics().width > 0.1, "format-aware layout");
    require(engine.render_mathml("tex", "x^2").find("<math") != std::string::npos,
            "mathml render");
    require(engine.take_warnings_json().find("[") != std::string::npos, "warnings json");
    require(mathwright::Engine::default_limits().max_input_bytes > 4, "default limits");

    std::string capabilities = engine.capabilities_json();
    require(capabilities.find("\"schema_version\":\"capabilities/1\"") != std::string::npos,
            "capabilities schema");
    require(capabilities.find("\"host\":\"c-abi\"") != std::string::npos, "capabilities host");

    require(engine.parse_json("tex", "x^2").find("\"format\":\"tex\"") != std::string::npos,
            "parse json");
    require(engine.inspect_json("tex", "x^2").find("\"font_metrics\"") != std::string::npos,
            "inspect json");
    require(engine.measure_json("tex", "x^2").find("\"width\"") != std::string::npos,
            "measure json");
    require(engine.validate_json("tex", "\\frac{").find("\"valid\":false") != std::string::npos,
            "validate invalid");

    mathwright::Limits limits = engine.limits();
    require(limits.max_input_bytes > 4, "default input limit");
    mathwright::Limits tight = limits;
    tight.max_input_bytes = 3;
    engine.set_limits(tight);
    bool limit_thrown = false;
    try {
        (void)engine.layout("x+y+z");
    } catch (const mathwright::Error& error) {
        limit_thrown = error.status() == MW_ERR_RESOURCE_LIMIT;
    }
    require(limit_thrown, "resource limit error");
    engine.set_limits(limits);
    engine.clear_cache();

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
                       error.details_json().has_value() &&
                       error.details_json()->find("unknowncommand") != std::string::npos &&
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
                          error.offset().has_value() &&
                          *error.offset() == 5;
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
