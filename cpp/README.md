# Mathwright C++ host

Header-only C++17 RAII wrapper for the Mathwright C ABI.

## Layout

- `include/mathwright.hpp`: `mathwright::Engine`, `mathwright::Scene`, `mathwright::Error`, options and result types.
- `cmake/MathwrightConfig.cmake`: `find_package(Mathwright CONFIG REQUIRED)` and `Mathwright::mathwright`.
- `pkgconfig/mathwright.pc.in`: installed `pkg-config` metadata.
- `tests/`: CMake and Meson smoke projects.

## 0.6.0 ABI notes

The wrapper fills every option struct through its C ABI init function (`mw_engine_options_init`, `mw_request_options_init`, `mw_render_options_init`, `mw_draw_options_init`, `mw_inspection_filter_init`, `mw_trace_filter_init`), so callers never set `struct_size` or flag bits by hand.

- `RequestOptions` carries `format` (TeX by default, `"auto"` only when explicit), `display`, request-scoped `preamble` and request-scoped `limits`.
- `RenderOptions` covers color mode, background, precision, explicit raster size, premultiplied alpha and viewport.
- SVG defaults to `currentColor`.
- Raster output requires `ColorMode::Resolved`.
- `DrawOptions` covers pixel/em units, resolved/theme paint, viewport, culling and precision.
- `InspectOptions` adds section, depth and pagination filtering.
- `LimitsProfile` selects the `default` and `untrusted` profiles, and `Limits` still exposes get/set/default/reset snapshots.
- `Scene` exposes `warnings_json()`, `trace_json()`, `hit_test()` and `selection_rects_json()`.
- `Engine` exposes text font fallback operations, `fonts_json()`, MathML markup with warnings (`MathmlOutput`) and request-based parse, validate, inspect, measure, layout and MathML calls.
- `Error` carries `status()`, `code()`, `kind()`, `stage()`, `offset()`, `span_end()`, `format()`, `path()`, `details_json()`, `line()` and `column()`.
- `mw_engine_take_warnings_json` and `mw_layout_options_t` were removed in 0.6.0.
- Warnings are returned with scenes and MathML results.

`MW_ABI_VERSION` stays at `1` for the 0.6.0 contract reset.
Because 0.5.0 prebuilt libraries used the same version number and SONAME, host code should verify the linked library through `mathwright::version()` or `capabilities_json()` (`engine_version`) instead of trusting the ABI number alone.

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
}
```

## Prebuilt archive

Release archives unpack to a prefix with headers, shared libraries, CMake package, `mathwright.pc`
and bundled Latin Modern fonts.

Linux x64 and arm64 ship `libmathwright_ffi.so.1` with a `libmathwright_ffi.so` symlink, macOS uses
`@rpath/libmathwright_ffi.dylib`, and OHOS uses unversioned `libmathwright_ffi.so`.

```cmake
find_package(Mathwright 0.4 CONFIG REQUIRED)
target_link_libraries(math_demo PRIVATE Mathwright::mathwright)
```

```sh
tar -xzf mathwright-0.6.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.6.0-linux-x64"
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_PREFIX_PATH="$PREFIX"
cmake --build build
```

`MathwrightConfig.cmake` also exports `Mathwright_FONTS_DIR`.
Packages ship only shared libraries and Windows import libraries.
The first release supports Linux x64/arm64, Windows x64, macOS x64/arm64 and OpenHarmony arm64/x64.

## Build the native library from source

```sh
cargo build --release -p mathwright-ffi
```

## Source-tree CMake consumer

```sh
MATHWRIGHT=/path/to/mathwright
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release \
  -DMathwright_DIR="$MATHWRIGHT/cpp/cmake" \
  -DMATHWRIGHT_ROOT="$MATHWRIGHT"
cmake --build build
```

## Run the smoke project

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

See the [C ABI and C++ how-to](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) for error codes, memory rules and Meson consumer setup.
