---
title: "Справочник по ошибкам и лимитам"
description: "Все API, которые могут завершиться ошибкой, возвращают MathwrightError."
---

## Тип ошибки

Все API, которые могут завершиться ошибкой, возвращают `MathwrightError`.
Он живёт в `mathwright-font`, поэтому шрифтовой слой, ядро, адаптеры и FFI используют один тип.

| Вариант | Поля | Префикс сообщения |
|---|---|---|
| `Parse` | `message`, `offset`, `line`, `col` | `parse error at <line>:<col>:` |
| `Unsupported` | `command`, `offset` | `unsupported command: \` + command |
| `MissingGlyph` | `font`, `what: GlyphRef`, `context` | `missing glyph:` |
| `Font` | `message` | `font error:` |
| `ResourceLimit` | `kind: LimitKind`, `limit`, `actual` | `resource limit exceeded:` |
| `Frontend` | `code`, `message`, `offset`, `path`, `format` | сообщение, зависящее от формата |
| `Scene` | `message` | `scene error:` |
| `Render` | `message` | `render error:` |
| `Internal` | `message` | `internal error:` |

`error.message()` возвращает стабильную английскую строку-префикс, а `Display` делегирует ей.
Смещения `Parse` это байтовые позиции во входе UTF-8, а `line` и `col` считаются с единицы, причём `col` считается в символах.

`GlyphRef` бывает `Char(char)`, `Glyph(u32)` или `Name(String)`, и его `Display` печатает `U+XXXX 'c'`, `glyph #id` или имя.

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

`LimitKind::as_str` возвращает стабильные имена: `input_bytes`, `scene_items`, `recursion_depth`, `assembly_extenders`, `dimension`, `pixels`, `font_size`, `nodes`, `depth`, `source_map_entries`, `fonts`, `font_bytes`, `grid_rows`, `grid_columns`, `output_bytes` и `cancelled`.
`Cancelled` сообщает об отмене фоновой задачи OHOS из-за смены поколения шрифта.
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
Адаптеры отображают эти категории в числовые коды.

## Коды ошибок адаптеров

| Вид | Код | Смещения |
|---|---|---|
| `invalid_argument` | 1 | нет |
| `parse` | 2 | да |
| `unsupported` | 3 | да |
| `missing_glyph` | 4 | нет |
| `font` | 5 | нет |
| `resource_limit` | 6 | нет |
| `scene` | 7 | нет |
| `render` | 8 | нет |
| `internal` | 9 | нет |
| `ir` | 10 | нет |
| `frontend` | 11 | да |

WASM бросает `Error` с `name = "MathwrightError"`, `kind`, `code` и необязательным `offset`.
OHOS бросает нативные ошибки с сообщением `<message>` или `MW:<code>:<message>` и `MW:<code>@<offset>:<message>`.
Помощник OHOS `parseMathwrightError(error)` возвращает `{ code, offset?, message }` и по умолчанию ставит код 9 для неизвестных сообщений.
C ABI возвращает значения `mw_status`, такие как `MW_OK`, `MW_ERR_PARSE`, `MW_ERR_UNSUPPORTED`, `MW_ERR_MISSING_GLYPH`, `MW_ERR_FONT`, `MW_ERR_RESOURCE_LIMIT`, `MW_ERR_IR`, `MW_ERR_FRONTEND`, `MW_ERR_SCENE` и `MW_ERR_RENDER`.
Ошибки фронтенда сохраняют стабильный машинный код, байтовый диапазон или структурированный путь в исходнике и выбранный входной формат.
Ошибки фронтенда Typst math используют стабильные коды `typst_*` со стадией `input`, форматом `typst-math` и байтовыми диапазонами в исходном вводе.
Ошибки фронтенда OMML используют `omml_syntax`, `omml_invalid_structure`, `omml_unsupported`, `omml_invalid_property` и `omml_ir_invalid` со стадией `input`, форматом `omml` и байтовыми диапазонами, а предупреждения о потерях используют `dropped_visual_property`, `approximated_style` и `dropped_document_hint`.
Новые команды TeX используют `parse` для `\middle` не на месте и некорректных аргументов, `invalid_argument` для некорректной толщины или разделителей `\genfrac` и `unsupported` для неподдерживаемых стилей `\genfrac`.
Их диагностика содержит байтовые диапазоны, имя команды и подробности аргумента там, где это применимо, со стадией `input`.
Значения опций Typst math проверяются на типы, диапазоны, дубликаты и обязательные аргументы, а неподдерживаемые конструкции возвращают `typst_unsupported`.

## Коды выхода CLI

| Код выхода | Значение |
|---|---|
| 0 | Успех |
| 1 | Ошибка разбора формулы, вёрстки, проверки или несовпадение корпуса |
| 2 | Ошибка использования CLI, ввода-вывода файлов или окружения |

С `--json` ошибки разбора, вёрстки, лимитов отрисовки и проверки пишут одну обёртку [`agent-response/1`](../agent-surface/) в stdout с `ok: false` и структурированными диагностиками.
Диагностики содержат `code`, `stage`, `severity`, `message`, `span`, `input_format` и `details`.
Без `--json` новые команды для агентов печатают структурированный JSON диагностик в stderr, а `render --inspect` сохраняет свой устаревший JSON ошибок. `verify-font --corpus` завершается с кодом 1, когда любая формула корпуса отличается от эталонного шрифта.
