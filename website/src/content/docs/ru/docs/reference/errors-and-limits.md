---
title: "Справочник по ошибкам и лимитам"
description: "Все падающие API разделяют diagnostic/1, типизированные поля ошибок, профили лимитов и поток validate-first."
---

## Модель ошибок

Все падающие Rust API возвращают `MathwrightError`.
Он живёт в `mathwright-font`, чтобы слой шрифтов, ядро, адаптеры и FFI разделяли один тип.
`MathwrightError::info(input_format)` преобразует ошибку в канонический дескриптор `ErrorInfo`.
`InputError::info()` делает то же для ошибок frontend-а.
`ErrorInfo::to_diagnostic()` создаёт общий payload `Diagnostic`, который используют конверты агентов, поверхности хостов и отчёты.

| Вариант | Поля | Префикс сообщения |
|---|---|---|
| `InvalidArgument` | `message` | `invalid argument:` |
| `Parse` | `message`, `offset`, `line`, `col` | `parse error at <line>:<col>:` |
| `Unsupported` | `command`, `offset`, `line`, `column` | `unsupported command: \` + command |
| `MissingGlyph` | `font`, `what: GlyphRef`, `context` | `missing glyph:` |
| `Font` | `message` | `font error:` |
| `ResourceLimit` | `kind: LimitKind`, `limit`, `actual` | `resource limit exceeded:` |
| `Frontend` | `code`, `message`, `span`, `path`, `format`, `details`, `line`, `column` | сообщение формата |
| `Ir` | `message` | `ir error:` |
| `Scene` | `message` | `scene error:` |
| `Render` | `message` | `render error:` |
| `Internal` | `message` | `internal error:` |

`error.message()` возвращает стабильный английский префикс, а `Display` делегирует ему.
`MathwrightError::span()` и `offset()` раскрывают байтовый диапазон исходника, когда он есть.
`GlyphRef` это `Char(char)`, `Glyph(u32)` или `Name(String)`, и его `Display` печатает `U+XXXX 'c'`, `glyph #id` или имя.
Файловые и средовые ошибки хостов используют `ErrorInfo` с `kind = io` и `stage = host`, включая ошибки файлов CLI и MCP.

## Поля Diagnostic и ErrorInfo

`Diagnostic` это единый канонический payload для ошибок, предупреждений и явных потерь со схемой [`diagnostic/1`](../schemas/).
`ErrorInfo` добавляет грубую категорию `kind` и те же типизированные поля для структурированных ошибок хостов.

| Поле | Значение |
|---|---|
| `code` | Стабильный конкретный машиночитаемый код |
| `kind` | Грубая категория из `ErrorKind` для `ErrorInfo` |
| `stage` | Стадия обработки: `input`, `ir`, `font`, `layout`, `scene`, `render` или `host` |
| `severity` | `error`, `warning` или `info` для `Diagnostic` |
| `message` | Человекочитаемое английское сообщение |
| `span` | Необязательный UTF-8 байтовый диапазон исходника с `start` и `end` |
| `line`, `column` | Необязательные 1-based строка и колонка в скалярных значениях Unicode |
| `input_format`, `format` | Необязательный идентификатор входного формата |
| `path` | Необязательный структурированный путь или JSON Pointer |
| `details` | Необязательный JSON-объект деталей для вида ошибки |
| `command` | Необязательное имя неподдерживаемой команды |
| `limit_name`, `limit`, `actual` | Типизированные поля лимита ресурса |
| `glyph_font`, `glyph_code_point`, `glyph_id`, `glyph_name` | Типизированные поля отсутствующего глифа |
| `context` | Необязательный контекст вёрстки, шрифта или исходника |

`ErrorInfo::to_diagnostic()` сохраняет типизированные поля и записывает `path` в `details.path`, не теряя остальные ключи details.
Хосты читают типизированные поля напрямую, а не разбирают текст сообщений и не извлекают их из `details_json`.
Ошибки request-scoped преамбулы сохраняют обычную структурированную ошибку с `format = "tex"` и `details.source = "preamble"`.

## Таблица ErrorKind

`ErrorKind` и `mw_status` непрерывны от 1 до 12.
`Cancelled` не входит в общую модель ошибок, а отмена асинхронных обёрток хостов является политикой хоста.
`Io` занимает статус 12, поэтому OHOS `renderRgbaAsync` больше не использует статус 12 для отмены.

| Вид | Код | Статус C ABI | Смещения | Стадия |
|---|---|---|---|---|
| `invalid_argument` | `invalid_argument` | 1 | необязательно | `host` |
| `parse` | `parse` | 2 | да | `input` |
| `unsupported` | `unsupported` | 3 | да | `input` |
| `missing_glyph` | `missing_glyph` | 4 | нет | `font` |
| `font` | `font` | 5 | нет | `font` |
| `resource_limit` | `resource_limit` | 6 | нет | зависит от лимита |
| `scene` | `scene` | 7 | нет | `scene` |
| `render` | `render` | 8 | нет | `render` |
| `internal` | `internal` | 9 | нет | `host` |
| `ir` | `ir` | 10 | нет | `ir` |
| `frontend` | код формата | 11 | да | `input` |
| `io` | `io` | 12 | нет | `host` |

Для всех категорий кроме `frontend` поле `code` равно `kind.as_str()`.
Ошибка frontend-а сохраняет конкретный код вроде `typst_invalid_option` или `omml_syntax`, при этом `kind` остаётся `frontend`, а числовой статус остаётся 11.
`kind` и числовой статус авторитетны, когда одна и та же строка встречается в разных категориях.

## Смещения исходника

Wire-схемы и C ABI всегда сообщают позиции исходника как UTF-8 байтовые spans плюс необязательные 1-based `line` и `column` в скалярных значениях Unicode.
Поля C ABI `span_start` и `span_end` заданы в байтах, а `line` и `column` равны `0`, когда отсутствуют.
Исключения JavaScript, OpenHarmony, JVM и Android используют локальные UTF-16 единицы для `offset` и `span`, чтобы редактор применял их прямо к строкам.
Эти ошибки хостов также отдают `byte_span` в UTF-8 байтах для сверки с wire-схемами и смещениями C ABI.
Swift отдаёт локальные `offset` и `span`, используя UTF-16 для входа `String` и UTF-8 байты для входа `Data`, плюс `byteSpan` из C ABI.
Одна система координат исходника служит диагностике разбора, spans trace, click-to-edit и прямоугольникам выделения.

## Потери и предупреждения

Потери не являются отдельным форматом на проводе.
Каждая потеря это предупреждающий `Diagnostic` со стадией `input`, severity `warning`, выбранным входным форматом и `details.loss` с классом потери.
`details.path` несёт структурированный путь, когда он есть.
Классы потерь: `unsupported_construct`, `dropped_attribute`, `approximated_hint`, `defaulted_style`, `text_fallback` и `extension_ignored`.
`validate`, `inspect`, конверты агентов и объекты ошибок хостов используют одни и те же записи `diagnostic/1`.
Предупреждения возвращаются вместе с результатом операции, а не хранятся в общем состоянии движка.
Предупреждения вёрстки C ABI принадлежат Scene и читаются через `mw_scene_warnings_json`.
Предупреждения MathML в C ABI возвращаются через необязательный буфер `out_warnings` функции `mw_engine_render_mathml`.
Остальные хосты возвращают предупреждения рядом с результатами `layout`, `renderSvg`, `renderRgba` и `renderMathMl`.

`text_missing_glyph` это предупреждение вёрстки для непокрытого кластера `\text{}`, который откатывается к `.notdef` из первого доступного текстового шрифта.
Оно несёт `glyph_code_point`, `context = "\\text{}"` и details с `cluster` и `tried_font_ids`.
Отсутствующий математический глиф остаётся фатальной ошибкой `MissingGlyph` с типизированными полями шрифта, глифа и контекста.
`layout_warning` покрывает нефатальные приближения вёрстки вроде масштабированного fallback для отсутствующего stretchy-варианта.

## Реестр стабильных кодов

Основные коды ошибок это имена `ErrorKind`: `invalid_argument`, `parse`, `unsupported`, `missing_glyph`, `font`, `resource_limit`, `scene`, `render`, `internal`, `ir`, `frontend` и `io`.
Стабильные коды ошибок frontend-ов используют префиксы форматов.

| Формат | Семейства кодов ошибок |
|---|---|
| `tex` | `parse`, `invalid_argument`, `unsupported` с `kind = frontend`, когда их поднял frontend |
| `ast-json` | `ast_json_syntax`, `ast_json_schema`, `ast_json_unknown_field`, `ast_json_unknown_node`, `ast_json_unsupported_version`, `ast_json_ir_invalid` |
| `mathml` | `mathml_xml`, `mathml_unknown_element`, `mathml_unknown_attribute`, `mathml_unknown_entity`, `mathml_unsupported`, `mathml_ir_invalid` и связанные структурные коды `mathml_*` |
| `unicodemath` | `unicodemath_ambiguous`, `unicodemath_missing_operand`, `unicodemath_unclosed`, `unicodemath_unsupported`, `unicodemath_unknown_character`, `unicodemath_invalid_matrix`, `unicodemath_duplicate_script`, `unicodemath_ir_invalid` |
| `typst-math` | `typst_syntax`, `typst_unexpected_token`, `typst_unexpected_dollar`, `typst_unknown_name`, `typst_unknown_symbol`, `typst_unsupported`, `typst_missing_operand`, `typst_invalid_option`, `typst_duplicate_attachment`, `typst_unclosed`, `typst_ir_invalid` |
| `omml` | `omml_syntax`, `omml_invalid_structure`, `omml_unsupported`, `omml_invalid_property`, `omml_ir_invalid` |
| определение | `auto_format_ambiguous`, `input_format_unsupported`, `invalid_utf8` |

Стабильные коды потерь и предупреждений используют префиксы форматов или имена вёрстки.

| Код | Класс | Значение |
|---|---|---|
| `approx_hint` | `approximated_hint` | Подсказка или псевдоним заменены нейтральным приближением |
| `dropped_attribute` | `dropped_attribute` | Распознанный атрибут не представлен в Math IR |
| `defaulted_style` | `defaulted_style` | Отсутствующий стиль получает детерминированное значение по умолчанию |
| `extension_ignored` | `extension_ignored` | Неизвестное расширение игнорируется по правилам формата |
| `dropped_visual_property` | `dropped_attribute` | Визуальное свойство Office отброшено OMML |
| `approximated_style` | `approximated_hint` | Стиль run OMML приближён |
| `dropped_document_hint` | `dropped_attribute` | Подсказка документа OMML отброшена |
| `text_missing_glyph` | предупреждение | Кластер `\text{}` не покрыт цепочкой и использует `.notdef` |
| `layout_warning` | предупреждение | Нефатальное приближение вёрстки |

Реестр проверяется тестами frontend-ов и ядра, валидацией JSON-схем и проверками паритета capabilities.
Каждый новый стабильный код требует обновления схемы или реестра, теста и записи в документации.

## Лимиты ресурсов

`Limits` управляет защитой парсера, вёрстки, шрифтов и растра.
Он содержит 16 полей `u64`, и каждое поле является буквальным значением во всех хостах.
Нулевое поле отклоняет соответствующую работу вместо выбора значения по умолчанию.
Значения по умолчанию живут в `mathwright_core::limits::Limits::default`.

### Именованные профили

Три именованных профиля встроены в ядро и выставляются через `capabilities.limits_profiles`, API хостов, CLI `--profile` и MCP `profile`.

| Поле | `default` | `untrusted` | `editor` | `LimitKind` |
|---|---|---|---|---|
| `max_input_bytes` | 4096 | 16384 | 65536 | `input_bytes` |
| `max_scene_items` | 4096 | 2048 | 16384 | `scene_items` |
| `max_recursion_depth` | 64 | 32 | 128 | `recursion_depth` |
| `max_depth` | 64 | 32 | 128 | `depth` |
| `max_nodes` | 16384 | 4096 | 65536 | `nodes` |
| `max_source_map_entries` | 4096 | 4096 | 16384 | `source_map_entries` |
| `max_fonts` | 32 | 16 | 64 | `fonts` |
| `max_font_bytes` | 16777216 | 16777216 | 33554432 | `font_bytes` |
| `max_grid_rows` | 128 | 64 | 256 | `grid_rows` |
| `max_grid_columns` | 128 | 64 | 256 | `grid_columns` |
| `max_output_bytes` | 16777216 | 1048576 | 67108864 | `output_bytes` |
| `max_assembly_extenders` | 64 | 32 | 128 | `assembly_extenders` |
| `max_dimension_px` | 8192 | 4096 | 8192 | `dimension` |
| `max_pixels` | 16777216 | 4194304 | 33554432 | `pixels` |
| `max_font_size_px` | 512 | 512 | 1024 | `font_size` |
| `max_cache_entries` | 256 | 64 | 1024 | нет |

`default` совпадает с `Limits::default()` для доверенных локальных вызовов.
`untrusted` это пониженный профиль для формул и фрагментов из моделей и внешних документов, охватывающий вход, глубину, узлы, сетку, выход и растровые лимиты.
`editor` это доверенный профиль редактора с большим кешем, входом и бюджетом шрифтов.
Профиль является отправной точкой, а не полной политикой безопасности, и хост может ужесточить отдельные поля после его выбора.
`set_limits` и `reset_limits` обновляют активный снимок и очищают кеш вёрстки.
Именованный профиль выбирается через `mw_engine_set_limits_profile` или `mw_limits_for_profile` в C ABI, `limitsProfiles` или эквивалентные помощники хостов, CLI `--profile <default|untrusted|editor>` и MCP `profile`.

Инструменты формул MCP по умолчанию используют `untrusted`.
CLI применяет `--profile` первым, а затем отдельные флаги, и отдельные флаги не могут ослабить выбранный профиль.
MCP `limits` принимает частичный объект, поля которого примешиваются поверх выбранного профиля для этого вызова.

### Переопределение на вызов

Общие опции запроса принимают необязательное полное переопределение лимитов для одного вызова.
C ABI передаёт его в `mw_request_options_t.limits`, когда установлен `MW_REQUEST_LIMITS`.
JavaScript-хосты принимают частичный объект `limits` в опциях запроса.
MCP `limits` это частичный объект, примешиваемый поверх выбранного профиля.
Переопределение валидируется до изменения состояния движка и не изменяет лимиты движка.
Результаты, посчитанные с более мягкими лимитами, никогда не переиспользуются для более строгого запроса.
Scene снимает снимок лимитов при вёрстке или десериализации, и операции над этой Scene используют снимок сцены, а не последующие лимиты движка.

### Поток validate-first

Поддерживаемый поток для недоверенного входа: сначала `validate` с выбранным профилем, затем `layout` или `render` с тем же профилем и преамбулой.

```sh
mathwright validate '\frac{a+b}{c}' --json --profile untrusted
mathwright parse 'x+y+z' --json --profile untrusted --max-input-bytes 4
```

MCP принимает ту же политику на вызов.

```json
{
  "name": "validate",
  "arguments": {
    "input": "x+y+z",
    "profile": "untrusted",
    "limits": { "max_input_bytes": 4 }
  }
}
```

Отклонённый вызов возвращает типизированные поля лимита.

```json
{
  "code": "resource_limit",
  "stage": "input",
  "severity": "error",
  "message": "resource limit exceeded: input bytes (limit 4, actual 5)",
  "span": { "start": 0, "end": 5 },
  "limit_name": "input_bytes",
  "limit": 4,
  "actual": 5
}
```

Если `validate` вернул ошибки или предупреждения, клиент показывает их и не вызывает вёрстку для некорректного входа.
Если `validate` прошёл, вёрстка использует те же лимиты и преамбулу, чтобы принятый вход остался принятым.
Этот цикл даёт модели или редактору repair-поток со стабильным кодом, стадией, смещением, именем лимита и командой без второго парсера.

## Ошибки шрифтов и глифов

`Font` сообщает об отсутствующих или некорректных таблицах, таких как отсутствие `MATH`, плохие данные cmap, неподдерживаемые контуры или неверные индексы глифов.
Шрифт без `MATH` отклоняется при регистрации math-шрифта, а текстовым шрифтам таблица `MATH` не нужна.
Отсутствующий математический глиф никогда не откатывается к системному шрифту или текстовой цепочке.
Он становится фатальной ошибкой `MissingGlyph` с типизированными полями шрифта, глифа и контекста.
Непокрытый кластер `\text{}` даёт предупреждение `text_missing_glyph` и `.notdef` из первого доступного текстового шрифта.
Текстовый fallback использует только явно зарегистрированные текстовые шрифты в порядке цепочки, а неявный fallback на math-шрифт для `\text{}` действует только когда не выбран ни один текстовый шрифт.

## Ошибки Scene и рендера

[`Scene`](../scene-format/) внутренний формат и покрывает ошибки валидации `Scene::validate` и проблемы формата postcard или JSON.
`Render` покрывает ошибки бэкенда вроде glyph id вне шрифта, глифа без контура, некорректных данных Scene или ошибки геометрии бэкенда.
Raster и PDF отклоняют `currentColor` с `invalid_argument`.
Адаптеры отображают эти категории в числовые статусы.

## Поверхности ошибок хостов

Ошибки C ABI возвращают `mw_status` и заполняют thread-local снимок `mw_error_info_t`, возвращаемый `mw_last_error_info()`.
Снимок содержит `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start`, `span_end`, `line`, `column`, `command`, `limit_name`, `limit`, `actual`, `glyph_font`, `glyph_code_point`, `glyph_id`, `glyph_name` и `context`.
Указатель и его строки валидны до следующего вызова Mathwright в том же потоке.
`span_start` и `span_end` равны `-1` при отсутствии, `line` и `column` равны `0` при отсутствии, `glyph_font` и `glyph_id` равны `UINT64_MAX` при отсутствии, `glyph_code_point` равен `-1` при отсутствии, а строковые поля равны `NULL` при отсутствии.

C++ `mathwright::Error` выставляет поля C ABI, включая status, code, kind, stage, message, format, path, details JSON, байтовое смещение и типизированные поля.
JVM и Android `MathwrightException` выставляют `code()`, `status()`, `kind()`, `diagnosticCode()`, `stage()`, локальные UTF-16 `offset()` и `span()`, `byteSpan()`, `format()`, `path()`, `detailsJson()`, `line()`, `column()` и типизированные поля лимита и глифа.
Apple `MathwrightError` выставляет `code`, `kind`, `diagnosticCode`, `stage`, `format`, локальные `offset` и `span`, `byteSpan`, `path`, `detailsJson`, `line`, `column`, типизированные поля лимита и глифа и `message`.
WASM, Node и OHOS бросают JS `Error` с `name = "MathwrightError"` и собственными свойствами `status`, `kind`, `code`, `stage`, `message`, локальными UTF-16 `offset` и `span`, `byte_span` и необязательными `format`, `path` и `details`.
Node, WASM и OHOS экспортируют `parseMathwrightError(error)`, который возвращает те же поля.

OHOS оставляет асинхронную отмену политикой хоста вне `ErrorKind` и `mw_status`.
`renderRgbaAsync` отклоняет поставленную в очередь отрисовку, если состояние шрифтов движка изменилось до её старта, хостовой ошибкой, где `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"` и `hostLocal = true`.
Capabilities OHOS объявляют deviation `platform = "ohos"`, `capability = "async-cancel"` с таким наблюдаемым влиянием.
Общий статус 12 остаётся `io`.

Хосты валидируют только свою границу: null-указатели, длины, UTF-8, встроенные NUL там, где нужна C-строка, числовые опции, значения перечислений и ограничение путей.
Ядро валидирует синтаксис входа, семантику IR, лимиты, шрифты и инварианты Scene.
Хосты не переписывают ошибки движка в `invalid_argument` и не разбирают текст сообщений для восстановления структурированных полей.

## Поведение CLI и MCP

| Код выхода | Значение |
|---|---|
| 0 | Успех |
| 1 | Ошибка движка, ошибка компиляции преамбулы или провал проверки |
| 2 | Ошибка использования CLI, файловый ввод-вывод или ошибка окружения |

С `--json` любая ошибка, включая разбор аргументов и файловый ввод-вывод, пишет один конверт [`agent-response/1`](../agent-surface/) в stdout с `ok: false`, а stderr свободен от JSON-ошибок.
Без `--json` ошибки движка печатают структурированный `Diagnostic` JSON в stderr.
Провал компиляции `--preamble <FILE>` это ошибка движка с кодом выхода 1, а чтение файла это хостовая ошибка `io` с кодом выхода 2.
Диагностики преамбулы ставят `details.source = "preamble"` и включают `details.path` для файловых преамбул.

MCP всегда возвращает конверт `agent-response/1` с `ok: false` и `isError: true` при ошибке инструмента и продолжает обслуживать запросы.
Инструменты формул MCP по умолчанию используют профиль `untrusted` и принимают другой профиль плюс частичное переопределение `limits` на один вызов.
Ошибки аргументов и ограничения путей используют `invalid_argument` со `stage = "host"`, ошибки чтения файлов используют `io` со `stage = "host"`, а ошибки регистрации шрифтов, выбора шрифтов и компиляции преамбулы сохраняют свои виды и коды движка.
Ошибки протокола JSON-RPC остаются объектами ошибок JSON-RPC.
