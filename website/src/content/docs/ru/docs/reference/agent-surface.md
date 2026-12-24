---
title: "Справочник по поверхности для агентов"
description: "Mathwright предоставляет моделям, агентам и автоматизации один детерминированный набор операций."
---

Mathwright предоставляет моделям, агентам и автоматизации один детерминированный набор операций.
Крейт `mathwright-agent` отвечает за обёртку, артефакты и общие контракты отрисовки, а тонкий фасад `mathwright` реэкспортирует независимые от бэкенда помощники ядра. `mathwright-agent` собирается без какого-либо бэкенда отрисовки для работы с обёрткой, возможностями, инспекцией и проверкой, а функции `svg`, `pdf`, `raster` и `render` включают отрисовку артефактов.
Фильтры инспекции, масштабирование пиксельных измерений и проверка живут в `mathwright-core` и доступны из фасада без бэкенда отрисовки.
CLI, Rust API и MCP-хост используют одни и те же входы, лимиты, диагностики и соглашения JSON.
Внутренняя Scene никогда не входит в этот публичный контракт JSON.
Машиночитаемый индекс документации для моделей опубликован в [`llms.txt`](/mathwright/llms.txt).

## Обёртка ответа

Каждая команда с `--json` пишет одну обёртку `agent-response/1` в stdout.
Успешные операции ставят `ok` в `true` и возвращают полезную нагрузку в `result`.
Неуспешные операции ставят `ok` в `false`, оставляют stdout корректным JSON и помещают структурированные диагностики в `diagnostics`.
С `--json` любой провал CLI, включая разбор аргументов, использование и файловый ввод-вывод, пишет одну обёртку ошибки в stdout.
Код выхода процесса `0` появляется только при `ok: true`; код 1 сообщает об ошибке движка или проверки, а код 2 об ошибке использования CLI, окружения или файлового ввода-вывода хоста.

```json
{
  "schema_version": "agent-response/1",
  "ok": true,
  "result": {},
  "diagnostics": [],
  "artifacts": [],
  "engine": {
    "version": "0.5.0",
    "build_hash": "local",
    "schemas": {
      "math_ir": "math-ir/1",
      "model": "math-model/1",
      "font_metrics": "font-metrics/1",
      "tex": "tex-math-subset/2",
      "ast_json": "ast-json/1",
      "mathml": "mathml-core-subset/1",
      "unicode_math": "unicodemath-subset/2",
      "typst_math": "typst-math-subset/3",
      "omml": "omml-subset/1",
      "scene_internal": 3,
      "layout": 7,
      "diagnostic": "diagnostic/1",
      "measurements": "measurements/1"
    }
  }
}
```

Массив `diagnostics` общий для библиотеки и каждого платформенного адаптера.
Каждая диагностика содержит `code`, `stage`, `severity`, `message`, `span`, `input_format` и `details`.
Подробности лимитов ресурсов включают `limit_name`, `limit` и `actual`.
Подробности отсутствующих глифов включают запрошенный шрифт, идентификатор глифа, контекст и требуемую возможность.
Структурированные пути фронтенда живут в `details.path`.
Ошибки использования хоста используют `code = "invalid_argument"` и `stage = "host"`, а ошибки файлового ввода-вывода используют `code = "io"` и `stage = "host"`.
Ошибки преамбулы ставят `details.source = "preamble"` и включают `details.path` для файловых преамбул.

## Операции

| Команда | Назначение | Полезная нагрузка результата |
|---|---|---|
| `version` | Идентичность сборки и схем | Версия движка, хэш сборки и версии схем |
| `capabilities` | Контракт хоста и лимиты | Документ `capabilities/1` или обёртка с `--json` |
| `parse` | Вход в канонический Math IR | `ParsedInput` с документом, картой исходников, диагностиками и потерями |
| `validate` | Проверка разбора без вёрстки | `ValidationReport` |
| `inspect` | IR, виртуальная модель, метрики и покрытие | `Inspection`, при необходимости с фильтрами |
| `measure` | Метрики инлайновой вёрстки без отрисовки | `Measurements` в `em`, с необязательным пересчётом в пиксели |
| `render` | Векторные, растровые и семантические артефакты | Метрики, потери, диагностики и метаданные артефактов |
| `hash` | Детерминированный отпечаток артефакта | Одна запись `Artifact` с SHA-256 |
| `verify` | Проверка свойств корпуса или файла | Отчёт по формулам, ошибкам и детерминированности |

`parse`, `validate`, `inspect`, `measure`, `hash` и `verify` принимают `--input-file` или позиционный вход, где это применимо.
Все операции выбирают входной формат через `--format` со значениями `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `omml` или `auto`. `inspect` и `measure` работают без бэкенда отрисовки.

## Артефакты

`render` и `hash` сообщают метаданные артефактов в массиве `artifacts` обёртки.
Каждый артефакт содержит `kind`, `format`, `size`, `sha256` и `engine_version`.
Растровые артефакты также сообщают `width` и `height`.
Если указан путь вывода, запись артефакта включает `path`.

| Вид | Формат | Примечания |
|---|---|---|
| `svg` | `svg` | Векторный SVG только из контуров, без встроенных шрифтов |
| `pdf` | `pdf` | Векторный PDF |
| `png` | `png` | Закодированный PNG |
| `rgba` | `raw-rgba` | Байты прямого RGBA и размеры в пикселях |
| `canvas-commands` | `json` | Команды отрисовки Canvas и Path2D в пикселях |
| `mathml` | `mathml` | Документ MathML Core для доступности |

SHA-256 вычисляется по точным байтам артефакта.
Повторные запуски с тем же входом, байтами шрифта, опциями и сборкой дают одинаковые хэши.

## Лимиты

Лимиты ресурсов сообщаются командой `mathwright capabilities --json` и доступны через `Limits` в Rust API.
Флаги лимитов CLI только ужесточают значения по умолчанию и никогда не отключают защиту.
Отклонённые значения выше значения по умолчанию дают ошибку использования.

| Флаг | Поле |
|---|---|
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

## Фильтры инспекции

`inspect` принимает управление разделами и размером для больших выводов. `--section` выбирает один или несколько разделов из `document`, `model`, `font_metrics`, `diagnostics` и `losses`. `--depth` ограничивает глубину дерева виртуальной модели. `--limit` и `--offset` разбивают списки на страницы и добавляют объект `pagination` с `offset`, `limit`, `truncated` и необязательным `depth`.
Отфильтрованный результат остаётся корректным JSON и сохраняет те же имена полей для выбранных разделов.

## Правила сравнения

Сравнение артефактов это строгое побайтовое сравнение, когда хэши должны совпадать.
Семантическое сравнение Math IR игнорирует записи карты исходников и порядок диагностик, сохраняя виды узлов, роли, стили и текст.
Сравнение виртуальной модели игнорирует байтовые диапазоны исходника и порядок диагностик, сохраняя роли блоков, геометрию, базовые линии и структуру дочерних элементов.
Отклонения платформ явно перечислены в `capabilities.deviations` и никогда не должны скрываться за общим утверждением о хэше.

## Версионированные схемы

Опубликованные схемы лежат рядом с документацией в [`schemas/`](/mathwright/docs/reference/schemas/).

| Схема | Файл | Версия |
|---|---|---|
| Обёртка ответа агента | [`agent-response-1.json`](/mathwright/docs/reference/schemas/agent-response-1.json) | `agent-response/1` |
| Канонический Math IR | [`math-ir-1.json`](/mathwright/docs/reference/schemas/math-ir-1.json) | `math-ir/1` |
| Виртуальная модель | [`math-model-1.json`](/mathwright/docs/reference/schemas/math-model-1.json) | `math-model/1` |
| Метрики шрифта | [`font-metrics-1.json`](/mathwright/docs/reference/schemas/font-metrics-1.json) | `font-metrics/1` |
| Измерения | [`measurements-1.json`](/mathwright/docs/reference/schemas/measurements-1.json) | `measurements/1` |
| Диагностики | [`diagnostic-1.json`](/mathwright/docs/reference/schemas/diagnostic-1.json) | `diagnostic/1` |
| Возможности | [`capabilities-1.json`](/mathwright/docs/reference/schemas/capabilities-1.json) | `capabilities/1` |

Версии схем независимы и меняются при несовместимых изменениях JSON.

## MCP-хост

`mathwright-mcp` это тонкий stdio-хост MCP над теми же операциями и обёрткой ответа.
Он отвечает только за кадрирование JSON-RPC, схемы инструментов и ограничение путей.
Он предоставляет `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify`.
Каждый инструмент возвращает одну полезную нагрузку JSON `agent-response/1` в текстовом содержимом MCP и выставляет `isError` в MCP по значению `ok`.
Хост не хранит состояние движка и не обращается к сети.
Относительные аргументы-файлы разрешаются внутри текущего рабочего каталога или `MATHWRIGHT_MCP_ROOT`, а остальные пути отклоняются.
`parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify` принимают inline-текст `preamble` или `preamble_file` внутри разрешённого root, причём inline `preamble` важнее при наличии обоих полей.
Неудачная компиляция преамбулы возвращает error-envelope с `ok: false`, `details.source = "preamble"` и не останавливает сервер.
Ошибки хоста MCP используют `invalid_argument` для ошибок аргументов или ограничения путей и `io` для чтения файлов, а ошибки загрузки и выбора шрифта сохраняют категории и коды движка.
Ошибки протокола JSON-RPC остаются объектами ошибок JSON-RPC.
Команды ввода CLI используют `--preamble <FILE>` для той же ограниченной TeX-преамбулы.

Рабочий процесс смотрите в разделе [Использование Mathwright из агентов](../../how-to/use-mathwright-from-agents/), а флаги в [справочнике по CLI](../cli/).
