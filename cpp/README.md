# Mathwright C++ host

Header-only C++17 RAII wrapper for the Mathwright C ABI.

## Layout

- `include/mathwright.hpp`: `mathwright::Engine`, `mathwright::Scene`, `mathwright::Error`, options and result types.
- `cmake/MathwrightConfig.cmake`: `find_package(Mathwright CONFIG REQUIRED)` and `Mathwright::mathwright`.
- `tests/`: CMake and Meson smoke projects.

## Build the native library

```sh
cargo build --release -p mathwright-ffi
```

## CMake consumer

```cmake
find_package(Mathwright 0.4 CONFIG REQUIRED)
target_link_libraries(math_demo PRIVATE Mathwright::mathwright)
```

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
  -DMathwright_DIR="$PWD/cpp/cmake" \
  -DMATHWRIGHT_ROOT="$PWD"
cmake --build build/cpp-smoke
./build/cpp-smoke/mathwright_cpp_smoke fonts/latinmodern-math.otf
```

```sh
meson setup build/cpp-meson cpp/tests -Dmathwright_root="$PWD"
meson compile -C build/cpp-meson
./build/cpp-meson/mathwright_cpp_smoke fonts/latinmodern-math.otf
```

See the [C ABI and C++ how-to](https://lipen.github.io/mathwright/docs/how-to/embed-via-c-abi/) for error codes, memory rules and Meson consumer setup.
