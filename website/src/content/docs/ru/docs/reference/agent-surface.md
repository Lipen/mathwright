---
title: "Справочник по поверхности для агентов"
description: "Mathwright предоставляет один детерминированный набор операций для моделей, агентов и автоматизации."
---

Mathwright предоставляет один детерминированный набор операций для моделей, агентов и автоматизации.
Крейт `mathwright-agent` владеет конвертом, артефактами и общим контрактом рендера, а тонкий фасад `mathwright` реэкспортирует независимые от бэкенда помощники ядра.
`mathwright-agent` собирается без бэкенда рендера для использования конверта, capabilities, инспекции и проверки, а features `svg`, `pdf`, `raster` и `render` включают отрисовку артефактов.
Фильтры инспекции, масштабирование пиксельных измерений и проверка живут в `mathwright-core` и остаются доступны из фасада без бэкенда рендера.
CLI, Rust API и MCP-хост используют общие входы, лимиты, диагностики и JSON-конвенции.
Внутренняя Scene никогда не входит в этот публичный JSON-контракт.
Машиночитаемый индекс документации для моделей публикуется по адресу [`llms.txt`](/mathwright/llms.txt).

## Конверт ответа

Каждая команда с `--json` пишет один конверт `agent-response/1` в stdout.
Успешные операции ставят `ok` в `true` и возвращают payload в `result`.
Неуспешные операции ставят `ok` в `false`, оставляют stdout валидным JSON и кладут структурированные диагностики в `diagnostics`.
С `--json` любая ошибка CLI, включая разбор аргументов, использование и файловый ввод-вывод, пишет один конверт ошибки в stdout.
Код выхода `0` появляется только с `ok: true`, код 1 сообщает об ошибках движка или проверки, а код 2 сообщает об ошибках использования CLI, окружения или файлового ввода-вывода хоста.

```json
{
  "schema_version": "agent-response/1",
  "ok": true,
  "result": {},
  "diagnostics": [],
  "artifacts": [],
  "engine": {
    "version": "0.6.0",
    "build_hash": "local",
    "schemas": {
      "math_ir": "math-ir/1",
      "model": "math-model/1",
      "fonts": "fonts/1",
      "tex": "tex/1",
      "ast_json": "ast-json/1",
      "mathml": "mathml/1",
      "unicode_math": "unicodemath/1",
      "typst_math": "typst-math/1",
      "omml": "omml/1",
      "ascii_math": "asciimath/1",
      "diagnostic": "diagnostic/1",
      "measurements": "measurements/1",
      "draw_commands": "draw-commands/1",
      "parsed_input": "parsed-input/1",
      "inspection": "inspection/1",
      "validation": "validation/1",
      "speech": "speech/1",
      "inline_fragments": "inline-fragments/1"
    }
  }
}
```

`capabilities/1` перечисляет публичные контракты, а внутренние версии Scene и вёрстки остаются внутренними.
Массив `diagnostics` разделяется с библиотекой и каждым платформенным адаптером.
Каждая диагностика использует `diagnostic/1` с полями `code`, `stage`, `severity`, `message`, `span`, необязательными `line`, `column`, `format` и `path` и `details`.
Данные команды, лимита ресурса и отсутствующего глифа живут в объекте `details`, а не в развёрнутых полях.
Неподдерживаемая команда использует `{"command": "..."}`, лимит ресурса использует `{"limit_name": "input_bytes", "limit": 4, "actual": 5}`, а отсутствующий глиф использует `glyph_font`, кодовую точку, id или имя глифа и `context`.
Потери это предупреждающие диагностики с `details.loss` и `path` верхнего уровня, а не отдельный wire-объект `losses`.
Ошибки использования хоста используют `code = "invalid_argument"` и `stage = "host"`, а ошибки файлового ввода-вывода используют `code = "io"` и `stage = "host"`.
Ошибки преамбулы ставят `details.source = "preamble"` и включают `path` верхнего уровня для файловых преамбул.

## Операции

| Команда | Назначение | Payload результата |
|---|---|---|
| `version` | Идентичность сборки и схем | Версия движка, build hash и версии схем |
| `capabilities` | Контракт и лимиты хоста | Документ `capabilities/1` или конверт с `--json` |
| `parse` | Вход в канонический Math IR | `ParsedInput` с `schema_version`, документом, source map и диагностиками |
| `validate` | Проверка разбора без вёрстки | `ValidationReport` с `schema_version`, валидностью, форматом и диагностиками |
| `inspect` | IR, виртуальная модель, шрифты и диагностики | `Inspection` с `schema_version` и необязательным фильтром |
| `measure` | Inline-метрики вёрстки без отрисовки | `Measurements` в `em` с `baseline`, `ink_bounds`, `layout_fingerprint` и необязательным пиксельным payload-ом |
| `fragments` | Разбиваемые inline-фрагменты для paragraph-движка хоста | `inline-fragments/1` с фрагментами, промежутками и приоритетами разрывов |
| `render` | Векторные, растровые и семантические артефакты | Метрики, диагностики и метаданные артефактов |
| `hash` | Детерминированный fingerprint артефакта | Одна запись `Artifact` с SHA-256 |
| `verify` | Проверка файла или корпуса | Отчёт по формулам, ошибкам и детерминизму |

CLI также предоставляет `export`, который пишет детерминированный текст TeX, UnicodeMath или OMML для разобранного входа и возвращает `text`, `format` и `losses` в той же обёртке.
Команда `speech` возвращает базовый английский текст в обычном режиме и `{ text, document }` с провалидированным планом `speech/1` в режиме `--json`.

`parse`, `validate`, `inspect`, `measure`, `fragments`, `hash` и `verify` принимают `--input-file` или позиционный вход там, где это применимо.
Все операции по умолчанию используют `tex`.
Выбор входного формата использует `--format` со значениями `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` или явный `auto`.
`auto` запускается только при явном выборе и никогда не перекрывает явный формат.
`inspect` и `measure` работают без бэкенда рендера.
Request-scoped TeX-преамбулы входят через `--preamble <FILE>` в CLI и через `preamble` или `preamble_file` в MCP.

## Артефакты

`render` и `hash` сообщают метаданные артефактов в массиве `artifacts` конверта.
Каждый артефакт содержит `kind`, `format`, `size`, `sha256` и `engine_version`.
Растровые артефакты также сообщают `width` и `height`.
При указании выходного пути запись артефакта включает `path`.

| Вид | Формат | Примечания |
|---|---|---|
| `svg` | `svg` | Векторный path-only SVG без встроенных шрифтов, использующий `currentColor`, если цвет не задан |
| `pdf` | `pdf` | Векторный PDF с разрешёнными цветами |
| `png` | `png` | Закодированный PNG |
| `rgba` | `raw-rgba` | Прямые байты RGBA плюс пиксельные размеры |
| `canvas-commands` | `json` | JSON `draw-commands/1` для Canvas и Path2D |
| `mathml` | `mathml` | Документ MathML Core для доступности |

SHA-256 считается по точным байтам артефакта.
Повторные запуски с тем же входом, байтами шрифтов, опциями и сборкой дают идентичные хеши.

`canvas-commands` использует публичную схему `draw-commands/1` с snake_case полями `schema_version`, `units`, `paint`, `width`, `height`, `ascent`, `descent` и `items` с полями `d`, `fill`, `stroke` и `stroke_width`.
Агентский рендерер по умолчанию выдаёт пиксельные единицы.
При указании `--color` цвета разрешаются в явные CSS hex-значения.
Без `--color` цвет чернил по умолчанию использует `currentColor`, а явные цвета сцены остаются hex.
Остальные хосты могут запросить `units: "em"` и `paint: "theme"` через свои опции draw commands, чтобы одну вёрстку масштабировать и перекрашивать без новой вёрстки.

## Лимиты

Лимиты ресурсов сообщаются `mathwright capabilities --json` с активными лимитами и двумя именованными профилями в `limits_profiles`.
Профили это `default` и `untrusted` с точными значениями в [справочнике по ошибкам и лимитам](../errors-and-limits/).
CLI принимает `--profile <default|untrusted>` до индивидуальных флагов лимитов.
Флаги лимитов CLI только ужесточают выбранный профиль и никогда не отключают защиту.
Отклонённые значения выше выбранного профиля дают ошибку использования.
Инструменты формул MCP по умолчанию используют профиль `untrusted` и принимают другой профиль плюс частичный объект `limits` на один вызов.

| Флаг | Поле |
|---|---|
| `--profile` | Именованный профиль, применяемый до индивидуальных лимитов |
| `--max-input-bytes` | `max_input_bytes` |
| `--max-scene-items` | `max_scene_items` |
| `--max-recursion-depth` | `max_recursion_depth` |
| `--max-depth` | `max_depth` |
| `--max-nodes` | `max_nodes` |
| `--max-source-map-entries` | `max_source_map_entries` |
| `--max-fonts` | `max_fonts` |
| `--max-font-bytes` | `max_font_bytes` |
| `--max-grid-rows` | `max_grid_rows` |
| `--max-grid-columns` | `max_grid_columns` |
| `--max-output-bytes` | `max_output_bytes` |
| `--max-assembly-extenders` | `max_assembly_extenders` |
| `--max-dimension-px` | `max_dimension_px` |
| `--max-pixels` | `max_pixels` |
| `--max-font-size-px` | `max_font_size_px` |
| `--max-cache-entries` | `max_cache_entries` |

Для недоверенного входа рекомендуемый поток: сначала `validate` с выбранным профилем и преамбулой, затем `render` или `layout` с той же политикой.

## Фильтры инспекции

`inspect` принимает управление секциями и размером для больших ответов.
`--section` выбирает одну или несколько секций из `document`, `model`, `fonts` и `diagnostics`.
`--depth` ограничивает глубину дерева виртуальной модели.
`--limit` и `--offset` пагинируют списки и добавляют объект `pagination` с `offset`, `limit`, `truncated` и необязательным `depth`.
Отфильтрованный результат остаётся валидным JSON и сохраняет те же имена полей для выбранных секций.

## Правила сравнения

Сравнение артефактов это строгое побайтовое сравнение, когда хеши должны совпадать.
Семантическое сравнение Math IR игнорирует записи source map и порядок диагностик, сохраняя виды узлов, роли, presentation hints, стили и текст.
Сравнение виртуальной модели игнорирует spans исходника и порядок диагностик, сохраняя роли блоков, геометрию, ink bounds и структуру детей.
Общие операции используют одни схемы и правила сравнения на всех хостах, а хостовые помощники остаются вне общего контракта артефактов.

## Версионированные схемы

Опубликованные схемы лежат рядом с документацией в [`schemas/`](/mathwright/docs/reference/schemas/).

| Схема | Файл | Версия |
|---|---|---|
| Конверт ответа агента | [`agent-response-1.json`](/mathwright/docs/reference/schemas/agent-response-1.json) | `agent-response/1` |
| Вход AST JSON | [`ast-json-1.json`](/mathwright/docs/reference/schemas/ast-json-1.json) | `ast-json/1` |
| Канонический Math IR | [`math-ir-1.json`](/mathwright/docs/reference/schemas/math-ir-1.json) | `math-ir/1` |
| Виртуальная модель | [`math-model-1.json`](/mathwright/docs/reference/schemas/math-model-1.json) | `math-model/1` |
| Диагностики | [`diagnostic-1.json`](/mathwright/docs/reference/schemas/diagnostic-1.json) | `diagnostic/1` |
| Capabilities | [`capabilities-1.json`](/mathwright/docs/reference/schemas/capabilities-1.json) | `capabilities/1` |
| Измерения | [`measurements-1.json`](/mathwright/docs/reference/schemas/measurements-1.json) | `measurements/1` |
| Отчёт о шрифтах | [`fonts-1.json`](/mathwright/docs/reference/schemas/fonts-1.json) | `fonts/1` |
| Draw commands | [`draw-commands-1.json`](/mathwright/docs/reference/schemas/draw-commands-1.json) | `draw-commands/1` |
| Speech plan | [`speech-1.json`](/mathwright/docs/reference/schemas/speech-1.json) | `speech/1` |
| Inline fragments | [`inline-fragments-1.json`](/mathwright/docs/reference/schemas/inline-fragments-1.json) | `inline-fragments/1` |

Версии схем независимы от версии пакета.
Суффикс `/N` покрывает форму и смысл полей.
Необязательные поля можно добавлять в пределах `/N`, а удаление, переименование или смена типа или смысла поля требует `/N+1`.
Закрытые строковые перечисления остаются закрытыми в пределах `/1`, а данные расширения принадлежат `details` или `extensions`.
Wire-поля используют snake_case.

## MCP-хост

`mathwright-mcp` это тонкий stdio MCP-хост поверх тех же операций и конверта ответа.
Он владеет только фреймингом JSON-RPC, схемами инструментов и ограничением путей.
Он предоставляет `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `fragments`, `render`, `hash` и `verify`.
Каждый инструмент возвращает один JSON payload `agent-response/1` в текстовом содержимом MCP и ставит MCP `isError` из `ok`.
Хост не держит постоянного состояния движка между вызовами и не обращается к сети.
Файловые аргументы разрешаются только внутри `MATHWRIGHT_MCP_ROOT`, или внутри текущей рабочей директории, когда эта переменная не задана. Пути вне этого корня отклоняются.
Инструменты формул по умолчанию используют `tex` и профиль лимитов `untrusted`.
`profile` выбирает `default` или `untrusted`, а `limits` это частичный объект, примешиваемый поверх профиля на один вызов.
`parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify` принимают `preamble` инлайн-текстом или `preamble_file` внутри разрешённого корня, при этом инлайн `preamble` имеет приоритет при наличии обоих.
`inspect` принимает `sections`, `depth`, `limit` и `offset`.
Провал компиляции преамбулы возвращает конверт ошибки с `ok: false`, `details.source = "preamble"` и не останавливает сервер.
Хостовые ошибки MCP используют `invalid_argument` для аргументов и ограничения путей и `io` для чтения файлов, а ошибки загрузки и выбора шрифтов сохраняют виды и коды движка.
Ошибки протокола JSON-RPC остаются объектами ошибок JSON-RPC.
Входные команды CLI используют `--preamble <FILE>` для той же ограниченной TeX-преамбулы.
CLI и MCP принимают необязательную ширину и выравнивание переноса display-строки через `--wrap-width <EM>`, `--wrap-align center|left` и `wrapWidth`, `wrapAlign` для команд и инструментов, выполняющих вёрстку; выравнивание требует ширину.

Смотрите [использование Mathwright из агентов](../../how-to/use-mathwright-from-agents/) для запускаемого рабочего процесса и [справочник CLI](../cli/) для флагов.
