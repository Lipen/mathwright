---
title: "How to embed Mathwright in C++"
description: "Use the header-only C++ wrapper with RAII types and exceptions, then link it through CMake or Meson."
---

The header-only `cpp/include/mathwright.hpp` wraps the [C ABI](../embed-via-c-abi/) with RAII types and exceptions.
Prebuilt archives already include the headers, shared library, CMake package, `mathwright.pc` and bundled fonts.
Alternatively build `mathwright-ffi` from source as described in the [C ABI guide](../embed-via-c-abi/).

## C++ API

The `mathwright::Engine` and `mathwright::Scene` classes own native handles, and failures throw `mathwright::Error` with `status()`, `code()`, `kind()`, `stage()`, `what()`, `format()`, `path()`, `details_json()` and optional byte `offset()` read from the structured C ABI snapshot.

```cpp
#include <mathwright.hpp>
#include <fstream>
#include <iterator>
#include <vector>

int main() {
    std::ifstream file("fonts/latinmodern-math.otf", std::ios::binary);
    std::vector<uint8_t> font((std::istreambuf_iterator<char>(file)), {});
    mathwright::Engine engine;
    engine.set_default_math_font(engine.register_font("lm-math", font));

    mathwright::LayoutOptions display;
    display.display = true;
    mathwright::Scene scene = engine.layout("\\frac{a+b}{c}", display);
    return scene.render_svg({}).empty() ? 1 : 0;
}
```

`Engine::layout` returns a `Scene` that can be reused for several renders, while `Engine::render_svg`, `Engine::render_rgba` and `Engine::to_commands` provide one-call convenience over layout.
`Engine::limits()` returns a typed `mathwright::Limits` snapshot and `Engine::set_limits` accepts the same struct.
`Engine::set_preamble(std::string_view)` compiles and atomically replaces the active TeX preamble, while an empty view clears it.

The smoke test in `cpp/tests/main.cpp` covers layout, SVG, RGBA, serialization, limits and error handling.

## Add the library to a CMake project

`cpp/cmake/` contains a package config for `find_package(Mathwright CONFIG REQUIRED)`.
The imported target `Mathwright::mathwright` exports include directories, the library and required system libraries.

```cmake
cmake_minimum_required(VERSION 3.20)
project(math_demo LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
find_package(Mathwright CONFIG REQUIRED)

add_executable(math_demo main.cpp)
target_link_libraries(math_demo PRIVATE Mathwright::mathwright)
```

Configure a consumer against a prebuilt archive:

```sh
tar -xzf mathwright-0.4.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.4.0-linux-x64"
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_PREFIX_PATH="$PREFIX"
cmake --build build
```

The installed config finds headers, the shared library and `Mathwright_FONTS_DIR` relative to the prefix.
For the source tree, build `cargo build --release -p mathwright-ffi` and pass `-DMathwright_DIR="$PWD/cpp/cmake" -DMATHWRIGHT_ROOT="$PWD"`.
Set `MATHWRIGHT_LIBRARY` to override library discovery for a custom build directory.
The repository includes a complete smoke project in `cpp/tests/CMakeLists.txt`.

## Add the library to a Meson project

Use `pkg-config` from the unpacked archive prefix.

```meson
project('math_demo', 'cpp', default_options: ['cpp_std=c++17'])

deps = [dependency('threads'), dependency('mathwright')]

executable('math_demo', 'main.cpp', dependencies: deps)
```

```sh
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" meson setup build --buildtype=release
meson compile -C build
```

The repository includes a complete smoke project in `cpp/tests/meson.build`.
Passing `-Dmathwright_root="$PREFIX"` selects explicit include and library discovery instead of `pkg-config`.
Source-tree CMake remains supported, while prebuilt archives are the recommended Meson path.
