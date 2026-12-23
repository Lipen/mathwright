---
title: "Как встроить Mathwright в C++?"
description: "Используйте header-only C++-обёртку с RAII-типами и исключениями и подключайте её через CMake или Meson."
---

Заголовочный файл `cpp/include/mathwright.hpp` является RAII-обёрткой над [C ABI](../embed-via-c-abi/).
Сначала соберите `mathwright-ffi` по инструкции из [руководства по C ABI](../embed-via-c-abi/), затем подключите обёртку в C++17-проекте.

## C++ API

Классы `mathwright::Engine` и `mathwright::Scene` владеют нативными дескрипторами, а ошибки выбрасывают `mathwright::Error` со `status()`, `code()`, `kind()`, `stage()`, `what()`, `format()`, `path()`, `details_json()` и необязательным байтовым `offset()` из структурированного снимка C ABI.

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

`Engine::layout` возвращает `Scene`, который можно переиспользовать для нескольких отрисовок, а `Engine::render_svg`, `Engine::render_rgba` и `Engine::to_commands` дают однострочные обёртки над вёрсткой.
`Engine::limits()` возвращает типизированный снимок `mathwright::Limits`, а `Engine::set_limits` принимает ту же структуру.
`Engine::set_preamble(std::string_view)` компилирует и атомарно заменяет активную TeX-преамбулу, а пустой view очищает её.

Smoke-тест в `cpp/tests/main.cpp` проверяет вёрстку, SVG, RGBA, сериализацию, лимиты и обработку ошибок.

## Добавьте библиотеку в CMake-проект

В каталоге `cpp/cmake/` лежит package config для `find_package(Mathwright CONFIG REQUIRED)`.
Импортированная цель `Mathwright::mathwright` экспортирует include-каталог, библиотеку и системные зависимости.

```cmake
cmake_minimum_required(VERSION 3.20)
project(math_demo LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
find_package(Mathwright CONFIG REQUIRED)

add_executable(math_demo main.cpp)
target_link_libraries(math_demo PRIVATE Mathwright::mathwright)
```

Соберите библиотеку и настройте потребитель:

```sh
cargo build --release -p mathwright-ffi
MATHWRIGHT=/path/to/mathwright
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release \
  -DMathwright_DIR="$MATHWRIGHT/cpp/cmake" \
  -DMATHWRIGHT_ROOT="$MATHWRIGHT"
cmake --build build
```

`Mathwright_DIR` указывает на каталог `cpp/cmake/`, а `MATHWRIGHT_ROOT` на репозиторий или install prefix.
Переменная `MATHWRIGHT_LIBRARY` переопределяет поиск библиотеки для произвольного каталога сборки или статического архива.
В репозитории есть готовый smoke-проект в `cpp/tests/CMakeLists.txt`.

## Добавьте библиотеку в Meson-проект

Meson может использовать `cpp.find_library` и `declare_dependency` с тем же include-каталогом и библиотекой.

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

Соберите библиотеку и настройте потребитель:

```sh
cargo build --release -p mathwright-ffi
meson setup build --buildtype=release
meson compile -C build
```

В репозитории есть готовый smoke-проект в `cpp/tests/meson.build` с опцией `mathwright_root`.
