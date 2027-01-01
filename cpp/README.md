# Mathwright C++ host

Header-only C++17 RAII wrapper for the Mathwright C ABI.

Include `include/mathwright.hpp` to use `mathwright::Engine`, `mathwright::Scene`, `mathwright::Error`, option types and rendering helpers.
The wrapper fills option structs through the C ABI init functions, so callers never set `struct_size` or flag bits by hand.

[C ABI and C++ how-to](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/)

## Package layout

- `include/mathwright.hpp`: C++17 RAII wrapper and result types.
- `cmake/MathwrightConfig.cmake`: `find_package(Mathwright CONFIG REQUIRED)` and `Mathwright::mathwright`.
- `pkgconfig/mathwright.pc.in`: installed `pkg-config` metadata.
- `tests/`: CMake and Meson smoke projects.

## Usage

```cpp
#include <mathwright.hpp>

int main() {
    mathwright::Engine engine;
    auto font = read_font("latinmodern-math.otf");
    auto math_id = engine.register_font("latinmodern", font);
    engine.set_default_math_font(math_id);

    mathwright::RequestOptions request;
    request.display = true;
    request.preamble = R"(\newcommand{\R}{\mathbb{R}})";
    mathwright::Scene scene = engine.layout(R"(\frac{a+b}{c})", request);

    mathwright::RenderOptions svg;
    svg.px_per_em = 32.0;
    svg.color_mode = mathwright::ColorMode::Current;
    std::string markup = scene.render_svg(svg);

    mathwright::DrawOptions draw;
    draw.units = mathwright::DrawUnits::Em;
    draw.paint = mathwright::DrawPaint::Theme;
    std::string commands = scene.to_commands(draw);

    mathwright::Placeholder placeholder = engine.placeholder(R"(\frac{a+b}{c})");
    std::string em_theme_commands = placeholder.draw_commands;
}
```

`Engine::placeholder` composes layout metrics with `em`/`theme` draw commands and introduces no new wire schema.
Use it when a host paragraph engine needs a baseline-aligned vector box with no font dependency at paint time.

| Area | Wrapper support |
|---|---|
| Requests | `format` defaulting to TeX, `display`, `wrap_width`, `wrap_align`, `preamble`, limits override and `InspectOptions` filters |
| Rendering | `RenderOptions`, `SvgOptions`, `RgbaOptions`, `DrawOptions`, `Scene` render helpers and `warnings_json()` |
| Engine | Font registration, text fallback chains, `fonts_json()`, limits and profiles, capabilities, MathML output, `placeholder()`, `source_regions_json()` and request-based parse, validate, inspect, measure, layout and MathML calls |
| Errors | `Error` exposes `status()`, `code()`, `kind()`, `stage()`, `offset()`, `span_end()`, `format()`, `path()`, `details_json()`, `line()` and `column()` |

SVG defaults to `currentColor`, while raster output requires `ColorMode::Resolved`.
Warnings return with Scenes and MathML results instead of engine-global state.

## Prebuilt archives

GitHub Releases provide archives for Linux x64 and arm64, Windows x64, macOS x64 and arm64, and OpenHarmony arm64 and x64.
Each archive contains headers, shared libraries, the CMake package, `mathwright.pc` and bundled Latin Modern fonts.
Linux ships `libmathwright_ffi.so.1` with a `libmathwright_ffi.so` symlink, macOS uses `@rpath/libmathwright_ffi.dylib`, Windows ships its import library, and OpenHarmony uses `libmathwright_ffi.so`.

```cmake
find_package(Mathwright CONFIG REQUIRED)
target_link_libraries(math_demo PRIVATE Mathwright::mathwright)
```

Extract and build a consumer against a Linux archive:

```sh
tar -xzf mathwright-0.13.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.13.0-linux-x64"
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_PREFIX_PATH="$PREFIX"
cmake --build build
```

`MathwrightConfig.cmake` also exports `Mathwright_FONTS_DIR`.

## Build or test from source

Build the native library:

```sh
cargo build --release -p mathwright-ffi
```

Build a consumer against the source tree:

```sh
MATHWRIGHT=/path/to/mathwright
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release \
  -DMathwright_DIR="$MATHWRIGHT/cpp/cmake" \
  -DMATHWRIGHT_ROOT="$MATHWRIGHT"
cmake --build build
```

Run the CMake and Meson smoke projects against an installed prefix:

```sh
cmake -S cpp/tests -B build/cpp-smoke \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_PREFIX_PATH="$PREFIX"
cmake --build build/cpp-smoke
./build/cpp-smoke/mathwright_cpp_smoke "$PREFIX/share/mathwright/fonts/latinmodern-math.otf"
```

```sh
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" \
  meson setup build/cpp-meson cpp/tests
meson compile -C build/cpp-meson
./build/cpp-meson/mathwright_cpp_smoke "$PREFIX/share/mathwright/fonts/latinmodern-math.otf"
```

See the [C ABI and C++ how-to](https://lipen.github.io/mathwright/docs/how-to/embed-in-cpp/) for error codes, memory rules and Meson consumer setup.
