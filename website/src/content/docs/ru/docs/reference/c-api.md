---
title: "Справочник по C API"
description: "C API живёт в crates/mathwright-ffi и объявлен в сгенерированном заголовке include/mathwright.h."
---

C API живёт в `crates/mathwright-ffi` и объявлен в сгенерированном заголовке `include/mathwright.h`.
Библиотека собирает цели `cdylib` и `staticlib`.
Опциональная функция `jni` добавляет JNI-экспорты в `crates/mathwright-ffi/src/android_jni.rs` для Android-хоста, не меняя заголовок C API и `MW_ABI_VERSION`.
Сборка: `cargo build --release -p mathwright-ffi --features jni`.

## Константы

| Имя | Значение | Смысл |
|---|---|---|
| `MW_ABI_VERSION` | `1` | Текущая версия C ABI |
| `MW_LAYOUT_DISPLAY` | `1` | Флаг вёрстки, включающий стиль display |
| `MW_ENGINE_AUTO_DEFAULT_FONTS` | `1` | Выбирать первый зарегистрированный math- и text-шрифт по умолчанию |
| `MW_RENDER_VIEWPORT` | `1` | Включить пиксельный прямоугольник обрезки viewport |
| `MW_PIXEL_FORMAT_RGBA8` | `1` | Формат прямого RGBA8 |
| `MW_COLOR_SPACE_SRGB` | `1` | Цветовое пространство sRGB |

## Коды состояния

| Имя | Значение | Смысл |
|---|---|---|
| `MW_OK` | 0 | Успех |
| `MW_ERR_INVALID_ARGUMENT` | 1 | Неверный указатель, значение опции или пустой вход |
| `MW_ERR_PARSE` | 2 | Синтаксическая ошибка TeX |
| `MW_ERR_UNSUPPORTED` | 3 | Неподдерживаемая команда или окружение TeX |
| `MW_ERR_MISSING_GLYPH` | 4 | Математический глиф отсутствует в зарегистрированном шрифте |
| `MW_ERR_FONT` | 5 | Ошибка регистрации шрифта или таблицы |
| `MW_ERR_RESOURCE_LIMIT` | 6 | Превышен лимит ресурсов |
| `MW_ERR_SCENE` | 7 | Ошибка сериализации или валидации Scene |
| `MW_ERR_RENDER` | 8 | Ошибка отрисовки |
| `MW_ERR_INTERNAL` | 9 | Внутренняя ошибка или перехваченная паника |
| `MW_ERR_IR` | 10 | Ошибка валидации или преобразования Math IR |
| `MW_ERR_FRONTEND` | 11 | Ошибка формата или схемы входного фронтенда |
| `MW_ERR_CANCELLED` | 12 | Фоновая операция отменена хостом |
| `MW_ERR_IO` | 13 | Ошибка файловой системы или окружения хоста |

## Типы

| Тип | Вид | Примечания |
|---|---|---|
| `mw_engine_t` | Непрозрачная ручка | Создаётся `mw_engine_create` и уничтожается `mw_engine_destroy` |
| `mw_scene_t` | Непрозрачная ручка только для чтения | Создаётся вёрсткой или десериализацией и уничтожается `mw_scene_destroy` |
| `mw_engine_options_t` | Дополняемая структура | Поля `struct_size`, `abi_version`, `max_cache_entries` и `flags` |
| `mw_limits_t` | Дополняемая структура | Поля `struct_size` и 16 `uint64_t` ресурсных лимитов, совпадающих с `Limits` |
| `mw_layout_options_t` | Дополняемая структура | Поля `struct_size` и `flags` |
| `mw_render_options_t` | Дополняемая структура | Поля `struct_size`, `px_per_em`, `rgba_color`, `flags` и пиксельные поля viewport |
| `mw_buffer_t` | Выходная структура | Поля `struct_size`, `data` и `len` |
| `mw_image_t` | Выходная структура | Поля `struct_size`, `data`, `len`, `width`, `height`, `row_stride`, `pixel_format`, `color_space` и `premultiplied` |
| `mw_error_info_t` | Снимок ошибки | Поля `struct_size`, `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end` и прямые поля диагностики |

Каждая структура опций начинается с размера в байтах в `struct_size`.
Поля за пределами `struct_size` игнорируются для прямой совместимости. `abi_version = 0` принимает текущую версию ABI. `mw_engine_options_t.max_cache_entries = 0` оставляет размер кэша по умолчанию, а каждое поле `mw_limits_t` является буквальным лимитом, поэтому ноль запрещает соответствующую работу. `mw_engine_get_limits` записывает только поля в пределах `struct_size` вызывающего, а `mw_engine_set_limits` сохраняет текущие значения для полей за пределами переданного `struct_size`.
`mw_render_options_t` использует пиксельный viewport: `viewport_x` и `viewport_y` отсчитываются от левого верхнего угла сцены, а `viewport_width` и `viewport_height` должны быть положительными.
Scene сохраняет снимок лимитов движка при вёрстке или десериализации. JSON, сериализованная Scene, команды Canvas, MathML, SVG и предупреждения соблюдают `max_output_bytes`, а `mw_render_rgba` дополнительно соблюдает из снимка `max_dimension_px`, `max_pixels` и `max_font_size_px`.
Документ возможностей C ABI сообщает хост `c-abi` с `thread_model.serialized_access = true`, потому что одна ручка движка сериализует вызовы внутренним мьютексом.

## Функции

| Функция | Назначение |
|---|---|
| `mw_engine_create` | Создать ручку движка через статус и out-указатель |
| `mw_engine_destroy` | Уничтожить ручку движка |
| `mw_engine_clear_cache` | Очистить весь кэш вёрстки движка |
| `mw_engine_get_limits` | Записать снимок активных ресурсных лимитов |
| `mw_engine_set_limits` | Заменить ресурсные лимиты и очистить кэш вёрстки |
| `mw_engine_default_limits` | Записать скомпилированные лимиты по умолчанию |
| `mw_engine_reset_limits` | Сбросить движок на лимиты по умолчанию и очистить кэш |
| `mw_engine_set_preamble` | Скомпилировать и заменить или очистить активную TeX-преамбулу |
| `mw_engine_register_font` | Скопировать байты шрифта, зарегистрировать math-шрифт и записать его идентификатор |
| `mw_engine_register_text_font` | Скопировать байты шрифта, зарегистрировать text-шрифт и записать его идентификатор |
| `mw_engine_set_default_math_font` | Выбрать math-шрифт по умолчанию по идентификатору |
| `mw_engine_set_default_text_font` | Выбрать text-шрифт по умолчанию по идентификатору |
| `mw_engine_layout_input` | Сверстать байты любого входного формата в принадлежащую вызывающему `mw_scene_t` |
| `mw_engine_render_mathml` | Отрисовать байты любого входного формата в MathML Core |
| `mw_engine_take_warnings_json` | Забрать и очистить предупреждения последней вёрстки или MathML-отрисовки как JSON |
| `mw_engine_capabilities_json` | Записать документ возможностей хоста как JSON |
| `mw_engine_parse_json` | Разобрать байты любого формата и записать JSON |
| `mw_engine_inspect_json` | Проинспектировать байты и записать JSON |
| `mw_engine_measure_json` | Измерить байты и записать JSON |
| `mw_engine_validate_json` | Проверить байты и записать JSON |
| `mw_scene_destroy` | Уничтожить ручку Scene |
| `mw_scene_metrics` | Записать ширину, подъём и спуск в `em` |
| `mw_scene_item_count` | Записать число элементов рисования |
| `mw_scene_serialize` | Сериализовать в формат postcard 0 или JSON 1 |
| `mw_scene_deserialize` | Десериализовать postcard или JSON с использованием шрифтов движка |
| `mw_scene_to_commands` | Записать команды отрисовки JSON для хостов Canvas или Path2D |
| `mw_render_svg` | Отрисовать в принадлежащий вызывающему `mw_buffer_t` с SVG-байтами |
| `mw_render_rgba` | Отрисовать в принадлежащий вызывающему `mw_image_t` с прямым RGBA |
| `mw_buf_free` | Освободить принадлежащий движку буфер с точной возвращённой длиной |
| `mw_last_error_info` | Вернуть структурированный локальный для потока снимок ошибки |
| `mw_abi_version` | Вернуть числовую версию ABI |
| `mw_version_string` | Вернуть статическую строку версии пакета |

`mw_engine_create(opts, out)` записывает `NULL` в `out` при ошибке и возвращает код состояния. Он принимает `NULL`-опции с лимитами по умолчанию и явными default-шрифтами.
`MW_ENGINE_AUTO_DEFAULT_FONTS` выбирает первый зарегистрированный math- и text-шрифт по умолчанию, а поведение движка по умолчанию требует явных вызовов `set_default_math_font` и `set_default_text_font`. Если text-шрифт не зарегистрирован, `\text{}` использует fallback на math-шрифт по умолчанию.
`mw_engine_set_preamble(engine, source, len)` принимает бинарные байты, компилирует и атомарно заменяет активную TeX-преамбулу, а `NULL` с `len == 0` очищает её. Компиляция преамбулы применяется только к TeX-входу, ошибка сохраняет прежнюю преамбулу и кэш, а ошибки несут `format = "tex"`.
`mw_engine_layout_input(engine, format, input, len, opts, out_scene)` требует непустой входной буфер. `NULL`-формат включает автоопределение. Одни и те же байты, формат и опции используют кэш вёрстки движка, а TeX-вёрстка использует активную преамбулу. `mw_engine_render_mathml` следует тем же правилам входа и преамбулы и возвращает UTF-8 MathML через `mw_buffer_t`.
`mw_engine_take_warnings_json` возвращает предупреждения последней успешной вёрстки или MathML-отрисовки как JSON-массив и очищает сохранённые предупреждения.
`mw_engine_capabilities_json` сообщает хост `c-abi`, выводы `svg`, `rgba`, `canvas-commands`, `scene` и `mathml`, доступные операции шрифтов, вёрстки, предупреждений, Scene, кэша и лимитов, активные лимиты и модель потоков.
Передача NULL там, где требуется указатель, возвращает `MW_ERR_INVALID_ARGUMENT`, если только указатель не объявлен явно необязательным.
Каждая точка входа перехватывает паники Rust и преобразует их в `MW_ERR_INTERNAL`.

## Структурированные ошибки

`mw_last_error_info()` возвращает указатель на локальный для потока снимок `mw_error_info_t` для последней ошибки текущего потока.
Снимок содержит `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end`, `line`, `column`, `command`, `limit_name`, `limit`, `actual`, `glyph_font`, `glyph_code_point`, `glyph_id`, `glyph_name` и `context`.
Указатель и его строки остаются валидными до следующего вызова Mathwright в этом потоке.
`span_start` и `span_end` равны `-1`, когда диапазона нет, `line` и `column` равны `0`, когда поле отсутствует, `format`, `path`, `details_json`, `command`, `limit_name`, `glyph_name` и `context` равны `NULL`, когда поле отсутствует, а `glyph_font` и `glyph_id` равны `UINT64_MAX`, когда поле отсутствует.
`details_json` хранит полный структурированный объект деталей, а прямые поля дают доступ к частым диагностикам без JSON-парсера.

## Владение памятью

Байты шрифтов, переданные в `mw_engine_register_font` и `mw_engine_register_text_font`, копируются во время вызова, и вызывающий может освободить их после вызова.
Scene принадлежит вызывающему и должна быть освобождена через `mw_scene_destroy`.
`mw_buffer_t.data`, `mw_image_t.data` и JSON-байты освобождаются через `mw_buf_free(data, len)` с точной возвращённой длиной. Каждый производитель выделяет точный boxed slice, а передача другой длины не определена.
`mw_render_svg` возвращает UTF-8 байты без обязательного завершающего нуля, и вызывающий добавляет его сам, если нужна C-строка.

## Многопоточность

`mw_engine_t` сериализует внутренний доступ и может разделяться между потоками. `mw_scene_t` неизменяема после создания и может отрисовываться из нескольких потоков. `mw_last_error_info()` локальна для потока и остаётся валидной до следующего вызова FFI в этом потоке.

## Пример

Полный пример сборки и запуска на C смотрите в [руководстве по C ABI](../../how-to/embed-via-c-abi/), а header-only обёртку в [руководстве по C++](../../how-to/embed-in-cpp/).
