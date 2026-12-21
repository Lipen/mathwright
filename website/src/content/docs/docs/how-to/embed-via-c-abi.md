---
title: "How to embed Mathwright through the C ABI?"
description: "Build the Mathwright staticlib or cdylib and use the generated C header or header-only C++ API with CMake or Meson."
---

The `mathwright-ffi` crate builds a `staticlib` and `cdylib` and generates `include/mathwright.h` with cbindgen.
The header is committed and verified in CI.

## Build the library

```sh
cargo build --release -p mathwright-ffi
```

Artifacts are `libmathwright_ffi.so` and `libmathwright_ffi.a` on Linux and `mathwright_ffi.dll` or `.lib` on Windows. `build.rs` writes `include/mathwright.h` during the build.
Run `git diff --exit-code include/mathwright.h` to detect header drift.

## Minimal C program

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    mw_engine_options_t engine_opts = { sizeof(engine_opts), 0, 0 };
    mw_engine_t *engine = mw_engine_create(&engine_opts);
    if (!engine) return 2;

    FILE *file = fopen("fonts/latinmodern-math.otf", "rb");
    if (!file) {
        mw_engine_destroy(engine);
        return 2;
    }
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    rewind(file);
    uint8_t *font = malloc((size_t)size);
    fread(font, 1, (size_t)size, file);
    fclose(file);

    uint32_t id = 0;
    mw_status status = mw_engine_register_font(engine, "lm-math", font, (size_t)size, &id);
    if (status != MW_OK) {
        fprintf(stderr, "%s\n", mw_last_error());
        return 1;
    }
    mw_engine_set_default_math_font(engine, id);

    mw_layout_options_t layout = { sizeof(layout), MW_LAYOUT_DISPLAY };
    mw_scene_t *scene = NULL;
    status = mw_engine_layout(engine, "\\frac{a+b}{c}", &layout, &scene);
    if (status != MW_OK) {
        fprintf(stderr, "%s\n", mw_last_error());
        return 1;
    }

    mw_render_options_t render = { sizeof(render), 32.0, 0x000000FFu };
    char *svg = NULL;
    if (mw_render_svg(scene, &render, &svg) == MW_OK) {
        printf("%s", svg);
        mw_buf_free((uint8_t *)svg, strlen(svg) + 1);
    }

    mw_scene_destroy(scene);
    free(font);
    mw_engine_destroy(engine);
    return 0;
}
```

Compile and run it against the built library.

```sh
cc -std=gnu11 -I include ffi-tests/main.c \
  -L target/debug -lmathwright_ffi -Wl,-rpath,"$PWD/target/debug" \
  -lm -ldl -lpthread -o ffi-smoke
./ffi-smoke
```

## C++ API

The header-only `cpp/include/mathwright.hpp` wraps the C ABI with RAII types and exceptions.
The `mathwright::Engine` and `mathwright::Scene` classes own native handles, and failures throw `mathwright::Error` with numeric `status()`, `kind()` and optional byte `offset()` plus the C ABI message.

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

Build the library and configure the consumer:

```sh
cargo build --release -p mathwright-ffi
MATHWRIGHT=/path/to/mathwright
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release \
  -DMathwright_DIR="$MATHWRIGHT/cpp/cmake" \
  -DMATHWRIGHT_ROOT="$MATHWRIGHT"
cmake --build build
```

`Mathwright_DIR` points to the `cpp/cmake/` directory and `MATHWRIGHT_ROOT` points to the repository or install prefix.
Set `MATHWRIGHT_LIBRARY` to override library discovery for a custom build directory or static archive.
The repository includes a complete smoke project in `cpp/tests/CMakeLists.txt`.

## Add the library to a Meson project

Meson can use `cpp.find_library` and `declare_dependency` with the same include directory and library.

```meson
project('math_demo', 'cpp', default_options: ['cpp_std=c++17'])

mathwright_root = '/path/to/mathwright'
cpp = meson.get_compiler('cpp')

deps = [dependency('threads')]
if host_machine.system() == 'linux'
  deps += cpp.find_library('m')
  deps += cpp.find_library('dl')
endif
deps += cpp.find_library('mathwright_ffi', dirs: [
  mathwright_root / 'target' / 'release',
  mathwright_root / 'target' / 'debug',
])

executable('math_demo', 'main.cpp',
  include_directories: include_directories(
    mathwright_root / 'include',
    mathwright_root / 'cpp' / 'include',
  ),
  dependencies: deps)
```

Build the library and configure the consumer:

```sh
cargo build --release -p mathwright-ffi
meson setup build --buildtype=release
meson compile -C build
```

The repository includes a complete smoke project in `cpp/tests/meson.build` with a `mathwright_root` option.

## Memory rules

Input font bytes are copied during `mw_engine_register_font`, so the caller may free them right after the call returns.
Buffers returned through `uint8_t **out` or `char **out` are owned by the library and released with `mw_buf_free(pointer, len)`.
Pass the exact length returned through `out_len` for byte buffers, and `strlen(svg) + 1` for NUL-terminated SVG strings.
Scenes are released with `mw_scene_destroy` and engines with `mw_engine_destroy`.

## Option structs and ABI evolution

Every option struct starts with `struct_size`.
New fields are appended and callers pass their struct size.
Fields beyond `struct_size` are ignored, so older callers keep working after a minor upgrade. `mw_engine_options_t.abi_version` of zero accepts the current ABI version. `mw_abi_version()` and `mw_version_string()` report version numbers.

## Threading and panics

`mw_engine_t` may be shared across threads because access is serialized internally. `mw_scene_t` is immutable and can be rendered from many threads at once. `mw_last_error()` returns a thread-local string valid until the next FFI call on that thread.
Every entry point catches Rust panics and returns `MW_ERR_INTERNAL` with an error message.

## Status codes

| Status | Meaning |
|---|---|
| `MW_OK` | Success |
| `MW_ERR_INVALID_ARGUMENT` | Null pointer or malformed option |
| `MW_ERR_PARSE` | TeX syntax error |
| `MW_ERR_UNSUPPORTED` | Unsupported command or environment |
| `MW_ERR_MISSING_GLYPH` | Missing math glyph |
| `MW_ERR_FONT` | Font registration or table error |
| `MW_ERR_RESOURCE_LIMIT` | Limit exceeded |
| `MW_ERR_SCENE` | Scene serialization error |
| `MW_ERR_RENDER` | Backend render error |
| `MW_ERR_INTERNAL` | Internal error or caught panic |
| `MW_ERR_IR` | Math IR validation or conversion error |
| `MW_ERR_FRONTEND` | Input frontend format or schema error |
