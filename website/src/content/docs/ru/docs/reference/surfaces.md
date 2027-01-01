---
title: "Справочник по поверхностям"
description: "Mathwright поставляет одно ядро движка и адаптеры, разделяющие единый канонический контракт."
---

Mathwright поставляет одно ядро движка и несколько адаптеров.
Каждый адаптер раскладывает формулы через `mathwright-core` и реализует одни и те же форматы, лимиты, диагностики и значения по умолчанию.
Внутренняя Scene является швом между бэкендами.

## Крейты

| Крейт | Тип | Артефакт |
|---|---|---|
| `mathwright-contract` | Rust-библиотека | Общие константы версий и идентификаторы публичных схем |
| `mathwright` | Тонкий Rust-фасад | Реэкспортирует core, font, scene и опциональные render API |
| `mathwright-ir` | Rust-библиотека | Канонический Math IR, диагностики, source map, валидация и JSON |
| `mathwright-input` | Rust-библиотека | Контракт плагинов `Frontend` и `NamedFrontend`, адаптеры TeX, AST JSON, MathML, UnicodeMath, AsciiMath, Typst math и OMML |
| `mathwright-model` | Rust-библиотека | Публичная виртуальная модель, геометрия блоков и отчёт о шрифтах |
| `mathwright-core` | Rust-библиотека | Интеграция frontend-ов, движок вёрстки, профили лимитов, кэш, фильтры инспекции, измерения, проверка, MathML и экспорт текста TeX, UnicodeMath и OMML |
| `mathwright-speech` | Rust-библиотека | Нейтральный план `speech/1` из Math IR и опциональный базовый English-рендерер |
| `mathwright-agent` | Rust-библиотека | Конверты агентов, метаданные артефактов и SHA-256, сборка capabilities и общая операция рендера с опциональными бэкендами |
| `mathwright-font` | Rust-библиотека | Разбор шрифтов, cmap, таблицы MATH, цепочка текстовых fallback-шрифтов и shaping HarfRust |
| `mathwright-fontgen` | Инструментальный крейт | Независимый JSON oracle-генератор |
| `mathwright-render` | Rust-библиотека | Контракт плагина `RenderBackend`, режимы цвета, драйвер и `draw-commands/1` |
| `mathwright-pdf` | Rust-библиотека | Path-only PDF-бэкенд с опциональным текстовым слоем |
| `mathwright-svg` | Rust-библиотека | Path-only SVG-бэкенд |
| `mathwright-raster` | Rust-библиотека | Растровый бэкенд tiny-skia и вывод PNG |
| `mathwright-viewer` | Десктопный бинарник | Просмотрщик `eframe` с экспортом SVG, PNG и PDF |
| `mathwright-cli` | CLI и тестовый крейт | `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `fragments`, `render`, `export`, `speech`, `verify`, `hash`, `golden`, `verify-font`, `corpus`, `report` |
| `mathwright-mcp` | Stdio MCP-хост | Тонкий JSON-RPC адаптер, выставляющий те же агентские операции по stdio |
| `mathwright-ffi` | C ABI и опциональный Android JNI | `libmathwright_ffi`, `include/mathwright.h` и JNI-экспорты за `--features jni` |
| `mathwright-wasm` | WebAssembly | `MathwrightEngine`, npm-пакет `@mathwright/wasm`, элемент `<mathwright-formula>` по подпути `@mathwright/wasm/element` и Node SSR-помощник по подпути `@mathwright/wasm/ssr` |
| `mathwright-ohos` | OHOS N-API | `libmathwright_ohos.so` и HAR |
| `mathwright-node` | Node.js N-API | npm-пакет `@mathwright/core`, пять платформенных пакетов и мост `mathwright` |

Список смешивает небольшие контрактные крейты с конкретными реализациями и адаптерами хостов.
[Архитектурное объяснение](../../explanation/architecture/) описывает разделение контрактов и реализаций, а также границы документа, выделения и OCR, которые остаются в слоях хоста.

## Общая поверхность хостов

Таблица ниже обобщает общую поверхность, которую адаптеры предоставляют через свой идиоматичный API.
Удобные методы по умолчанию используют `tex`, а `auto` выбирается только явным значением.
Строки текстового экспорта и speech явно указывают охват хостов.
C ABI принимает явную строку формата, при этом `mw_request_options_init` ставит `"tex"`.
Все хосты принимают UTF-8 строки или байты, применяют одну семантику `Limits` и возвращают предупреждения вместе с результатом операции.

| Операция | Семантика |
|---|---|
| `version` | Сообщить версию движка и идентичность сборки |
| `abiVersion` | Сообщить числовую версию C ABI там, где хост оборачивает C ABI |
| `capabilities` | Вернуть `capabilities/1` со схемами, входами, выходами, лимитами, профилями, моделью потоков и детерминизмом |
| `registerFont` | Зарегистрировать math-шрифт и вернуть его id |
| `registerTextFont` | Зарегистрировать текстовый шрифт для `\text{}` и вернуть его id |
| `setDefaultMathFont` | Выбрать id math-шрифта по умолчанию |
| `setDefaultTextFont` | Выбрать id текстового шрифта по умолчанию и удалить его из цепочки fallback |
| `addTextFontFallback` | Добавить текстовый шрифт в конец упорядоченной цепочки fallback |
| `setTextFontFallbacks` | Заменить цепочку текстовых fallback-шрифтов упорядоченным списком id |
| `clearTextFontFallbacks` | Очистить явную цепочку текстовых fallback-шрифтов |
| `fonts` | Вернуть отчёт `fonts/1` с ролями, позициями в цепочке, fingerprints, метриками и покрытием |
| `setPreamble` | Скомпилировать и атомарно заменить или очистить engine-scoped TeX-преамбулу |
| `requestPreamble` | Передать request-scoped TeX-преамбулу в опциях запроса без изменения состояния движка и очистки кэша |
| `getLimits`, `setLimits`, `defaultLimits`, `resetLimits` | Прочитать, заменить, прочитать значения по умолчанию и сбросить снимок `Limits` из 16 полей |
| `limitsProfiles` | Выставить профили `default` и `untrusted` |
| `parse` | Разобрать входной формат в `ParsedInput` с версией схемы, source map и диагностиками |
| `validate` | Провалидировать вход без вёрстки и вернуть детерминированный список диагностик |
| `inspect` | Вернуть IR, виртуальную модель, отчёт о шрифтах и диагностики с необязательным фильтром секций, глубины, лимита и смещения |
| `measure` | Вернуть `measurements/1` в `em` с `baseline`, `ink_bounds` и `layout_fingerprint` |
| `inlineFragments` | Вернуть `inline-fragments/1` с самодостаточными разбиваемыми фрагментами корневого row, промежутками и приоритетами разрывов |
| `layout` | Разложить вход в принадлежащую вызывающему Scene и вернуть метрики с предупреждениями |
| `sceneMetrics`, `sceneWarnings` | Прочитать метрики Scene в `em` и предупреждения, привязанные к этой Scene |
| `sceneToCommands` | Преобразовать Scene в `draw-commands/1` с опциями единиц, paint, точности, viewport и cull |
| `renderSvg` | Отрисовать Scene в SVG с режимом `currentColor` или resolved-цветов |
| `renderRgba` | Отрисовать Scene в RGBA с полными метаданными растра и resolved-цветами |
| `renderMathMl` | Отрисовать вход в MathML Core с предупреждениями |
| `exportText` | Экспортировать любой вход в канонический TeX, UnicodeMath или OMML с потерями и предупреждениями; в CLI это команда `export` |
| `speech` | Построить нейтральный план `speech/1` и базовый английский текст речи; доступно в CLI, Node, OHOS, C ABI, C++, JVM, Android и Apple |
| `clearCache` | Очистить кэшированные вёрстки |
| `dispose` | Освободить handle хоста там, где рантайму нужно явное освобождение |
| `sceneSerialize`, `sceneDeserialize` | Внутренние помощники Scene без переносимости полезной нагрузки |
| `renderPdf` | Векторный PDF за feature-флагом там, где хост собирает PDF-бэкенд |

Хостовые расширения вроде OHOS `renderRgbaAsync` и `renderPngDataUri`, Android `BitmapHelper` и `FontLoader`, регистрации шрифтов по пути в JVM и Apple и вывода PDF как `Buffer` в Node остаются локальными для хоста.
Они не добавляют записи в `capabilities/1` и не меняют байты общих артефактов для основных операций.

### Host-controlled placeholder формулы

Host-controlled placeholder формулы собирает существующие операции и не вводит новую схему полезной нагрузки.
Вызовите `measure` или `sceneMetrics` для `measurements/1`, затем `sceneToCommands` с `units = em` и `paint = theme` для `draw-commands/1`.
Обе полезные нагрузки совпадают по `width`, `ascent` и `descent`, а `measurements.baseline` равен `measurements.ascent`.
Элементы draw commands для отрисовки содержат только path-данные и поля paint и не требуют math-шрифта или MATH-парсера.
Смотрите [руководство по сборке формул в абзацах](../../how-to/compose-formulas-in-paragraphs/).

## Команды CLI

| Команда | Назначение |
|---|---|
| `version` | Напечатать версию движка, build hash и версии схем |
| `capabilities` | Напечатать capabilities хоста как JSON |
| `parse` | Разобрать вход в канонический Math IR с source map и диагностиками |
| `validate` | Провалидировать вход без вёрстки |
| `inspect` | Проинспектировать IR, виртуальную модель, метрики, покрытие и диагностики с фильтрами |
| `measure` | Измерить геометрию вёрстки без отрисовки |
| `fragments` | Вернуть разбиваемые inline-фрагменты с промежутками и приоритетами разрывов |
| `render` | Отрисовать в SVG, PNG, PDF, RGBA, `draw-commands/1`, MathML или внутреннюю сериализацию Scene |
| `export` | Экспортировать разобранный вход в детерминированный текст TeX, UnicodeMath или OMML с явными потерями |
| `verify` | Проверить файл или корпус на ожидаемые ошибки и детерминированный вывод |
| `hash` | Посчитать SHA-256 одного стандартного артефакта |
| `golden` | Проверить Scene JSON и SVG снимки через insta или напечатать хеш сцены |
| `corpus` | Разложить все формулы корпуса и напечатать статистику |
| `verify-font` | Сообщить покрытие шрифта и при желании сравнить subset-шрифты по корпусу |
| `report` | Сгенерировать HTML-таблицу корпуса с inline SVG |

Агентские команды принимают `--json` для конверта [`agent-response/1`](../agent-surface/) и общие флаги лимитов.
Входные команды принимают `--format` со значением по умолчанию `tex` и `--preamble <FILE>` для ограниченных определений TeX-макросов.
`export` принимает `--from` как псевдоним `--format`, `--to tex|unicodemath|omml`, `--display` и `--json` с `text`, `format` и `losses` в результате.
`speech` по умолчанию печатает базовый английский текст речи, а с `--json` возвращает `text` и провалидированный документ `speech/1`.
`--profile default|untrusted` применяет профиль лимитов до индивидуальных флагов лимитов.
Полезные флаги `render`: `--format`, `--preamble`, `--inspect`, `--display`, `--size`, `--color`, `--svg`, `--png`, `--pdf`, `--rgba`, `--commands`, `--mathml`, `--scene`, `--json` и `--font`.
Без выходного флага и без `--json` команда печатает SVG в stdout.
`inspect` принимает `--section`, `--depth`, `--limit` и `--offset` для секций `document`, `model`, `fonts` и `diagnostics`.
`verify` принимает `--file`, `--corpus`, `--format`, `--display` и `--expect-error`.
`golden` принимает `--update`, `--hash`, `--font` и `--dir`.
`corpus` принимает `--font`, `--dir` и `--parallel`.
`verify-font` принимает `--json`, `--corpus` и `--reference`.
`report` принимает `--font`, `--dir`, `--out`, `--size` и `--limit`.

## Поверхность агентов и MCP

Крейт `mathwright-agent` владеет `ResponseEnvelope`, `Artifact`, `ArtifactKind`, `EngineInfo`, сборкой capabilities и общей операцией рендера.
Его features `svg`, `pdf`, `raster` и `render` включают только запрошенные бэкенды рендера, при этом крейт собирается без любого бэкенда для конверта и capabilities.
Тонкий фасад `mathwright` реэкспортирует независимые от бэкенда помощники из `mathwright-core`: `InspectionFilter`, `filter_inspection`, `PixelMeasurements`, `scale_measurements`, `VerifyReport` и `verify_bytes`.
Эти помощники не требуют бэкенда рендера и остаются доступны в `mathwright` с `default-features = false`.
CLI и `mathwright-mcp` вызывают одни и те же агентские операции и выдают один JSON-конверт.
MCP-хост говорит по JSON-RPC через stdio, предоставляет `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `fragments`, `render`, `hash` и `verify`, по умолчанию использует `tex` и профиль лимитов `untrusted` для инструментов формул и ограничивает файловые пути корнем `MATHWRIGHT_MCP_ROOT`, или рабочей директорией процесса, когда эта переменная не задана.
Опубликованные JSON-схемы лежат в `website/assets/schemas/` и раздаются из `/docs/reference/schemas/`, а их список находится в [справочнике по поверхности агентов](../agent-surface/).

## C ABI

Сгенерированный заголовок `include/mathwright.h` является источником истины, и полный контракт описан в [справочнике по C API](../c-api/).
`MW_ABI_VERSION` равен `1` для базовой линии 0.6.0, а prebuilt-библиотеки 0.5.0 использовали тот же номер ABI и SONAME как preview.
Хосты и потребители проверяют `mw_version_string()` или `engine_version` и `schemas` из capabilities на совместимость с 0.6.0.
C ABI выставляет явные операции с append-only опционными структурами и init-функциями:
`mw_limits_init`, `mw_engine_options_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init` и `mw_draw_options_init`.
Запросы используют `mw_request_options_t` с явным форматом, необязательной request-scoped преамбулой и необязательным полным переопределением лимитов. Операции с вёрсткой также читают `wrap_width` и `wrap_align` для опционального переноса display-строки, а операции без вёрстки отклоняют настройки переноса.
Общей очереди предупреждений движка нет, предупреждения вёрстки принадлежат Scene через `mw_scene_warnings_json`, а предупреждения MathML возвращаются через необязательный буфер предупреждений `mw_engine_render_mathml`.
`mw_engine_export_text_json` экспортирует любой вход в `tex`, `unicodemath` или `omml` и возвращает `{ text, format, losses, warnings }`; обёртки C++, JVM, Android и Apple выставляют ту же операцию.
`mw_engine_source_regions_json` раскладывает любой вход и возвращает `{ width, ascent, descent, warnings, regions }` с байтовыми диапазонами UTF-8 и абсолютными `em` границами; обёртки C++, JVM, Android и Apple выставляют ту же операцию.
`mw_engine_inline_fragments_json` возвращает JSON `inline-fragments/1` с самодостаточными разбиваемыми фрагментами корневого row, промежутками и приоритетами разрывов; обёртки C++, JVM, Android и Apple выставляют `inline_fragments_json` или `inlineFragments`.
Операции цепочки текстовых fallback-шрифтов, `mw_engine_fonts_json`, профили лимитов, фильтрованный inspect и `mw_draw_options_t` входят в поверхность 0.6.0.
`mw_scene_serialize` и `mw_scene_deserialize` остаются внутренними помощниками без переносимости полезной нагрузки.
`mw_render_options_init` по умолчанию использует SVG `currentColor`, а растр требует resolved-цветов и возвращает полные метаданные RGBA.
PDF отсутствует в C ABI, и capabilities правдиво отражают скомпилированные выходы.

## PDF API

`mathwright-pdf` выставляет `PdfOptions`, `PdfBackend` и `render_pdf(scene, fonts, options) -> Result<Vec<u8>, MathwrightError>`.
Поля `PdfOptions`: `pt_per_em`, `padding_pt`, `default_color`, `background`, `page_size`, `title`, `precision_digits` и `text`.
Страница оборачивает формулу, когда `page_size` равен `None`, и использует фиксированный MediaBox иначе.
PDF требует resolved-цветов и не принимает `currentColor`.
`PdfBackend` реализует `RenderBackend` и разделяет преобразование контуров глифов и валидацию с бэкендами SVG и растра.
Фасад реэкспортирует API под feature `pdf`, включённой по умолчанию.
`PdfTextMode::PathOnly` выдаёт только векторные пути.
`PdfTextMode::Text` добавляет Type3-процедуры глифов и `ToUnicode` из `Scene.text_runs` для выделения и копирования в браузере.
Бэкенд рисует одну формулу на одной странице, а документный PDF-writer компонует страницы, порядок чтения, теги и выделение между формулами и текстом.

## Rust API

`Engine` владеет регистрацией шрифтов, лимитами, преамбулой, кэшем вёрстки и операциями запросов.
`Engine::layout` и `Engine::layout_request` возвращают `LayoutOutput` со Scene, виртуальной моделью, диагностиками и предупреждениями, привязанными к результату вёрстки.
`Engine::layout_partial` и `Engine::layout_partial_request` дают opt-in вёрстку незавершённого ввода `tex` и `typst-math` и возвращают `PartialLayoutOutput` с маркерами `complete` и `incomplete`.
Фасад реэкспортирует `PartialLayoutOutput` и `IncompletePart`.
`Engine::parse_request` и `validate_request` принимают `RequestOptions` с форматом, display, request-scoped преамбулой и необязательным переопределением лимитов. `Engine::layout_request`, `inspect_request`, `measure_request` и `layout_partial_request` принимают `LayoutRequestOptions`, который добавляет `WrapOptions` с шириной в сотых `em` и выравниванием по центру или левому краю.
`Engine::add_text_font_fallback`, `set_text_font_fallbacks`, `clear_text_font_fallbacks` и `fonts_report` управляют текстовым fallback и отчётом `fonts/1`.
`LimitsProfile` и `Limits::for_profile` обеспечивают именованные профили, а `set_limits_profile` обновляет лимиты движка и очищает кэш.
`LayoutOutput` выставляет предупреждения на результат вместо общей очереди предупреждений движка.
`to_tex_document`, `to_unicode_math_document` и `to_omml_document` экспортируют `MathIrDocument` в детерминированные значения `TextExport` с `text`, `format` и явными `losses`. Фасад реэкспортирует все три writer-а и типы `TextExport`, `TextExportFormat`, `TextExportOptions` и `TextExportLoss`.

## Speech API

`mathwright-speech` преобразует любой валидный `MathIrDocument` в нейтральное дерево `speech/1` через `to_speech_document`.
`SpeechDocument` несёт `NodeId`, source spans, семантические роли и нормализованные узлы binomial, set-builder, absolute-value, brace, boxed, cancelled и grid.
Схема `speech/1` лежит в `website/assets/schemas/speech-1.json`, а версия в `SPEECH_SCHEMA_VERSION`.
Опциональная feature `speech` фасада `mathwright` реэкспортирует speech-крейт, включая `to_english_text` как базовый reference-рендерер.
`speech/1` это смысловой план для речевого вывода, а синтез аудио выполняется на стороне хоста.
Опциональная feature `english` добавляет небольшой детерминированный текстовый рендерер, а TTS, выбор локали и внешние движки вроде SRE или MathCAT остаются адаптерами хоста.
CLI `speech`, Node `speech(input, opts)`, OHOS `speech(input, opts)`, C ABI `mw_engine_speech_json` и обёртки C++, JVM, Android и Apple выставляют и документ `speech/1`, и базовый английский текст; WASM по умолчанию speech не включает.

## JVM API

Java 22+ хост живёт в `java/` и оборачивает C ABI через Foreign Function and Memory API.
Публичные классы также вызываются из Kotlin/JVM с тем же jar.
Пакет `org.mathwright`, а Gradle JAR включает Java-классы, платформенную нативную библиотеку, лицензии и README хоста.
Загрузчик проверяет `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` и classpath-ресурс `org/mathwright/native/<platform>/<library>` в этом порядке.
Хост проверяет нативную версию против ожидаемой версии движка и выставляет `version()` и `abiVersion()`.

- `new MathwrightEngine()` и `new MathwrightEngine(EngineOptions)` создают движок, а `MathwrightEngine` реализует `AutoCloseable`.
- `registerFont(name, bytes)` и `registerFont(name, Path)` регистрируют math-шрифты, `registerTextFont` регистрирует текстовые шрифты, а `setDefaultMathFont` и `setDefaultTextFont` выбирают значения по умолчанию.
- `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют цепочкой текстовых fallback-шрифтов и отчётом.
- `parse`, `validate`, `inspect` и `measure` принимают вход, `InputFormat`, `RequestOptions` или `InspectOptions`, по умолчанию используют TeX и возвращают JSON-строки с `schema_version`.
- `layout` и `layoutInput` возвращают принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize`, `warningsJson`, `renderSvg`, `renderRgba` и `toCommands`.
- `renderSvg`, `renderRgba`, `renderBitmap`, `sceneToCommands` и `renderMathml` это удобные методы с общими опциями рендера.
- `exportText(target, input, options)` возвращает JSON канонического TeX, UnicodeMath или OMML с потерями и предупреждениями.
- `speech(input, options)` возвращает `{ text, document, warnings }` с нейтральным планом `speech/1` и базовым английским текстом.
- `sourceRegions(input, options)` возвращает JSON абсолютных исходных регионов с байтовыми диапазонами UTF-8 и границами в `em`.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `limitsForProfile` и `clearCache` выставляют контракт лимитов C ABI.
- `setPreamble` компилирует и атомарно заменяет или очищает engine-scoped TeX-преамбулу, а опции запроса несут request-scoped преамбулы.
- Нативные ошибки бросают проверяемый `MathwrightException` со `status`, `code`, `stage`, spans, `format`, `path`, картой details, `line`, `column` и сообщением.

Поддерживаемая матрица CI: Linux x64, macOS arm64 и Windows x64.

## Apple Swift API

Apple-хост живёт в `apple/` и является Swift 5.9 пакетом для macOS 12+ и iOS 15+.
Пакет объединяет бинарную цель XCFramework `CMathwrightFFI`, собранную из `mathwright-ffi` через `apple/scripts/build-xcframework.sh`, и цель обёртки `Mathwright`.
Хост проверяет нативную версию и выставляет `version()` и `abiVersion()`.

- `MathwrightEngine(options:)` создаёт движок, а `close()` и `deinit` освобождают нативный handle.
- `registerFont` и `registerTextFont` принимают `Data` или `URL`, `setDefaultMathFont` и `setDefaultTextFont` выбирают значения по умолчанию, а `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks`, `fontsJson()` и `fonts()` управляют fallback и отчётом.
- `parse`, `validate`, `inspect` и `measure` принимают `String`, `Data`, строку формата со значением по умолчанию `tex` или `RequestOptions` и возвращают декодированные результаты со schema-driven payload-ами.
- `layout` и `layoutInput` возвращают принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize(format:)`, `warningsJson`, `warnings()`, `renderSvg`, `renderRgba` и `sceneToCommands`.
- `renderSvg`, `renderRgba` и `sceneToCommands` это удобные методы над вёрсткой, а `renderMathml` возвращает MathML с предупреждениями.
- `exportText(input, target, options)` возвращает декодированный `TextExportResult` с каноническим текстом, `losses` и `warnings`.
- `speech(input, options)` возвращает декодированный `SpeechResult` с `text`, документом `speech/1` и `warnings`.
- `sourceRegions(input, options)` возвращает декодированный `SourceRegionsResult` с метриками в `em`, предупреждениями и байтовыми диапазонами UTF-8.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `clearCache` и `setPreamble` выставляют общее состояние движка.
- `DrawCommands` декодирует snake_case схему `draw-commands/1` с полем `stroke_width`.
- `RgbaImage` владеет прямыми или premultiplied байтами RGBA8 с метаданными формата пикселей и цветового пространства, а `makeCGImage()` строит sRGB `CGImage`.
- Нативные ошибки бросают `MathwrightError` со `status`, `code`, `stage`, spans, `format`, `path`, `details` и сообщением.

Поддерживаемые срезы: macOS arm64 и x86_64, iOS device arm64 и iOS Simulator arm64 и x86_64.
CI запускает `swift test` на macOS arm64 и x86_64 и собирает цели iOS device и Simulator.

## Android API

Android-хост живёт в `android/` и собирает AAR для `arm64-v8a` и `x86_64` с JNI-экспортами из `mathwright-ffi` feature `jni`.
Пакет `org.mathwright.android`, а AAR включает классы, JNI-библиотеки, manifest, README, лицензии и метаданные версии.
Версия читается из workspace `Cargo.toml`, а capabilities сообщают хост `android-jni`.

- `new MathwrightEngine()` и `new MathwrightEngine(EngineOptions)` создают движок, а `MathwrightEngine` и `MathwrightScene` реализуют `AutoCloseable`.
- `registerFont`, `registerTextFont`, `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` настраивают шрифты и отчёты.
- `parse`, `validate`, `inspect` и `measure` принимают вход, `InputFormat`, `RequestOptions` или `InspectOptions`, по умолчанию используют TeX и возвращают JSON-строки.
- `capabilities()` возвращает объект `Capabilities` с сырым JSON `capabilities/1`, хостом `android-jni`, выходами, профилями лимитов, моделью потоков и флагом детерминизма.
- `renderBitmap` отрисовывает прямо в Android `Bitmap` формата `ARGB_8888`.
- `exportText(target, input, options)` возвращает JSON канонического TeX, UnicodeMath или OMML с потерями и предупреждениями.
- `speech(input, options)` возвращает `{ text, document, warnings }` с нейтральным планом `speech/1` и базовым английским текстом.
- `sourceRegions(input, options)` возвращает JSON абсолютных исходных регионов с байтовыми диапазонами UTF-8 и границами в `em`.
- `layout` и `layoutInput` возвращают принадлежащую вызывающему `MathwrightScene` с метриками, сериализацией, предупреждениями, SVG, RGBA и draw commands.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `limitsForProfile` и `clearCache` выставляют контракт лимитов C ABI.
- `setPreamble` компилирует и атомарно заменяет или очищает engine-scoped TeX-преамбулу, а опции запроса несут request-scoped преамбулы.
- `RgbaImage` несёт RGBA с явными метаданными, `BitmapHelper.toBitmap` возвращает `ARGB_8888` bitmap, а `FontLoader` читает assets, файлы и пути.
- Нативные ошибки бросают проверяемый `MathwrightException` со `status`, `code`, `stage`, spans, `format`, `path`, картой details, `line`, `column` и сообщением.

Опциональный AAR `mathwright-compose` добавляет `MathBlock`, инлайн `MathText` и `MathEditor` поверх базового хоста и не тянет Compose-зависимости в базовый AAR.
Локальные JVM unit-тесты и инструментированные emulator smoke-тесты покрывают API, а CI собирает и проверяет AAR.

## WebAssembly API

`MathwrightEngine` это класс wasm-bindgen с типизированными TypeScript-декларациями результатов и опций.
Удобные опции по умолчанию используют `format: tex`, а `auto` задаётся явно.

- `new MathwrightEngine({ cacheEntries? })` создаёт движок, а `limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` и `limitsProfiles()` выставляют полный контракт лимитов.
- `registerFont(name, bytes)` и `registerTextFont(name, bytes)` возвращают id шрифтов и выбирают их значением по умолчанию, когда оно не задано.
- `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют ролями шрифтов, fallback и отчётом.
- `setPreamble(preamble)` компилирует и атомарно заменяет или очищает engine-scoped TeX-преамбулу, а опции запроса принимают request-scoped `preamble` и частичный `limits`.
- `capabilities()` возвращает декодированный документ `capabilities/1`.
- `parse`, `inspect`, `measure` и `validate` принимают `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` или явный `auto` и возвращают типизированные объекты с `schema_version`.
- `layout(input, opts)` возвращает `{ width, ascent, descent, warnings }` в `em`.
- `layoutPartial(input, opts)` и `renderSvgPartial(input, opts, pxPerEm)` дают opt-in частичную вёрстку и SVG незавершённого ввода `tex` и `typst-math` с маркерами `complete` и `incomplete`, несущими UTF-16 `span` и UTF-8 `byte_span`. `renderSvgPartial` также возвращает `width`, `ascent` и `descent` в `em`.
- `sourceRegions(input, opts)` возвращает opt-in абсолютные исходные регионы с `block_id`, `ir_node`, `role`, `depth`, UTF-16 `span`, UTF-8 `byte_span` и `bounds` в `em` Scene.
- `exportText(input, target, opts)` принимает `tex`, `unicodemath` или `omml` и возвращает `{ text, format, losses, warnings }` для любого входного формата.
- `<mathwright-formula>` выставляет `.source`, `getMathML()`, `getTeX()`, `streaming`, `selectable`, `copy`, `sourceSync`, `appendSource(chunk)`, `finishStreaming()`, `getIncomplete()`, `getSourceRegions()`, `highlightSource(span)`, `measure()`, `fit`, `wrapWidth`, `wrapAlign` и необязательный `aria-label`, а SVG рисует внутри shadow root. Display-формулы по умолчанию прокручиваются по горизонтали, `fit="scale"` уменьшает их до ширины контейнера, `wrap-width` вместе с `display` включает жадный перенос корневого row, `wrap-align` выбирает центрирование или выравнивание строк по левому краю, а inline-формулы по-прежнему вписываются по ширине.
- Потоковый режим рисует незавершённые префиксы `tex` и `typst-math` через partial layout, а `finishStreaming()` выполняет строгий финальный рендер.
- Opt-in слой `selectable` добавляет после строгого рендера прозрачный `aria-hidden` span с каноническим TeX, `copy="source"` и `copy="unicodemath"` выбирают другое содержимое слоя, а `renderFormulaHtml` может выдать такой же слой для SSR.
- Opt-in режим `source-sync` добавляет прозрачный SVG overlay и испускает события `mathwright-source-hover` и `mathwright-source-pick` с абсолютными исходными регионами; `getSourceRegions()` отдаёт список регионов, а `highlightSource()` подсвечивает диапазон исходника.
- SVG из исходного текста несёт корневой исходник в `<title>` и `aria-label`, когда они доступны.
- `renderFormulaSvg` из `@mathwright/wasm/ssr` возвращает `{ svg, mathml, tex, measurements, warnings }`.
- `sceneToCommands` возвращает `draw-commands/1` с `schema_version`, `units`, `paint`, `stroke_width` и необязательным `px_per_em`.
- `renderSvg`, `renderRgba` и `renderMathMl` возвращают результаты с предупреждениями, а SVG по умолчанию использует `currentColor`, если не запрошен resolved-цвет.
- `renderRgba` возвращает полные метаданные: `width`, `height`, `row_stride`, `pixel_format`, `color_space`, `premultiplied` и `data`.
- `renderPdf` возвращает `Uint8Array` с векторным PDF-документом.
- `clearCache()` очищает кэш вёрстки.

Модуль также экспортирует `version()` и `abiVersion()`, а ошибки несут объекты `span` и `byte_span` плюс объект `details`.
Элементы команд используют `d`, `fill`, `stroke` и `stroke_width`.

## OpenHarmony API

ArkTS-точка входа `ohos/index.ets` оборачивает N-API модуль `mathwright_ohos`.
Экспорты: `MathwrightEngine`, `parseMathwrightError`, `version`, `abiVersion` и экспорт по умолчанию.

- `new MathwrightEngine({ cacheEntries? })` создаёт нативный движок, а `limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` и `limitsProfiles()` выставляют полный контракт лимитов.
- `registerFont` и `registerTextFont` регистрируют шрифты, `setDefaultMathFont` и `setDefaultTextFont` выбирают значения по умолчанию, а `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют fallback и отчётом.
- `setPreamble` компилирует и атомарно заменяет или очищает engine-scoped TeX-преамбулу, а опции запроса принимают request-scoped `preamble` и частичный `limits`.
- `capabilities()` возвращает декодированный документ capabilities с входами, выходами, лимитами, профилями, моделью потоков и детерминизмом.
- `parse`, `inspect`, `measure` и `validate` выставляют общий контракт типизированными объектами с локальными UTF-16 spans и `byte_span`.
- `layout` возвращает метрики с предупреждениями, а `sceneToCommands` возвращает `draw-commands/1` с `units`, `paint` и `stroke_width`.
- `renderSvg`, `renderMathMl` и `renderRgba` возвращают результаты с предупреждениями.
- `exportText(input, target, opts)` возвращает `{ text, format, losses, warnings }` для канонического текста TeX, UnicodeMath или OMML, а `speech(input, opts)` возвращает `{ text, document, warnings }` с планом `speech/1` и базовым английским текстом.
- `renderRgbaAsync` выполняет отрисовку в worker-потоке, а `renderPngDataUri` возвращает `{ dataUri, warnings }` с base64 PNG data URI.
- `clearCache()` очищает кэш вёрстки, а `dispose()` очищает кэши, оставляя нативную библиотеку загруженной на всё время процесса.

Отмена `renderRgbaAsync` до её старта отклоняет вызов хостовой ошибкой `MathwrightError`, где `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"`.
Capabilities OHOS сообщают те же поля, что и другие хосты.
Общий статус 12 остаётся `io`.
`parseMathwrightError(error)` читает структурированные свойства `{ status, kind, code, stage, message, line, column, span?, byte_span?, format?, path?, details? }`.
`abiVersion()` возвращает нативную версию ABI.

## Node.js N-API API

Крейт `mathwright-node` собирает нативный аддон через `@napi-rs/cli` и публикует его как `@mathwright/core`.
Пакет поставляет `index.js`, `index.d.ts`, сгенерированный `binding.cjs` и README, а нативные бинарники `index.node` лежат в пяти пакетах `@mathwright/core-<platform>`.
Нескоупный пакет `mathwright` реэкспортирует ту же поверхность.
Хост проверяет нативную версию против ожидаемой версии движка.
Он отделён от OpenHarmony N-API адаптера и бросает JS `Error` с именем `MathwrightError`, общими полями, объектами `span` и `byte_span` и объектом `details`.

- `new MathwrightEngine({ cacheEntries? })` создаёт движок, а `limits()`, `setLimits()`, `defaultLimits()`, `resetLimits()` и `limitsProfiles()` выставляют лимиты.
- `registerFont` и `registerTextFont` принимают `Buffer` или `Uint8Array`, а `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют шрифтами.
- `setPreamble(preamble)` управляет преамбулой движка, а опции запроса принимают request-scoped `preamble` и частичный `limits`.
- `capabilities()` возвращает документ capabilities хоста.
- `parse`, `inspect`, `measure` и `validate` по умолчанию используют `tex` и возвращают типизированные значения с `schema_version`.
- `layout` возвращает метрики с предупреждениями, а `sceneToCommands` выдаёт snake_case поля `draw-commands/1`.
- `renderSvg`, `renderRgba` и `renderMathMl` возвращают результаты с предупреждениями, `renderPdf` возвращает байты PDF, а SVG по умолчанию использует `currentColor`.
- `exportText(input, target, opts)` возвращает `{ text, format, losses, warnings }` для канонического текста TeX, UnicodeMath или OMML, а `speech(input, opts)` возвращает `{ text, document, warnings }` с планом `speech/1` и базовым английским текстом.
- `index.d.ts` объявляет типизированные интерфейсы capabilities, диагностик, Math IR, измерений, валидации, шрифтов, draw commands, текстовых экспортов и speech-документов.
- `clearCache()` очищает кэш вёрстки.

Модуль также экспортирует `version()`, `abiVersion()` и `parseMathwrightError(error)`.

## npm-пакеты

| Пакет | Содержимое |
|---|---|
| `@mathwright/core` | Загрузчик Node.js, `index.js`, `index.d.ts`, сгенерированный `binding.cjs` и README с опциональными платформенными зависимостями в release-манифесте |
| `@mathwright/core-linux-x64-gnu` | `index.node` для Linux x64 glibc |
| `@mathwright/core-linux-arm64-gnu` | `index.node` для Linux arm64 glibc |
| `@mathwright/core-darwin-x64` | `index.node` для macOS x64 |
| `@mathwright/core-darwin-arm64` | `index.node` для macOS arm64 |
| `@mathwright/core-win32-x64-msvc` | `index.node` для Windows x64 MSVC |
| `@mathwright/wasm` | Сгенерированный WASM-модуль, бинарник `.wasm`, декларации и README |
| `mathwright` | Нескоупный мост, реэкспортирующий `@mathwright/core` |

Смотрите [публикацию npm-пакетов](../../contributing/publish-npm/) для trusted publishing и порядка релиза.
