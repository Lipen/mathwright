---
title: "Справочник по C API"
description: "C API версии 0.6.0 живёт в crates/mathwright-ffi и объявлен в include/mathwright.h."
---

C API живёт в `crates/mathwright-ffi` и объявлен в сгенерированном заголовке `include/mathwright.h`.
Библиотека собирает цели `cdylib` и `staticlib`.
Опциональная feature `jni` добавляет JNI-экспорты в `crates/mathwright-ffi/src/android_jni.rs` для Android-хоста без изменения C-заголовка и `MW_ABI_VERSION`.
Сборка: `cargo build --release -p mathwright-ffi --features jni`.

## Базовая линия 0.6.0 и предупреждение о preview 0.5.0

Релиз 0.6.0 это чистая базовая линия C ABI версии `1`.
Prebuilt-архивы общих библиотек 0.5.0 были preview и несовместимы с 0.6.0.
Обе версии используют `MW_ABI_VERSION = 1` и одинаковый SONAME `libmathwright_ffi.so.1` на Linux и `@rpath/libmathwright_ffi.dylib` на macOS, поэтому динамический загрузчик их не различает.
Старая библиотека 0.5.0 может успешно загрузиться, если приложение вызывает только символы с совпавшими именами.
Каждый хост, C++ wrapper, пример и smoke-тест обязан проверять `mw_version_string()` или поля `engine_version` и `schemas` из `mw_engine_capabilities_json` против ожидаемой версии 0.6.0 и явно сообщать о несовпадении.
Не считайте `mw_abi_version() == 1` или успешную загрузку доказательством совместимости с 0.6.0.
Отдельной функции ревизии ABI нет.
После 0.6.0 ABI 1 эволюционирует только аддитивно через новые функции, хвостовые поля append-only структур и новые значения флагов в конце.
Несовместимое изменение требует ABI 2 и `libmathwright_ffi.so.2` или платформенного эквивалента.

## Константы

| Имя | Значение | Описание |
|---|---|---|
| `MW_ABI_VERSION` | `1` | Текущая версия C ABI |
| `MW_ENGINE_AUTO_DEFAULT_FONTS` | `1` | Выбрать первые зарегистрированные math и text шрифты как шрифты по умолчанию |
| `MW_RENDER_VIEWPORT` | `1` | Включить пиксельный прямоугольник viewport |
| `MW_RENDER_BACKGROUND` | `2` | Включить явный цвет фона |
| `MW_RENDER_PREMULTIPLIED` | `4` | Запросить premultiplied RGBA растр |
| `MW_RENDER_INCLUDE_TITLE` | `8` | Включить TeX title в SVG |
| `MW_RENDER_ROLE_IMG_ARIA` | `16` | Выставить `role="img"` и `aria-label` в SVG |
| `MW_PIXEL_FORMAT_RGBA8` | `1` | Формат прямого RGBA8 |
| `MW_COLOR_SPACE_SRGB` | `1` | Цветовое пространство sRGB |
| `MW_REQUEST_DISPLAY` | `1` | Включить display-стиль для одного запроса |
| `MW_REQUEST_LIMITS` | `2` | Применить полное переопределение лимитов запроса |
| `MW_WRAP_ALIGN_CENTER` | `0` | Центрировать перенесённые display-строки внутри самой широкой строки |
| `MW_WRAP_ALIGN_LEFT` | `1` | Выровнять перенесённые display-строки по левому краю |
| `MW_DRAW_VIEWPORT` | `1` | Применить viewport для draw commands |
| `MW_DRAW_CULL` | `2` | Отбросить элементы draw commands вне viewport |
| `MW_INSPECT_DEPTH` | `1` | Задать максимальную глубину модели при inspect |
| `MW_INSPECT_LIMIT` | `2` | Задать лимит элементов на список при inspect |
| `MW_COLOR_MODE_RESOLVED` | `0` | Разрешить цвета в явные CSS-значения |
| `MW_COLOR_MODE_CURRENT` | `1` | Выводить `currentColor` для цвета из темы |
| `MW_DRAW_UNITS_PX` | `0` | Draw commands в пикселях |
| `MW_DRAW_UNITS_EM` | `1` | Draw commands в корневых единицах `em` |
| `MW_DRAW_PAINT_RESOLVED` | `0` | Draw commands с явными цветами |
| `MW_DRAW_PAINT_THEME` | `1` | Draw commands с `currentColor` для цвета по умолчанию |

## Статусы

| Имя | Значение | Описание |
|---|---|---|
| `MW_OK` | 0 | Успех |
| `MW_ERR_INVALID_ARGUMENT` | 1 | Неверный указатель, опция или некорректный вход |
| `MW_ERR_PARSE` | 2 | Ошибка синтаксиса входа |
| `MW_ERR_UNSUPPORTED` | 3 | Неподдерживаемая команда, конструкция или окружение |
| `MW_ERR_MISSING_GLYPH` | 4 | Отсутствует математический глиф в зарегистрированном шрифте |
| `MW_ERR_FONT` | 5 | Ошибка регистрации или таблиц шрифта |
| `MW_ERR_RESOURCE_LIMIT` | 6 | Превышен лимит ресурсов |
| `MW_ERR_SCENE` | 7 | Ошибка сериализации или валидации Scene |
| `MW_ERR_RENDER` | 8 | Ошибка отрисовки |
| `MW_ERR_INTERNAL` | 9 | Внутренняя ошибка или пойманная паника |
| `MW_ERR_IR` | 10 | Ошибка валидации или преобразования Math IR |
| `MW_ERR_FRONTEND` | 11 | Ошибка формата или схемы входного frontend-а |
| `MW_ERR_IO` | 12 | Ошибка файловой системы или окружения хоста |

Статусы непрерывны от 0 до 12, и статус 12 это `MW_ERR_IO`.
Общего статуса отмены и общей категории отмены нет.

## Типы

| Тип | Вид | Поля и примечания |
|---|---|---|
| `mw_engine_t` | Непрозрачный handle | Создаётся `mw_engine_create` и уничтожается `mw_engine_destroy` |
| `mw_scene_t` | Непрозрачный неизменяемый handle | Создаётся вёрсткой или десериализацией и уничтожается `mw_scene_destroy` |
| `mw_limits_t` | Append-only структура | `struct_size` и 16 полей `uint64_t` лимитов, совпадающих с `Limits` |
| `mw_engine_options_t` | Append-only структура | `struct_size`, `abi_version`, `flags` |
| `mw_request_options_t` | Append-only структура | `struct_size`, `format`, `preamble`, `preamble_len`, `flags`, `limits`, `wrap_width`, `wrap_align` |
| `mw_inspection_filter_t` | Append-only структура | `struct_size`, `flags`, `depth`, `limit`, `offset`, `sections`, `section_count` |
| `mw_render_options_t` | Append-only структура | `struct_size`, `px_per_em`, `rgba_color`, `flags`, `color_mode`, `background_rgba`, `precision_digits`, `width_px`, `height_px` и пиксельные поля viewport |
| `mw_draw_options_t` | Append-only структура | `struct_size`, `px_per_em`, `units`, `paint_mode`, `rgba_color`, `flags`, `precision_digits` и пиксельные поля viewport |
| `mw_buffer_t` | Выходная структура | `struct_size`, `data`, `len` |
| `mw_image_t` | Выходная структура | `struct_size`, `data`, `len`, `width`, `height`, `row_stride`, `pixel_format`, `color_space`, `premultiplied` |
| `mw_error_info_t` | Снимок ошибки | `struct_size`, `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end`, `line`, `column` |

Опционные структуры инициализируются своей init-функцией, а не нулевым заполнением.
Каждая init-функция ставит `struct_size` и документированные значения по умолчанию.
Поля за пределами переданного вызывающим `struct_size` игнорируются для прямой совместимости.
`mw_engine_options_init` ставит `abi_version` в `MW_ABI_VERSION` и `flags` в ноль.
`mw_request_options_init` ставит `format` в статическую строку `"tex"`, пустую преамбулу, нулевые флаги и лимиты по умолчанию.
`mw_inspection_filter_init` выбирает все секции без ограничения глубины и списков.
`mw_render_options_init` ставит SVG-дружественные значения по умолчанию с `px_per_em = 1.0`, режимом `currentColor`, включёнными title и ARIA и тремя знаками точности.
`mw_draw_options_init` ставит пиксельные единицы, resolved-цвета, чёрный цвет по умолчанию, отсутствие viewport и шесть знаков точности.
`mw_limits_init` записывает скомпилированные лимиты по умолчанию.

`mw_engine_options_t.abi_version = 0` принимает текущую версию ABI.
`NULL` вместо опций движка использует лимиты по умолчанию и явные шрифты по умолчанию.
Каждое поле `mw_limits_t` является буквальным лимитом, поэтому ноль отклоняет соответствующую работу вместо выбора значения по умолчанию.
`mw_engine_get_limits` записывает только поля в пределах `struct_size` вызывающего, а `mw_engine_set_limits` сохраняет текущие значения за пределами переданного `struct_size`.
Scene снимает снимок лимитов движка при вёрстке или десериализации.
JSON, Scene, команды, MathML, SVG и вывод предупреждений применяют `max_output_bytes` из снимка, а растровая отрисовка также применяет `max_dimension_px`, `max_pixels` и `max_font_size_px`.

## Функции

| Функция | Назначение |
|---|---|
| `mw_limits_init` | Инициализировать `mw_limits_t` скомпилированными значениями по умолчанию |
| `mw_engine_options_init` | Инициализировать `mw_engine_options_t` |
| `mw_request_options_init` | Инициализировать `mw_request_options_t` с TeX-входом |
| `mw_inspection_filter_init` | Инициализировать `mw_inspection_filter_t` всеми секциями |
| `mw_render_options_init` | Инициализировать `mw_render_options_t` SVG-значениями `currentColor` |
| `mw_draw_options_init` | Инициализировать `mw_draw_options_t` пиксельными resolved-значениями |
| `mw_engine_create` | Создать handle движка через статус и out-указатель |
| `mw_engine_destroy` | Уничтожить handle движка |
| `mw_engine_clear_cache` | Очистить все кэшированные вёрстки движка |
| `mw_engine_get_limits` | Записать активный снимок лимитов ресурсов |
| `mw_engine_set_limits` | Заменить лимиты и очистить кэш вёрстки |
| `mw_engine_default_limits` | Записать скомпилированные лимиты по умолчанию |
| `mw_engine_reset_limits` | Сбросить движок к скомпилированным лимитам и очистить кэш |
| `mw_engine_set_limits_profile` | Применить именованный профиль лимитов и очистить кэш вёрстки |
| `mw_limits_for_profile` | Записать лимиты именованного профиля |
| `mw_engine_set_preamble` | Скомпилировать и заменить или очистить преамбулу движка |
| `mw_engine_register_font` | Скопировать байты шрифта, зарегистрировать math-шрифт и вернуть id |
| `mw_engine_set_default_math_font` | Выбрать math-шрифт по умолчанию по id |
| `mw_engine_register_text_font` | Скопировать байты шрифта, зарегистрировать text-шрифт и вернуть id |
| `mw_engine_set_default_text_font` | Выбрать текстовый шрифт по умолчанию по id |
| `mw_engine_add_text_font_fallback` | Добавить текстовый шрифт в конец цепочки fallback |
| `mw_engine_set_text_font_fallbacks` | Заменить цепочку fallback явным упорядоченным списком |
| `mw_engine_clear_text_font_fallbacks` | Очистить явную цепочку текстовых fallback-шрифтов |
| `mw_engine_fonts_json` | Записать отчёт интроспекции `fonts/1` |
| `mw_engine_capabilities_json` | Записать документ capabilities хоста как JSON |
| `mw_engine_parse_json` | Разобрать входные байты любого формата и записать JSON |
| `mw_engine_inspect_json` | Проинспектировать входные байты и записать JSON |
| `mw_engine_inspect_json_filtered` | Проинспектировать входные байты с фильтром и записать JSON |
| `mw_engine_measure_json` | Измерить входные байты и записать JSON |
| `mw_engine_validate_json` | Провалидировать входные байты и записать JSON |
| `mw_engine_layout_input` | Разложить байты любого входного формата в принадлежащий вызывающему `mw_scene_t` |
| `mw_engine_render_mathml` | Отрисовать байты любого формата в MathML Core с необязательными предупреждениями |
| `mw_engine_export_text_json` | Экспортировать байты любого формата в JSON канонического TeX, UnicodeMath или OMML |
| `mw_engine_source_regions_json` | Вычислить абсолютные исходные регионы в `em` и записать JSON |
| `mw_engine_inline_fragments_json` | Разложить самодостаточные разбиваемые inline-фрагменты и записать JSON `inline-fragments/1` |
| `mw_scene_destroy` | Уничтожить handle Scene |
| `mw_scene_metrics` | Записать ширину, ascent и descent в `em` |
| `mw_scene_item_count` | Записать число элементов отрисовки |
| `mw_scene_serialize` | Экспериментальная внутренняя сериализация Scene в postcard или JSON |
| `mw_scene_deserialize` | Экспериментальная внутренняя десериализация Scene со шрифтами движка |
| `mw_scene_warnings_json` | Записать предупреждения, привязанные к Scene, как JSON |
| `mw_scene_to_commands` | Записать JSON `draw-commands/1` для Canvas или Path2D |
| `mw_render_svg` | Отрисовать в буфер SVG `mw_buffer_t` |
| `mw_render_rgba` | Отрисовать в `mw_image_t` прямого или premultiplied RGBA |
| `mw_buf_free` | Освободить буфер с его точной возвращённой длиной |
| `mw_last_error_info` | Вернуть структурированный thread-local снимок ошибки |
| `mw_abi_version` | Вернуть числовую версию ABI |
| `mw_version_string` | Вернуть статическую строку версии пакета |

`mw_engine_create(opts, out)` записывает `NULL` в `out` при ошибке и возвращает статус.
`MW_ENGINE_AUTO_DEFAULT_FONTS` выбирает первые зарегистрированные math и text шрифты как шрифты по умолчанию, а поведение движка по умолчанию требует явных вызовов `mw_engine_set_default_math_font` и `mw_engine_set_default_text_font`.
Неявный fallback `\text{}` на math-шрифт по умолчанию действует только когда текстовый шрифт не зарегистрирован или не выбран.
`mw_engine_add_text_font_fallback`, `mw_engine_set_text_font_fallbacks` и `mw_engine_clear_text_font_fallbacks` управляют упорядоченной текстовой цепочкой, и в неё принимаются только шрифты с ролью text.
`mw_engine_fonts_json` сообщает id, имена, роли, fingerprints, покрытие и позиции fallback шрифтов.

`mw_engine_set_preamble(engine, source, len)` принимает бинарные байты, компилирует и атомарно заменяет engine-scoped TeX-преамбулу, а `NULL` с `len == 0` очищает её.
Компиляция преамбулы применяется только к TeX-входу, ошибки сохраняют предыдущую преамбулу и кэш, а ошибки несут `format = "tex"`.
Request-scoped преамбулы используют `mw_request_options_t.preamble` и `preamble_len`, не меняют состояние движка и не очищают общий кэш.
`mw_engine_set_limits_profile` и `mw_limits_for_profile` принимают `default` или `untrusted`.
Неизвестное имя профиля возвращает `MW_ERR_INVALID_ARGUMENT`.

Каждая операция запроса принимает ненулевой `const mw_request_options_t *`.
Формат это явная строка и никогда не `NULL`.
Используйте `mw_request_options_init` для формата `"tex"` по умолчанию или задайте `"auto"` явно.
`mw_engine_parse_json`, `mw_engine_validate_json`, `mw_engine_inspect_json`, `mw_engine_inspect_json_filtered`, `mw_engine_measure_json`, `mw_engine_layout_input`, `mw_engine_render_mathml`, `mw_engine_export_text_json`, `mw_engine_source_regions_json` и `mw_engine_inline_fragments_json` используют общие опции запроса.
`MW_REQUEST_DISPLAY` включает display-стиль, `preamble` задаёт request-scoped TeX-преамбулу, а `MW_REQUEST_LIMITS` применяет полное переопределение `limits` только для этого вызова. `wrap_width` и `wrap_align` (`MW_WRAP_ALIGN_CENTER` по умолчанию или `MW_WRAP_ALIGN_LEFT`) включают опциональный перенос корневой display-строки в `em` только для операций с вёрсткой: inspect, measure, layout, source regions и их отфильтрованных вариантов. Parse, validate, render MathML, export, speech и inline fragments отклоняют ненулевые настройки переноса с `MW_ERR_INVALID_ARGUMENT`.
`mw_engine_inspect_json_filtered` принимает `mw_inspection_filter_t` с `sections`, `depth`, `limit` и `offset`, а флаги `MW_INSPECT_DEPTH` и `MW_INSPECT_LIMIT` отмечают включённые поля.
`mw_engine_layout_input` возвращает принадлежащую вызывающему Scene, которая несёт предупреждения вёрстки.
Читайте их через `mw_scene_warnings_json`, который записывает JSON-массив записей `diagnostic/1`.
`mw_engine_render_mathml` возвращает MathML Core через `out` и, когда `out_warnings` не `NULL`, записывает предупреждения разбора и потерь как JSON в этот буфер.
`mw_engine_export_text_json` принимает NUL-терминированный `target` со значением `tex`, `unicodemath` или `omml` и записывает `{ text, format, losses, warnings }` в `out_json`.
`mw_engine_source_regions_json` раскладывает вход и записывает `{ width, ascent, descent, warnings, regions }` в `out_json`.
Каждый регион несёт `block_id`, `ir_node`, `role`, `depth`, байтовый диапазон `span` в UTF-8 и абсолютные `bounds` в `em` Scene с осью `y` вверх.
`mw_engine_inline_fragments_json` записывает документ `inline-fragments/1` с самодостаточными path-данными фрагментов, локальными метриками, байтовыми диапазонами UTF-8, промежутками и приоритетами разрывов; обёртки C++, JVM, Android и Apple выставляют `inline_fragments_json` или `inlineFragments`.
Общей очереди предупреждений движка и операции забора предупреждений нет.

`mw_scene_serialize` и `mw_scene_deserialize` это внутренние помощники Scene без переносимости полезной нагрузки между версиями пакета.

`mw_scene_to_commands` принимает `mw_draw_options_t` и записывает JSON `draw-commands/1` с `schema_version`, `units`, `paint`, необязательным `px_per_em`, `width`, `height`, `ascent`, `descent` и `items` с полями `d`, `fill`, `stroke` и `stroke_width`.
`units` выбирает `px` или `em`.
`paint_mode` выбирает resolved-цвета или цвета темы с `currentColor`.
`precision_digits` ограничен шестью знаками.
Поля viewport заданы в пикселях от левого верхнего угла сцены, а `MW_DRAW_CULL` отбрасывает элементы, не пересекающие viewport.

Host-controlled placeholder использует существующие вызовы `mw_engine_measure_json` и `mw_scene_to_commands` без новой функции ABI и без новой схемы ответа.
Задайте `mw_draw_options_t.units = MW_DRAW_UNITS_EM` и `mw_draw_options_t.paint_mode = MW_DRAW_PAINT_THEME` для векторного вывода с цветом темы.
Метрики и draw commands совпадают по `width`, `ascent` и `descent`, а элементы draw commands не содержат glyph id и ссылок на шрифт.
Смотрите [руководство по сборке формул в абзацах](../../how-to/compose-formulas-in-paragraphs/).

`mw_render_options_t` несёт общие опции SVG и растра.
`color_mode` принимает `MW_COLOR_MODE_RESOLVED` или `MW_COLOR_MODE_CURRENT`.
`mw_render_options_init` ставит режим `currentColor` для SVG, поэтому SVG по умолчанию использует `currentColor`, как и остальные хосты.
SVG использует `precision_digits`, `MW_RENDER_INCLUDE_TITLE`, `MW_RENDER_ROLE_IMG_ARIA` и необязательный `MW_RENDER_BACKGROUND`.
Растр требует разрешённых цветов и отклоняет `MW_COLOR_MODE_CURRENT` с `MW_ERR_INVALID_ARGUMENT`.
Растр использует `width_px` и `height_px` для явных размеров, `MW_RENDER_PREMULTIPLIED` для premultiplied alpha и `MW_RENDER_BACKGROUND` для явного фона.
`rgba_color` это цвет по умолчанию для resolved-режима в упаковке `0xRRGGBBAA`.
Пиксельный viewport использует `viewport_x` и `viewport_y` от левого верхнего угла сцены с положительными `viewport_width` и `viewport_height`.
`mw_render_rgba` заполняет `mw_image_t` полями `width`, `height`, `row_stride`, `pixel_format = MW_PIXEL_FORMAT_RGBA8`, `color_space = MW_COLOR_SPACE_SRGB`, `premultiplied` и `data`.
PDF включается feature-флагом вне C ABI, требует resolved-цветов там, где PDF-бэкенд доступен, а `capabilities.outputs` отражает реально доступные в хосте выходы.
`mw_engine_capabilities_json` сообщает хост `c-abi`, доступные выходы, активные лимиты, именованные профили лимитов, модель потоков и флаг детерминизма.

Передача `NULL` там, где указатель обязателен, возвращает `MW_ERR_INVALID_ARGUMENT`, если параметр не помечен как необязательный.
Каждая точка входа ловит паники Rust и преобразует их в `MW_ERR_INTERNAL`.

## Структурированные ошибки

`mw_last_error_info()` возвращает указатель на thread-local снимок `mw_error_info_t` последней ошибки в текущем потоке.
Снимок содержит `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end`, `line` и `column`.
Указатель и его строки валидны до следующего вызова Mathwright в том же потоке.
`span_start` и `span_end` равны `-1` при отсутствии span, `line` и `column` равны `0` при отсутствии, а строковые поля равны `NULL` при отсутствии.
`details_json` хранит полный структурированный объект деталей, включая данные команды, лимита ресурса и отсутствующего глифа.
Spans, строки и колонки C ABI заданы в UTF-8 байтах и колонках по скалярным значениям Unicode.

## Владение памятью

Байты шрифтов, переданные в `mw_engine_register_font` и `mw_engine_register_text_font`, копируются во время вызова и могут быть освобождены вызывающим сразу после него.
Scene принадлежат вызывающему и должны освобождаться через `mw_scene_destroy`.
`mw_buffer_t.data`, `mw_image_t.data` и JSON-выходы освобождаются через `mw_buf_free(data, len)` с точной возвращённой длиной.
Каждый производитель выделяет точный boxed slice, и передача другой длины является неопределённым поведением.
`mw_render_svg` возвращает UTF-8 байты без обязательного завершающего NUL, и вызывающие, которым нужна C-строка, добавляют его сами.

## Потоки

`mw_engine_t` сериализует внутренний доступ и может разделяться между потоками.
`mw_scene_t` неизменяем после создания и может отрисовываться или опрашиваться из нескольких потоков.
`mw_last_error_info()` является thread-local и остаётся валидным до следующего вызова FFI в том же потоке.
Независимые движки работают параллельно и владеют отдельными кэшами.

## Пример

Смотрите [руководство по C ABI](../../how-to/embed-via-c-abi/) для полного примера компиляции и запуска на C и [руководство по C++](../../how-to/embed-in-cpp/) для заголовочной обёртки в `cpp/include/mathwright.hpp`.
