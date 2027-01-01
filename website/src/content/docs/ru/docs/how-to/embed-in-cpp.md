---
title: "Как встроить Mathwright в C++?"
description: "Используйте заголовочную C++-обёртку с RAII-типами и исключениями и подключайте её через CMake или Meson."
---

Заголовочный файл `cpp/include/mathwright.hpp` является RAII-обёрткой над [C ABI 0.6.0](../embed-via-c-abi/).
Готовые архивы уже содержат заголовки, shared-библиотеку, CMake package, `mathwright.pc` и встроенные шрифты.
Либо соберите `mathwright-ffi` из исходников по инструкции из [руководства по C ABI](../embed-via-c-abi/).

## C++ API

Классы `mathwright::Engine` и `mathwright::Scene` владеют нативными дескрипторами, а ошибки выбрасывают `mathwright::Error` со `status()`, `code()`, `kind()`, `stage()`, `what()`, `format()`, `path()`, `details_json()`, данными span, строкой и колонкой из структурированного снимка C ABI.
Обёртка инициализирует каждую опционную структуру C через её `mw_*_init`, поэтому вызывающим не нужно нулевое заполнение структуры без `struct_size`.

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

    mathwright::RequestOptions display;
    display.display = true;
    mathwright::Scene scene = engine.layout("\\frac{a+b}{c}", display);
    return scene.render_svg({}).empty() ? 1 : 0;
}
```

`Engine::layout` возвращает `Scene`, который можно переиспользовать для нескольких отрисовок, а `Engine::render_svg`, `Engine::render_rgba` и `Engine::to_commands` дают однострочные обёртки над вёрсткой.
`RequestOptions` несёт `format`, `display`, `wrap_width`, `wrap_align`, `preamble` и лимиты на вызов, а `InspectOptions` несёт `sections`, `depth`, `limit` и `offset`. Поля переноса применяются только к операциям с вёрсткой.
`Scene::warnings_json()` возвращает предупреждения вёрстки, а `Scene::to_commands(options)` возвращает `draw-commands/1`.
`Engine::placeholder(input, request)` собирает метрики вёрстки с draw commands в `em`/`theme` в `mathwright::Placeholder` для host-controlled абзаца без новой wire-схемы.
`Engine::limits()` возвращает типизированный снимок `mathwright::Limits`, `Engine::set_limits` принимает ту же структуру, а `set_limits_profile` или `limits_for_profile` выбирают `default` или `untrusted`.
`Engine::add_text_font_fallback`, `set_text_font_fallbacks`, `clear_text_font_fallbacks` и `fonts_json` управляют текстовым fallback и отчётом о шрифтах.
`Engine::set_preamble(std::string_view)` компилирует и атомарно заменяет engine-scoped TeX-преамбулу, а пустой view очищает её.
`mathwright::version()` и `mathwright::abi_version()` выставляют версии пакета и ABI для проверки совместимости с 0.6.0.

Smoke-тест в `cpp/tests/main.cpp` проверяет версию и capabilities, вёрстку, работу преамбулы, SVG, RGBA, draw commands, профили лимитов, сериализацию и обработку ошибок.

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

Настройте потребитель против готового архива:

```sh
tar -xzf mathwright-0.12.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.12.0-linux-x64"
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_PREFIX_PATH="$PREFIX"
cmake --build build
```

Установленный config находит заголовки, shared-библиотеку и `Mathwright_FONTS_DIR` относительно префикса.
Для исходного дерева соберите `cargo build --release -p mathwright-ffi` и передайте `-DMathwright_DIR="$PWD/cpp/cmake" -DMATHWRIGHT_ROOT="$PWD"`.
Переменная `MATHWRIGHT_LIBRARY` переопределяет поиск библиотеки для произвольного каталога сборки.
В репозитории есть готовый smoke-проект в `cpp/tests/CMakeLists.txt`.

## Добавьте библиотеку в Meson-проект

Используйте `pkg-config` из распакованного префикса архива.

```meson
project('math_demo', 'cpp', default_options: ['cpp_std=c++17'])

deps = [dependency('threads'), dependency('mathwright')]

executable('math_demo', 'main.cpp', dependencies: deps)
```

```sh
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" meson setup build --buildtype=release
meson compile -C build
```

В репозитории есть готовый smoke-проект в `cpp/tests/meson.build`.
Передача `-Dmathwright_root="$PREFIX"` выбирает явный поиск заголовков и библиотеки вместо `pkg-config`.
CMake из исходного дерева остаётся поддерживаемым, а готовые архивы являются рекомендуемым путём для Meson.
