---
title: "Справочник по ошибкам и лимитам"
description: "Все API, которые могут завершиться ошибкой, возвращают MathwrightError или его структурированный дескриптор ErrorInfo."
---

## Тип ошибки

Все API Rust, которые могут завершиться ошибкой, возвращают `MathwrightError`.
Он живёт в `mathwright-font`, поэтому шрифтовой слой, ядро, адаптеры и FFI используют один тип.

`MathwrightError::info(input_format)` преобразует ошибку в канонический дескриптор `ErrorInfo`.
`InputError::info()` делает то же для ошибок фронтенда.
`ErrorInfo::to_diagnostic()` создаёт общую диагностику `Diagnostic` для обёрток ответа агента и отчётов.

| Вариант | Поля | Префикс сообщения |
|---|---|---|
| `Parse` | `message`, `offset`, `line`, `col` | `parse error at <line>:<col>:` |
| `Unsupported` | `command`, `offset` | `unsupported command: \` + command |
| `MissingGlyph` | `font`, `what: GlyphRef`, `context` | `missing glyph:` |
| `Font` | `message` | `font error:` |
| `ResourceLimit` | `kind: LimitKind`, `limit`, `actual` | `resource limit exceeded:` |
| `Frontend` | `code`, `message`, `span`, `path`, `format` | сообщение, зависящее от формата |
| `Scene` | `message` | `scene error:` |
| `Render` | `message` | `render error:` |
| `Internal` | `message` | `internal error:` |

`error.message()` возвращает стабильную английскую строку-префикс, а `Display` делегирует ей.
Смещения `Parse` это байтовые позиции во входе UTF-8, а `line` и `col` считаются с единицы, причём `col` считается в символах.
`MathwrightError::span()` и `offset()` возвращают байтовый диапазон входа, когда он доступен.

`GlyphRef` бывает `Char(char)`, `Glyph(u32)` или `Name(String)`, и его `Display` печатает `U+XXXX 'c'`, `glyph #id` или имя.

## Канонический дескриптор ошибки

`ErrorInfo` является единым структурированным контрактом ошибки для ядра и хостов.

| Поле | Значение |
|---|---|
| `kind` | Грубая категория из `ErrorKind` |
| `code` | Специфичный машинный код |
| `stage` | Стадия обработки: `input`, `ir`, `font`, `layout`, `scene`, `render` или `host` |
| `message` | Человекочитаемое английское сообщение |
| `span` | Необязательный байтовый диапазон в исходном входе |
| `format` | Необязательный идентификатор входного формата |
| `path` | Необязательный структурированный путь или JSON Pointer |
| `details` | Необязательный JSON-объект деталей, зависящих от категории |

`code` равен `kind.as_str()` для всех категорий кроме `frontend`, где сохраняется специфичный код фронтенда, например `typst_invalid_option` или `omml_syntax`.
Строка `code` не уникальна между категориями: ошибка опции TeX-фронтенда может иметь `code = "invalid_argument"` с `kind = "frontend"` и статусом 11, а проверка аргументов хоста использует `kind = "invalid_argument"` и статус 1.
`kind` и числовой статус авторитетны, когда одна и та же строка встречается в разных категориях.
`ErrorInfo::to_diagnostic()` записывает `path` в `details.path`, не теряя остальные ключи `details`.

| Категория | Код | Статус C ABI | Смещения | Уровень |
|---|---|---|---|---|
| `invalid_argument` | `invalid_argument` | 1 | нет | граница хоста |
| `parse` | `parse` | 2 | да | ядро |
| `unsupported` | `unsupported` | 3 | да | ядро |
| `missing_glyph` | `missing_glyph` | 4 | нет | ядро |
| `font` | `font` | 5 | нет | ядро |
| `resource_limit` | `resource_limit` | 6 | нет | ядро |
| `scene` | `scene` | 7 | нет | ядро |
| `render` | `render` | 8 | нет | ядро |
| `internal` | `internal` | 9 | нет | ядро |
| `ir` | `ir` | 10 | нет | ядро |
| `frontend` | специфичный код фронтенда, например `typst_*` | 11 | да | ядро |
| `cancelled` | `cancelled` | 12 | нет | хост |
| `io` | `io` | 13 | нет | хост |

## Предупреждения

Диагностики используют `Diagnostic { code, stage, severity, message, span, input_format, details }` со схемой [`diagnostic/1`](../schemas/).
Они возвращаются в `LayoutOutput.diagnostics`, `Inspection.diagnostics`, отчётах валидации и обёртках ответа агента.
Потери фронтенда становятся предупреждающими диагностиками со стадией `input`, уровнем `warning` и выбранным входным форматом.
Типичные предупреждения покрывают явные приближения фронтенда, запасной вариант для стилизованных глифов и отсутствующие глифы `\text{}`, отрисованные как `.notdef`.

Диагностики лимитов ресурсов включают `details.limit_name`, `details.limit` и `details.actual`.
Диагностики отсутствующих глифов включают `details.font`, `details.glyph`, `details.context` и `details.required_capability`.
Для `GlyphRef::Char` поле `details.glyph` содержит `char` и `code_point`.
Для `GlyphRef::Glyph` оно содержит `glyph_id`.
Для `GlyphRef::Name` оно содержит `name`.
Структурированные ошибки фронтенда включают `details.path`, когда путь доступен.

## Лимиты ресурсов

`Limits` управляет защитой парсера, вёрстки и растеризации.
Значения по умолчанию живут в `mathwright_core::limits::Limits::default`.

| Поле | По умолчанию | LimitKind | Действие |
|---|---|---|---|
| `max_input_bytes` | 4096 | `InputBytes` | Отклоняет вход большего размера до разбора |
| `max_scene_items` | 4096 | `SceneItems` | Отклоняет Scene со слишком большим числом элементов рисования |
| `max_recursion_depth` | 64 | `RecursionDepth` | Отклоняет более глубокую вложенность групп и команд |
| `max_nodes` | 16384 | `Nodes` | Отклоняет более крупные деревья Math IR |
| `max_depth` | 64 | `Depth` | Отклоняет более глубокие деревья Math IR и структурированные входы |
| `max_source_map_entries` | 4096 | `SourceMapEntries` | Отклоняет более крупные карты исходников |
| `max_grid_rows` | 128 | `GridRows` | Отклоняет сетки с большим числом строк |
| `max_grid_columns` | 128 | `GridColumns` | Отклоняет сетки с большим числом столбцов |
| `max_fonts` | 32 | `Fonts` | Отклоняет большее число зарегистрированных шрифтов |
| `max_font_bytes` | 16777216 | `FontBytes` | Отклоняет более крупные данные зарегистрированного шрифта |
| `max_output_bytes` | 16777216 | `OutputBytes` | Отклоняет более крупные отрисованные артефакты |
| `max_assembly_extenders` | 64 | `AssemblyExtenders` | Отклоняет слишком большие сборки растяжимых глифов |
| `max_dimension_px` | 8192 | `Dimension` | Отклоняет растровые изображения с большей стороной |
| `max_pixels` | 16777216 | `Pixels` | Отклоняет растровые изображения с большим числом пикселей |
| `max_font_size_px` | 512 | `FontSize` | Отклоняет больший масштаб отрисовки |
| `max_cache_entries` | 256 | нет | Ёмкость кэша вёрстки по числу записей |

`LimitKind::as_str` возвращает стабильные имена: `input_bytes`, `scene_items`, `recursion_depth`, `assembly_extenders`, `dimension`, `pixels`, `font_size`, `nodes`, `depth`, `source_map_entries`, `fonts`, `font_bytes`, `grid_rows`, `grid_columns` и `output_bytes`.
Движок обеспечивает лимиты входа, кэша и разбора, а растровый бэкенд обеспечивает лимиты пикселей, размеров и размера шрифта.
Флаги лимитов CLI только ужесточают значения по умолчанию и перечислены в [справочнике по CLI](../cli/).

## Ошибки шрифтов и глифов

`Font` сообщает об отсутствующих или повреждённых таблицах, например об отсутствующей `MATH`, плохих данных cmap, неподдерживаемых контурах или неверных индексах глифов.
Шрифт без `MATH` отклоняется при регистрации.
При отсутствии математического глифа запасного перехода к системному шрифту нет.
В зависимости от контекста это становится `MissingGlyph` или глифом `.notdef` с предупреждением.

## Ошибки Scene и отрисовки

[`Scene`](../scene-format/) охватывает сбои валидации из `Scene::validate` и проблемы форматов postcard или JSON.
`Render` охватывает сбои бэкенда, такие как идентификатор глифа вне шрифта, глиф без контура, некорректные данные Scene или геометрический сбой бэкенда.
Адаптеры отображают эти категории в числовые статусы.

## Поверхности ошибок хостов

Сбои C ABI возвращают `mw_status` и заполняют потокобезопасный снимок `mw_error_info_t`, который возвращает `mw_last_error_info()`.
Снимок содержит `status`, `code`, `kind`, `stage`, `message`, `format`, `path`, `details_json`, `span_start` и `span_end`.
Указатель и его строки валидны до следующего вызова Mathwright на том же потоке.
`span_start` и `span_end` равны `-1`, когда диапазона нет, а `format`, `path` и `details_json` равны `NULL`, когда поле отсутствует.
`mw_last_error()` остаётся для устаревшего короткого сообщения.

C++ `mathwright::Error` предоставляет `status()`, `code()`, `kind()`, `stage()`, `what()`, `format()`, `path()`, `details_json()` и `offset()`.
JVM и Android `MathwrightException` предоставляет `code()` (`ErrorCode`), `status()`, `kind()`, `diagnosticCode()`, `stage()`, `offset()`, `format()`, `path()` и `detailsJson()`.
Apple `MathwrightError` предоставляет `code`, `kind`, `diagnosticCode`, `stage`, `format`, `offset`, `path`, `detailsJson` и `message`.

WASM, Node и OHOS бросают JS `Error` с `name = "MathwrightError"` и собственными свойствами `status`, `kind`, `code`, `stage`, `message` и необязательными `offset`, `span`, `format`, `path` и `details`.
Node и OHOS также экспортируют `parseMathwrightError(error)`, который возвращает те же поля и сохраняет запасной разбор устаревших сообщений `MW:<code>@<offset>:`.
OHOS бросает `cancelled` со статусом 12, когда фоновая отрисовка отменяется из-за смены поколения шрифта.

Хосты проверяют только свою границу: null-указатели, длины, UTF-8, встроенный NUL там, где нужна C-строка, числовые опции, значения enum и ограничение путей.
Ядро проверяет синтаксис входа, семантику IR, лимиты, шрифты и инварианты Scene.
Хосты не переписывают ошибки движка в `invalid_argument` и не разбирают текст сообщений для восстановления структурированных полей.

## Поведение CLI и MCP

| Код выхода | Значение |
|---|---|
| 0 | Успех |
| 1 | Ошибка движка, ошибка компиляции преамбулы или проваленная проверка |
| 2 | Ошибка использования CLI, ввода-вывода файлов или окружения |

С `--json` любой провал, включая разбор аргументов и файловый ввод-вывод, пишет одну обёртку [`agent-response/1`](../agent-surface/) в stdout с `ok: false`, а stderr остаётся без JSON-ошибок.
Без `--json` ошибки движка печатают структурированный JSON `Diagnostic` в stderr.
Неудачная компиляция `--preamble <FILE>` является ошибкой движка с кодом выхода 1, а чтение файла является ошибкой хоста `io` с кодом выхода 2.
Диагностика преамбулы ставит `details.source = "preamble"` и включает `details.path` для файловых преамбул.

MCP всегда возвращает обёртку `agent-response/1` с `ok: false` и `isError: true` при ошибке инструмента и продолжает обслуживать запросы.
Ошибки аргументов и ограничения путей используют `invalid_argument` со стадией `host`, ошибки чтения файлов используют `io` со стадией `host`, а ошибки регистрации шрифта, выбора шрифта и компиляции преамбулы сохраняют свои категории и коды движка.
Ошибки протокола JSON-RPC остаются объектами ошибок JSON-RPC.

## Коды ошибок фронтендов

Ошибки фронтендов сохраняют стабильный машинный код, байтовый диапазон или структурированный путь в исходнике и выбранный входной формат.
Ошибки фронтенда Typst math используют стабильные коды `typst_*` со стадией `input`, форматом `typst-math` и байтовыми диапазонами в исходном вводе.
Ошибки фронтенда OMML используют `omml_syntax`, `omml_invalid_structure`, `omml_unsupported`, `omml_invalid_property` и `omml_ir_invalid` со стадией `input`, форматом `omml` и байтовыми диапазонами, а предупреждения о потерях используют `dropped_visual_property`, `approximated_style` и `dropped_document_hint`.
Новые команды TeX используют `parse` для `\middle` не на месте и некорректных аргументов, `invalid_argument` для некорректной толщины или разделителей `\genfrac` и `unsupported` для неподдерживаемых стилей `\genfrac`.
Их диагностика содержит байтовые диапазоны, имя команды и подробности аргумента там, где это применимо, со стадией `input`.
Значения опций Typst math проверяются на типы, диапазоны, дубликаты и обязательные аргументы, а неподдерживаемые конструкции возвращают `typst_unsupported`.
