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

## Минимальная программа на C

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

Соберите и запустите программу с собранной библиотекой.

```sh
cc -std=gnu11 -I include ffi-tests/main.c \
  -L target/debug -lmathwright_ffi -Wl,-rpath,"$PWD/target/debug" \
  -lm -ldl -lpthread -o ffi-smoke
./ffi-smoke
```

## TeX-преамбула

`mw_engine_set_preamble(engine, source, len)` компилирует и атомарно заменяет активную ограниченную TeX-преамбулу одного движка.
Пустой источник или `NULL` с `len == 0` очищает преамбулу, а `NULL` с `len > 0` и невалидный UTF-8 возвращают `MW_ERR_INVALID_ARGUMENT`.
Неудачная компиляция сохраняет прежнюю преамбулу и кэш вёрстки.
Преамбула влияет только на TeX-вход и не меняет разбор MathML, UnicodeMath, Typst math, OMML и AST JSON.
Повторная установка той же преамбулы ничего не делает и сохраняет кэш, а изменённая преамбула очищает кэш вёрстки.

```c
const char *preamble = "\\newcommand{\\R}{\\mathbb{R}}";
status = mw_engine_set_preamble(engine, preamble, strlen(preamble));
if (status != MW_OK) {
    fprintf(stderr, "%s\n", mw_last_error());
    return 1;
}
```

## Правила памяти

Входные байты шрифта копируются внутри `mw_engine_register_font`, поэтому вызывающий код может освободить их сразу после возврата.
Буферы, возвращённые через `uint8_t **out` или `char **out`, принадлежат библиотеке и освобождаются вызовом `mw_buf_free(pointer, len)`.
Для байтовых буферов передавайте точную длину из `out_len`, а для строк SVG с завершающим нулём используйте `strlen(svg) + 1`.
Scene освобождается через `mw_scene_destroy`, а движок через `mw_engine_destroy`.

## Структуры опций и эволюция ABI

Каждая структура опций начинается с поля `struct_size`.
Новые поля добавляются в конец, а вызывающий код передаёт размер своей структуры.
Поля за пределами `struct_size` игнорируются, поэтому старые вызывающие программы продолжают работать после обновления минорной версии. `mw_engine_options_t.abi_version`, равный нулю, означает согласие с текущей версией ABI. `mw_abi_version()` и `mw_version_string()` сообщают номера версий.

## Потоки и паники

`mw_engine_t` можно передавать между потоками, потому что доступ внутри сериализован. `mw_scene_t` неизменяем, его можно отрисовывать из многих потоков одновременно. `mw_last_error()` возвращает строку, локальную для потока, действительную до следующего вызова FFI в этом потоке.
`mw_last_error_info()` возвращает структурированный локальный для потока снимок `mw_error_info_t` со статусом, кодом, категорией, стадией, сообщением, форматом, путём, JSON-деталями и байтовым диапазоном, действительный до следующего вызова в том же потоке.
Каждая точка входа перехватывает паники Rust и возвращает `MW_ERR_INTERNAL` со структурированным снимком ошибки.

## Коды состояния

| Статус | Значение |
|---|---|
| `MW_OK` | Успех |
| `MW_ERR_INVALID_ARGUMENT` | Нулевой указатель или некорректная опция |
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
