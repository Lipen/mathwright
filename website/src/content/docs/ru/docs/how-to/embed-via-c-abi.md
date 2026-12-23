---
title: "Как встроить Mathwright через C ABI?"
description: "Соберите staticlib или cdylib Mathwright и вызывайте его из C через сгенерированный заголовок."
---

Крейт `mathwright-ffi` собирает `staticlib` и `cdylib` и генерирует `include/mathwright.h` через cbindgen.
Заголовок хранится в репозитории и проверяется в CI.
Для header-only C++-обёртки с RAII-типами и поддержкой CMake и Meson смотрите [Встроить в C++](../embed-in-cpp/).

## Соберите библиотеку

```sh
cargo build --release -p mathwright-ffi
```

В Linux получаются `libmathwright_ffi.so` и `libmathwright_ffi.a`, в Windows: `mathwright_ffi.dll` или `.lib`.
Во время сборки `build.rs` записывает `include/mathwright.h`.
Запустите `git diff --exit-code include/mathwright.h`, чтобы заметить расхождение заголовка с кодом.

## Готовые пакеты

GitHub Releases поставляют архивы shared-библиотек для Linux x64, Windows x64, macOS x64/arm64 и OpenHarmony arm64/x64.
Linux arm64/musl, C ABI-архивы Android/iOS, staticlib, manifest, SBOM и signing сознательно исключены из первой волны готовых пакетов.
Каждый архив содержит `include/mathwright.h`, `include/mathwright.hpp`, shared-библиотеку, `lib/cmake/Mathwright`, `lib/pkgconfig/mathwright.pc`, шрифты Latin Modern Math и Roman, а также лицензии проекта и шрифтов.
Linux x64 поставляет `libmathwright_ffi.so.1` с symlink `libmathwright_ffi.so`, macOS использует `@rpath/libmathwright_ffi.dylib`, а OHOS использует неверсионированную `libmathwright_ffi.so`.

```sh
tar -xzf mathwright-0.4.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.4.0-linux-x64"
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" pkg-config --cflags --libs mathwright
```

`Mathwright::mathwright` из CMake и `dependency('mathwright')` из Meson используют установленный префикс без Rust.
Архив также содержит `share/mathwright/fonts/latinmodern-math.otf` и `share/mathwright/fonts/lmroman10-regular.otf` для явной регистрации.

## Минимальная программа на C

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void print_error(void) {
    const mw_error_info_t *info = mw_last_error_info();
    if (info != NULL && info->message != NULL) {
        fprintf(stderr, "%s\n", info->message);
    }
}

int main(void) {
    mw_engine_options_t engine_opts = {0};
    engine_opts.struct_size = sizeof(engine_opts);
    engine_opts.abi_version = MW_ABI_VERSION;
    engine_opts.flags = MW_ENGINE_AUTO_DEFAULT_FONTS;
    mw_engine_t *engine = NULL;
    mw_status status = mw_engine_create(&engine_opts, &engine);
    if (status != MW_OK) {
        print_error();
        return 1;
    }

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
    status = mw_engine_register_font(engine, "lm-math", font, (size_t)size, &id);
    if (status != MW_OK) {
        print_error();
        mw_engine_destroy(engine);
        free(font);
        return 1;
    }

    mw_layout_options_t layout = {0};
    layout.struct_size = sizeof(layout);
    layout.flags = MW_LAYOUT_DISPLAY;
    const char *tex = "\\frac{a+b}{c}";
    mw_scene_t *scene = NULL;
    status = mw_engine_layout_input(
        engine, "tex", (const uint8_t *)tex, strlen(tex), &layout, &scene);
    if (status != MW_OK) {
        print_error();
        mw_engine_destroy(engine);
        free(font);
        return 1;
    }

    mw_render_options_t render = {0};
    render.struct_size = sizeof(render);
    render.px_per_em = 32.0;
    render.rgba_color = 0x000000FFu;
    mw_buffer_t svg = {0};
    if (mw_render_svg(scene, &render, &svg) == MW_OK) {
        fwrite(svg.data, 1, svg.len, stdout);
        mw_buf_free(svg.data, svg.len);
    }

    mw_scene_destroy(scene);
    free(font);
    mw_engine_destroy(engine);
    return 0;
}
```

Соберите и запустите программу с собранной библиотекой.

```sh
cc -std=gnu11 -I include ffi-tests/main.c \
  -L target/debug -lmathwright_ffi -Wl,-rpath,"$PWD/target/debug" \
  -lm -ldl -lpthread -o ffi-smoke
./ffi-smoke
```

## Текстовые шрифты и значения по умолчанию

`mw_engine_register_font` регистрирует math-шрифт, а `mw_engine_register_text_font` регистрирует text-шрифт для `\text{}`.
`mw_engine_set_default_math_font` и `mw_engine_set_default_text_font` выбирают явные значения по умолчанию.
`MW_ENGINE_AUTO_DEFAULT_FONTS` в `mw_engine_options_t.flags` автоматически выбирает первый зарегистрированный math- и text-шрифт, как это делают N-API-хосты.
Если text-шрифт не зарегистрирован, `\text{}` использует fallback на math-шрифт по умолчанию.

## TeX-преамбула

`mw_engine_set_preamble(engine, source, len)` компилирует и атомарно заменяет активную ограниченную TeX-преамбулу одного движка.
Пустой источник или `NULL` с `len == 0` очищает преамбулу, а `NULL` с `len > 0` и невалидный UTF-8 возвращают `MW_ERR_INVALID_ARGUMENT`.
Неудачная компиляция сохраняет прежнюю преамбулу и кэш вёрстки, а ошибки преамбулы несут `format = "tex"`.
Преамбула влияет только на TeX-вход и не меняет разбор MathML, UnicodeMath, Typst math, OMML и AST JSON.
Повторная установка той же преамбулы сохраняет кэш, а изменённая преамбула очищает кэш вёрстки.

```c
const char *preamble = "\\newcommand{\\R}{\\mathbb{R}}";
status = mw_engine_set_preamble(engine, preamble, strlen(preamble));
if (status != MW_OK) {
    print_error();
    return 1;
}
```

## Правила памяти

Входные байты шрифтов копируются внутри `mw_engine_register_font` и `mw_engine_register_text_font`, поэтому вызывающий код может освободить их сразу после возврата.
`mw_buffer_t.data`, `mw_image_t.data` и JSON-байты принадлежат библиотеке и освобождаются вызовом `mw_buf_free(data, len)`.
Передавайте точную возвращённую длину. Каждый производитель выделяет точный boxed slice, а передача другой длины не определена.
`mw_render_svg` возвращает UTF-8 байты без обязательного завершающего нуля, и вызывающий код добавляет его сам, если нужна C-строка.
Scene освобождается через `mw_scene_destroy`, а движок через `mw_engine_destroy`.

## Структуры опций и эволюция ABI

Каждая структура опций начинается с поля `struct_size`.
Новые поля добавляются в конец, а вызывающий код передаёт размер своей структуры.
Поля за пределами `struct_size` игнорируются, поэтому старые вызывающие программы продолжают работать после обновления минорной версии. `mw_engine_options_t.abi_version`, равный нулю, означает согласие с текущей версией ABI. `mw_abi_version()` и `mw_version_string()` сообщают номера версий.
`mw_render_options_t` содержит пиксельный прямоугольник viewport, когда `flags` включает `MW_RENDER_VIEWPORT`.

## Потоки и паники

`mw_engine_t` можно передавать между потоками, потому что доступ внутри сериализован. `mw_scene_t` неизменяем, его можно отрисовывать из многих потоков одновременно.
`mw_last_error_info()` возвращает структурированный локальный для потока снимок `mw_error_info_t` со статусом, кодом, категорией, стадией, полным сообщением, форматом, путём, JSON-деталями, байтовым диапазоном, строкой, колонкой, командой, лимитом, глифом и контекстом, действительный до следующего вызова в том же потоке.
Каждая точка входа перехватывает паники Rust и возвращает `MW_ERR_INTERNAL` со структурированным снимком ошибки.

## Коды состояния

| Статус | Значение |
|---|---|
| `MW_OK` | Успех |
| `MW_ERR_INVALID_ARGUMENT` | Нулевой указатель, некорректная опция или пустой вход |
| `MW_ERR_PARSE` | Синтаксическая ошибка TeX |
| `MW_ERR_UNSUPPORTED` | Неподдерживаемая команда или окружение |
| `MW_ERR_MISSING_GLYPH` | Отсутствует математический глиф |
| `MW_ERR_FONT` | Ошибка регистрации шрифта или таблицы |
| `MW_ERR_RESOURCE_LIMIT` | Превышен лимит |
| `MW_ERR_SCENE` | Ошибка сериализации Scene |
| `MW_ERR_RENDER` | Ошибка рендеринга в бэкенде |
| `MW_ERR_INTERNAL` | Внутренняя ошибка или перехваченная паника |
| `MW_ERR_IR` | Ошибка проверки или преобразования Math IR |
| `MW_ERR_FRONTEND` | Ошибка формата или схемы входного фронтенда |
| `MW_ERR_CANCELLED` | Фоновая операция отменена хостом |
| `MW_ERR_IO` | Ошибка файловой системы или окружения хоста |
