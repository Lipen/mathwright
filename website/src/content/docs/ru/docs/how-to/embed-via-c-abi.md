---
title: "Как встроить Mathwright через C ABI"
description: "Соберите staticlib или cdylib Mathwright и вызывайте C ABI 0.6.0 из C по сгенерированному заголовку."
---

Крейт `mathwright-ffi` собирает `staticlib` и `cdylib` и генерирует `include/mathwright.h` через cbindgen.
Заголовок закоммичен и проверяется в CI.
Для заголовочной C++-обёртки с RAII-типами и поддержкой CMake и Meson смотрите [Встраивание в C++](../embed-in-cpp/).

## Сборка библиотеки

```sh
cargo build --release -p mathwright-ffi
```

Артефакты: `libmathwright_ffi.so` и `libmathwright_ffi.a` на Linux и `mathwright_ffi.dll` или `.lib` на Windows. `build.rs` пишет `include/mathwright.h` во время сборки.
Запустите `git diff --exit-code include/mathwright.h`, чтобы обнаружить расхождение заголовка.

## Prebuilt-пакеты

GitHub Releases предоставляют архивы общих библиотек для Linux x64/arm64, Windows x64, macOS x64/arm64 и OpenHarmony arm64/x64.
Каждый архив содержит `include/mathwright.h`, `include/mathwright.hpp`, общую библиотеку, `lib/cmake/Mathwright`, `lib/pkgconfig/mathwright.pc`, шрифты Latin Modern Math и Roman, а также лицензии проекта и шрифтов.
Linux x64 и arm64 поставляют `libmathwright_ffi.so.1` с симлинком `libmathwright_ffi.so`, macOS использует `@rpath/libmathwright_ffi.dylib`, а OHOS использует неверсионированную `libmathwright_ffi.so`.

```sh
tar -xzf mathwright-0.12.0-linux-x64.tar.gz
PREFIX="$PWD/mathwright-0.12.0-linux-x64"
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" pkg-config --cflags --libs mathwright
```

`Mathwright::mathwright` из CMake и `dependency('mathwright')` из Meson используют установленный prefix без Rust.
Архив также содержит `share/mathwright/fonts/latinmodern-math.otf` и `share/mathwright/fonts/lmroman10-regular.otf` для явной регистрации.

Prebuilt-артефакты 0.5.0 были preview и несовместимы с 0.6.0.
Оба релиза используют `MW_ABI_VERSION = 1` и одинаковое имя `.so.1` или `@rpath/libmathwright_ffi.dylib`, поэтому старая библиотека 0.5.0 может загрузиться, если имена символов совпали.
Всегда проверяйте `mw_version_string()` или поля `engine_version` и `schemas` из `mw_engine_capabilities_json` против ожидаемой версии 0.6.0 и явно сообщайте о несовпадении.

## Минимальная программа на C

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void print_error(void) {
    const mw_error_info_t *info = mw_last_error_info();
    if (info != NULL && info->message != NULL) {
        fprintf(stderr, "%s (code=%s stage=%s details=%s)\n",
                info->message,
                info->code != NULL ? info->code : "",
                info->stage != NULL ? info->stage : "",
                info->details_json != NULL ? info->details_json : "");
    }
}

int main(void) {
    if (strcmp(mw_version_string(), "0.6.0") != 0) {
        fprintf(stderr, "expected Mathwright 0.6.0, loaded %s\n", mw_version_string());
        return 3;
    }

    mw_engine_options_t engine_opts;
    mw_engine_options_init(&engine_opts);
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

    mw_request_options_t request;
    mw_request_options_init(&request);
    request.flags = MW_REQUEST_DISPLAY;
    const char *tex = "\\frac{a+b}{c}";
    mw_scene_t *scene = NULL;
    status = mw_engine_layout_input(
        engine, &request, (const uint8_t *)tex, strlen(tex), &scene);
    if (status != MW_OK) {
        print_error();
        mw_engine_destroy(engine);
        free(font);
        return 1;
    }

    mw_render_options_t render;
    mw_render_options_init(&render);
    render.px_per_em = 32.0;
    render.color_mode = MW_COLOR_MODE_RESOLVED;
    render.rgba_color = 0x000000FFu;
    mw_buffer_t svg = {0};
    if (mw_render_svg(scene, &render, &svg) == MW_OK) {
        fwrite(svg.data, 1, svg.len, stdout);
        mw_buf_free(svg.data, svg.len);
    }

    mw_buffer_t warnings = {0};
    if (mw_scene_warnings_json(scene, &warnings) == MW_OK) {
        mw_buf_free(warnings.data, warnings.len);
    }

    mw_scene_destroy(scene);
    free(font);
    mw_engine_destroy(engine);
    return 0;
}
```

Сохраните программу выше в `ffi-smoke.c`, затем скомпилируйте и запустите её против release-библиотеки.

```sh
cc -std=gnu11 -I include ffi-smoke.c \
  -L target/release -lmathwright_ffi -Wl,-rpath,"$PWD/target/release" \
  -lm -ldl -lpthread -o ffi-smoke
./ffi-smoke
```

## Текстовые шрифты и fallback

`mw_engine_register_font` регистрирует math-шрифт, а `mw_engine_register_text_font` регистрирует текстовый шрифт для `\text{}`.
`mw_engine_set_default_math_font` и `mw_engine_set_default_text_font` выбирают явные значения по умолчанию.
`MW_ENGINE_AUTO_DEFAULT_FONTS` в `mw_engine_options_t.flags` автоматически выбирает первые зарегистрированные math и text шрифты.
`mw_engine_add_text_font_fallback`, `mw_engine_set_text_font_fallbacks` и `mw_engine_clear_text_font_fallbacks` управляют упорядоченной текстовой цепочкой, которая принимает только шрифты с ролью text.
Когда текстовый шрифт не зарегистрирован или не выбран, `\text{}` откатывается к math-шрифту по умолчанию.
`mw_engine_fonts_json` пишет отчёт `fonts/1` с ролями, fingerprints, метриками, покрытием и позициями fallback.

## TeX-преамбула

`mw_engine_set_preamble(engine, source, len)` компилирует и атомарно заменяет engine-scoped ограниченную TeX-преамбулу.
Пустой источник или `NULL` с `len == 0` очищает преамбулу, а `NULL` с `len > 0` и некорректный UTF-8 возвращают `MW_ERR_INVALID_ARGUMENT`.
Провал компиляции сохраняет предыдущую преамбулу и кэш вёрстки, а ошибки преамбулы несут `format = "tex"`.
Преамбула влияет только на TeX-вход и не меняет разбор MathML, UnicodeMath, AsciiMath, Typst math, OMML или AST JSON.
Повторная установка той же преамбулы сохраняет кэш, а изменённая преамбула очищает кэшированные вёрстки.
Request-scoped преамбулы используют `mw_request_options_t.preamble` и `preamble_len`. Положительный `mw_request_options_t.wrap_width` вместе с `mw_request_options_t.wrap_align` (`MW_WRAP_ALIGN_CENTER` по умолчанию или `MW_WRAP_ALIGN_LEFT`) включает перенос корневой display-строки в `em` для операций с вёрсткой без изменения состояния движка и очистки общего кэша; операции без вёрстки отклоняют настройки переноса.

```c
const char *preamble = "\\newcommand{\\R}{\\mathbb{R}}";
status = mw_engine_set_preamble(engine, preamble, strlen(preamble));
if (status != MW_OK) {
    print_error();
    return 1;
}
```

## Запросы, лимиты и профили

`mw_engine_parse_json`, `mw_engine_validate_json`, `mw_engine_inspect_json`, `mw_engine_inspect_json_filtered`, `mw_engine_measure_json`, `mw_engine_layout_input` и `mw_engine_render_mathml` принимают ненулевой `mw_request_options_t`.
Всегда вызывайте `mw_request_options_init` и задавайте явную строку `format` вроде `"tex"` или `"auto"`.
`MW_REQUEST_DISPLAY` включает display-стиль, а `MW_REQUEST_LIMITS` применяет полное переопределение лимитов на вызов без изменения лимитов движка.
`mw_engine_set_limits_profile` и `mw_limits_for_profile` поддерживают `default` и `untrusted`.
`mw_inspection_filter_t` и `mw_engine_inspect_json_filtered` выбирают секции и ограничивают глубину, смещение и число элементов списков.
Предупреждения вёрстки принадлежат Scene и читаются через `mw_scene_warnings_json`, а предупреждения MathML возвращаются через необязательный буфер `out_warnings` функции `mw_engine_render_mathml`.

## Правила памяти

Входные байты шрифтов копируются во время `mw_engine_register_font` и `mw_engine_register_text_font`, поэтому вызывающий может освободить их сразу после возврата вызова.
`mw_buffer_t.data`, `mw_image_t.data` и JSON-выходы принадлежат библиотеке и освобождаются через `mw_buf_free(data, len)`.
Передавайте точную возвращённую длину. Каждый производитель выделяет точный boxed slice, и передача другой длины является неопределённым поведением.
`mw_render_svg` возвращает UTF-8 байты без обязательного завершающего NUL, и вызывающие, которым нужна C-строка, добавляют его сами.
Scene освобождаются через `mw_scene_destroy`, а движки через `mw_engine_destroy`.

## Опционные структуры и эволюция ABI

Каждая опционная структура начинается с `struct_size` и инициализируется своей init-функцией, а не нулевым заполнением.
Init-функции: `mw_limits_init`, `mw_engine_options_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init` и `mw_draw_options_init`.
Новые поля добавляются в конец, и вызывающие передают свой размер структуры.
Поля за пределами `struct_size` игнорируются, поэтому старые вызывающие продолжают работать после аддитивного обновления.
`mw_engine_options_t.abi_version` равный нулю принимает текущую версию ABI.
`mw_abi_version()` сообщает номер ABI, а `mw_version_string()` и capabilities сообщают версию пакета и версии схем, нужные для отклонения несовпавшей preview-библиотеки 0.5.0.
`mw_render_options_t` несёт пиксельный прямоугольник viewport, когда `flags` включает `MW_RENDER_VIEWPORT`.
`mw_render_options_init` выбирает SVG `currentColor`, а `mw_render_rgba` требует `MW_COLOR_MODE_RESOLVED`.

## Потоки и паники

`mw_engine_t` может разделяться между потоками, потому что доступ сериализуется внутри. `mw_scene_t` неизменяем и может отрисовываться из нескольких потоков одновременно.
`mw_last_error_info()` возвращает структурированный thread-local снимок `mw_error_info_t` с `status`, `code`, `kind`, `stage`, кратким `message`, `format`, `path`, `details_json`, байтовым span (`span_start`/`span_end`), `line` и `column`, валидный до следующего вызова в том же потоке. Поля вроде command, limit и glyph живут внутри `details_json`.
Каждая точка входа ловит паники Rust и возвращает `MW_ERR_INTERNAL` со структурированным снимком ошибки.

## Статусы

| Статус | Значение |
|---|---|
| `MW_OK` | Успех |
| `MW_ERR_INVALID_ARGUMENT` | Null-указатель, некорректная опция или пустой вход |
| `MW_ERR_PARSE` | Ошибка синтаксиса входа |
| `MW_ERR_UNSUPPORTED` | Неподдерживаемая команда, конструкция или окружение |
| `MW_ERR_MISSING_GLYPH` | Отсутствует математический глиф |
| `MW_ERR_FONT` | Ошибка регистрации или таблиц шрифта |
| `MW_ERR_RESOURCE_LIMIT` | Превышен лимит |
| `MW_ERR_SCENE` | Ошибка сериализации или валидации Scene |
| `MW_ERR_RENDER` | Ошибка отрисовки бэкенда |
| `MW_ERR_INTERNAL` | Внутренняя ошибка или пойманная паника |
| `MW_ERR_IR` | Ошибка валидации или преобразования Math IR |
| `MW_ERR_FRONTEND` | Ошибка формата или схемы входного frontend-а |
| `MW_ERR_IO` | Ошибка файловой системы или окружения хоста |
