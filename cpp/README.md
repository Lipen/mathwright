# Mathwright C++ host

Header-only C++17 RAII wrapper for the Mathwright C ABI.

## Layout

- `include/mathwright.hpp`: `mathwright::Engine`, `mathwright::Scene`, `mathwright::Error`, options and result types.
- `cmake/MathwrightConfig.cmake`: `find_package(Mathwright CONFIG REQUIRED)` and `Mathwright::mathwright`.
- `pkgconfig/mathwright.pc.in`: installed `pkg-config` metadata.
- `tests/`: CMake and Meson smoke projects.

## Prebuilt archive

Release archives unpack to a prefix with headers, shared libraries, CMake package, `mathwright.pc` and bundled Latin Modern fonts.
Linux x64 and arm64 ship `libmathwright_ffi.so.1` with a `libmathwright_ffi.so` symlink, macOS uses `@rpath/libmathwright_ffi.dylib`, and OHOS uses unversioned `libmathwright_ffi.so`.

```cmake
find_package(Mathwright 0.4 CONFIG REQUIRED)
target_link_libraries(math_demo PRIVATE Mathwright::mathwright)
```

```sh
tar -xzf mathwright-0.4.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.4.0-linux-x64"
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
