---
title: "Справочник по поверхностям"
description: "Mathwright поставляет одно ядро движка и несколько адаптеров."
---

Mathwright поставляет одно ядро движка и несколько адаптеров.
Каждый адаптер верстает через `mathwright-core` и рисует одну и ту же [Scene](../scene-format/).

## Крейты

| Крейт | Тип | Артефакт |
|---|---|---|
| `mathwright` | Тонкий фасад на Rust | Реэкспортирует core, font, scene и необязательные API отрисовки |
| `mathwright-ir` | Библиотека Rust | Канонический Math IR, диагностики, карта исходников, валидация и JSON |
| `mathwright-input` | Библиотека Rust | Контракты `Frontend` и плагинов `NamedFrontend`, адаптеры TeX, AST JSON, MathML, UnicodeMath, Typst math и OMML, модель потерь |
| `mathwright-model` | Библиотека Rust | Публичная виртуальная модель, геометрия блоков и отчёт метрик шрифта |
| `mathwright-core` | Библиотека Rust | Интеграция фронтендов, движок вёрстки, лимиты, кэш, фильтры инспекции, измерения, проверка и MathML |
| `mathwright-agent` | Библиотека Rust | Обёртки для агентов, метаданные артефактов и SHA-256, сборка возможностей и общая операция отрисовки с необязательными бэкендами |
| `mathwright-font` | Библиотека Rust | Разбор шрифтов, cmap, таблицы MATH, набор текста |
| `mathwright-fontgen` | Инструментальный крейт | Независимый генератор JSON-оракула |
| `mathwright-render` | Библиотека Rust | Контракт плагинов `RenderBackend`, драйвер и `scene_to_commands` |
| `mathwright-pdf` | Библиотека Rust | Векторный PDF-бэкенд только из контуров |
| `mathwright-svg` | Библиотека Rust и бинарник CLI | SVG-бэкенд только из контуров |
| `mathwright-raster` | Библиотека Rust | Растровый бэкенд tiny-skia и вывод PNG |
| `mathwright-viewer` | Настольный бинарник | Просмотрщик на `eframe` с экспортом SVG, PNG и PDF |
| `mathwright-cli` | Крейт CLI и тестов | `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `verify`, `hash`, `golden`, `verify-font`, `corpus`, `report` |
| `mathwright-mcp` | Stdio-хост MCP | Тонкий адаптер JSON-RPC, предоставляющий те же операции агента через stdio |
| `mathwright-ffi` | C ABI и опциональный Android JNI | `libmathwright_ffi`, `include/mathwright.h` и JNI-экспорты за `--features jni` |
| `mathwright-wasm` | WebAssembly | `MathwrightEngine` для браузеров и npm-пакет `@mathwright/wasm` |
| `mathwright-ohos` | OHOS N-API | `libmathwright_ohos.so` и HAR |
| `mathwright-node` | Node.js N-API | npm-пакет `@mathwright/core`, пять платформенных пакетов и мост `mathwright` |

## Команды CLI

| Команда | Назначение |
|---|---|
| `version` | Вывести версию движка, хэш сборки и версии схем |
| `capabilities` | Вывести возможности хоста как JSON |
| `parse` | Разобрать вход в канонический Math IR с картой исходников и диагностиками |
| `validate` | Проверить вход без вёрстки |
| `inspect` | Показать IR, виртуальную модель, метрики, покрытие и диагностики с фильтрами |
| `measure` | Измерить геометрию вёрстки без отрисовки |
| `render` | Отрисовать в SVG, PNG, PDF, RGBA, команды Canvas, MathML или Scene |
| `verify` | Проверить файл или корпус на ожидаемые ошибки и детерминированность вывода |
| `hash` | Вычислить SHA-256 одного стандартного артефакта |
| `golden` | Проверить снимки Scene JSON и SVG через insta или вывести хэш сцены |
| `corpus` | Сверстать все формулы корпуса и вывести статистику |
| `verify-font` | Сообщить о покрытии шрифта и при желании сравнить подмножества шрифтов на корпусе |
| `report` | Создать HTML-лист с инлайновым SVG для корпуса |

Команды для агентов принимают `--json` для обёртки [`agent-response/1`](../agent-surface/) и общие флаги лимитов.
Команды ввода принимают `--preamble <FILE>` для ограниченных определений TeX-преамбулы.
Полезные флаги `render`: `--format`, `--preamble`, `--inspect`, `--display`, `--size`, `--color`, `--svg`, `--png`, `--pdf`, `--rgba`, `--commands`, `--mathml`, `--scene`, `--json` и `--font`.
Без флага вывода и без `--json` SVG печатается в stdout. `inspect` принимает `--section`, `--depth`, `--limit` и `--offset`. `verify` принимает `--file`, `--corpus`, `--format`, `--display` и `--expect-error`. `golden` принимает `--update`, `--hash`, `--font` и `--dir`. `corpus` принимает `--font`, `--dir` и `--parallel`. `verify-font` принимает `--json`, `--corpus` и `--reference`. `report` принимает `--font`, `--dir`, `--out`, `--size` и `--limit`.

## Поверхность для агентов и MCP

Крейт `mathwright-agent` отвечает за `ResponseEnvelope`, `Artifact`, `ArtifactKind`, `EngineInfo`, `capabilities_for_host` и общую операцию `render_artifacts`.
Его функции `svg`, `pdf`, `raster` и `render` включают только запрошенные бэкенды отрисовки, а без какого-либо бэкенда крейт собирается для работы с обёрткой и возможностями.
Тонкий фасад `mathwright` реэкспортирует независимые от бэкенда помощники из `mathwright-core`: `InspectionFilter`, `filter_inspection`, `PixelMeasurements`, `scale_measurements`, `VerifyReport` и `verify_bytes`.
Эти помощники не требуют бэкенда отрисовки и остаются доступными в `mathwright` при `default-features = false`.
CLI и `mathwright-mcp` вызывают одни и те же операции агента и выдают одну и ту же JSON-обёртку.
MCP-хост общается по JSON-RPC через stdio, предоставляет `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify` и ограничивает пути файлов рабочим каталогом или `MATHWRIGHT_MCP_ROOT`.
Опубликованные JSON-схемы лежат в `website/assets/schemas/` и копируются в `/docs/reference/schemas/`, а перечислены в [справочнике по поверхности для агентов](../agent-surface/).

## Функции C ABI

Сгенерированный заголовок `include/mathwright.h` является источником истины.
Основные группы: жизненный цикл движка, регистрация шрифтов, вёрстка, запросы к Scene, отрисовка SVG, отрисовка RGBA, возможности и нейтральные к формату разбор, инспекция, измерение и валидация JSON.

- `mw_abi_version()` и `mw_version_string()` сообщают версии.
- `mw_engine_create(opts, out)` возвращает код состояния и записывает ручку в `out`; `mw_engine_options_t` содержит `struct_size`, `abi_version`, `max_cache_entries` и `flags`.
- `mw_engine_clear_cache(engine)` очищает кэш вёрстки, `mw_engine_get_limits`/`mw_engine_set_limits` читают и заменяют `mw_limits_t`, а `mw_engine_default_limits`/`mw_engine_reset_limits` открывают лимиты по умолчанию.
- `mw_engine_set_preamble(engine, source, len)` компилирует и атомарно заменяет активную TeX-преамбулу, а пустой источник или `NULL` с `len == 0` очищает её.
- `mw_engine_register_font` и `mw_engine_register_text_font` копируют байты шрифтов, а `mw_engine_set_default_math_font`/`mw_engine_set_default_text_font` выбирают шрифты по умолчанию.
- `mw_engine_layout_input(engine, format, input, len, opts, out_scene)` верстает непустые байты любого входного формата, а `mw_engine_render_mathml` возвращает MathML Core через `mw_buffer_t`.
- `mw_engine_take_warnings_json(engine, out_buffer)` возвращает и очищает предупреждения последней вёрстки или MathML-вызова.
- `mw_engine_capabilities_json(engine, out_json, out_len)` возвращает документ возможностей хоста.
- `mw_engine_parse_json`, `mw_engine_inspect_json`, `mw_engine_measure_json` и `mw_engine_validate_json` принимают идентификатор формата и возвращают JSON.
- `mw_scene_metrics`, `mw_scene_item_count`, `mw_scene_serialize`, `mw_scene_deserialize` и `mw_scene_to_commands` инспектируют или перемещают Scene.
- `mw_render_svg(scene, opts, out_buffer)` возвращает SVG-байты через `mw_buffer_t`, а `mw_render_rgba(scene, opts, out_image)` возвращает прямой RGBA через `mw_image_t`.
- `mw_buf_free(data, len)` освобождает принадлежащие движку буферы с точной возвращённой длиной, а `mw_last_error_info()` возвращает структурированный локальный для потока снимок ошибки.

Структуры опций начинаются с `struct_size` и дополняются только в конец для прямой совместимости. `mw_render_options_t` содержит `px_per_em`, `rgba_color` в виде `0xRRGGBBAA`, флаги и пиксельный прямоугольник viewport.

## PDF API

`mathwright-pdf` предоставляет `PdfOptions`, `PdfBackend` и `render_pdf(scene, fonts, options) -> Result<Vec<u8>, MathwrightError>`.
Поля `PdfOptions`: `pt_per_em`, `padding_pt`, `default_color`, `background`, `page_size`, `title` и `precision_digits`.
Страница обтягивает формулу, когда `page_size` равен `None`, и использует фиксированный MediaBox в противном случае.
`PdfBackend` реализует `RenderBackend`, поэтому разделяет преобразование и проверку контуров глифов с SVG- и растровым бэкендами.
Фасад реэкспортирует API под функцией `pdf`, включённой по умолчанию.

## JVM API

Java 22+ хост живёт в `java/` и оборачивает C ABI через Foreign Function and Memory API.
Публичные классы также вызываются из Kotlin/JVM с тем же jar.
Пакет называется `org.mathwright`; Gradle JAR включает Java-классы, платформенную нативную библиотеку, лицензии и README хоста.
Загрузчик выбирает `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` и ресурс classpath `org/mathwright/native/<platform>/<library>` в этом порядке.

- `new MathwrightEngine()` и `new MathwrightEngine(EngineOptions)` создают движок; `MathwrightEngine` реализует `AutoCloseable`.
- `registerFont(name, bytes)` и `registerFont(name, Path)` регистрируют math-шрифты, `registerTextFont(name, bytes|Path)` регистрирует text-шрифт, а `setDefaultMathFont`/`setDefaultTextFont` выбирают шрифты по умолчанию.
- `parse`, `validate`, `inspect` и `measure` принимают вход и значение перечисления `InputFormat` по умолчанию `TEX` и возвращают JSON-строки; `capabilities()` возвращает JSON-строку [`capabilities/1`](../schemas/).
- `layout(tex, LayoutOptions)` возвращает принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize`, `renderSvg`, `renderRgba` и `toCommands`, а `layoutInput(InputFormat, input, LayoutOptions)` обрабатывает любой входной формат.
- `renderSvg`, `renderRgba` и `sceneToCommands` это удобные методы поверх вёрстки TeX.
- `limits()`, `setLimits(Limits)` и `clearCache()` открывают снимок лимитов C ABI и управление кэшем.
- `setPreamble(String)` компилирует и атомарно заменяет или очищает активную TeX-преамбулу, а `renderMathml` и `takeWarningsJson` открывают MathML и предупреждения вёрстки.
- Нативные ошибки бросают проверяемый `MathwrightException` с общим числовым кодом, kind, diagnosticCode, nullable offset, непустым stage, необязательными format, path, detailsJson и сообщением; ошибки загрузки бросают `MathwrightLoadException`.

У хоста нет JNI или JNA транспорта, и в этом срезе он не заявляет PDF или PNG.
Поддерживаемая матрица CI: Linux x64, macOS arm64 и Windows x64.

## Apple Swift API

Apple-хост живёт в `apple/` и представляет собой Swift 5.9 пакет для macOS 12+ и iOS 15+.
Пакет объединяет бинарную цель XCFramework `CMathwrightFFI`, собираемую из `mathwright-ffi` скриптом `apple/scripts/build-xcframework.sh`, и Swift-цель обёртки `Mathwright`.

- `MathwrightEngine(options:)` создаёт движок; `close()` и `deinit` освобождают нативный дескриптор.
- `registerFont(name:data:)` и `registerFont(name:url:)` копируют байты math-шрифта, `registerTextFont(name:data:)` регистрирует text-шрифт, а `setDefaultMathFont`/`setDefaultTextFont` выбирают шрифты по умолчанию.
- `parse`, `validate`, `inspect` и `measure` принимают `String` или `Data` с явным форматом либо nil для `auto` и возвращают декодированные значения `ParseResult`, `ValidationReport`, `Inspection` и `Measurements`; `capabilities()` возвращает декодированный `Capabilities`.
- `ParseResult` и `Inspection` предоставляют типизированные документы, диагностику и потери, а управляемые схемой части вроде узлов выражений, блоков модели и метрик шрифта декодируются в `JSONValue`.
- `renderSvg`, `renderRgba` и `sceneToCommands` возвращают принадлежащие вызывающему Swift-значения, а `sceneToCommands` декодирует `DrawCommands` с полем `strokeWidth`.
- `layout(_:options:)` возвращает принадлежащую вызывающему `MathwrightScene` с `metrics()`, `itemCount()`, `serialize(format:)`, `renderSvg`, `renderRgba` и `sceneToCommands`, `layoutInput(_:format:options:)` обрабатывает любой формат, а `deserializeScene(_:)` читает postcard или JSON Scene.
- `renderSvg`, `renderRgba` и `sceneToCommands` это удобные методы поверх вёрстки TeX.
- `limits()`, `setLimits(_:)` и `clearCache()` открывают снимок лимитов C ABI и управление кэшем.
- `setPreamble(_:)` компилирует и атомарно заменяет или очищает активную TeX-преамбулу, а `renderMathml`, `takeWarningsJson()`, `defaultLimits()` и `resetLimits()` открывают MathML, предупреждения и значения по умолчанию.
- `RgbaImage` владеет прямыми байтами RGBA8 с явными метаданными `RgbaPixelFormat.straightRGBA8` и `RgbaColorSpace.sRGB`; `makeCGImage()` строит `CGImage` с прямым альфа-каналом sRGB через CoreGraphics без UIKit.
- Нативные ошибки бросают `MathwrightError` с общим числовым `ErrorCode`, kind, diagnosticCode, stage, необязательными format, offset, path, detailsJson, line, column, command, limit, glyph и context, а также нативным сообщением.

Поддерживаемые слайсы: macOS arm64 и x86_64, iOS устройство arm64 и iOS Simulator arm64 и x86_64.
CI запускает `swift test` на macOS arm64 и x86_64 и собирает цели пакета под iOS устройство и Simulator.
Хост статически слинкован через XCFramework, не содержит движка или парсера на Swift и не заявляет PDF или PNG в этом срезе.

## Android API

Android-хост живёт в `android/` и собирает AAR для `arm64-v8a` и `x86_64` с JNI-экспортами из `mathwright-ffi` за функцией `jni`.
Пакет называется `org.mathwright.android`, а AAR содержит классы, JNI-библиотеки, манифест, README, лицензии и метаданные версии.
Версия читается из корневого `Cargo.toml`.

- `new MathwrightEngine()` и `new MathwrightEngine(EngineOptions)` создают движок, а `MathwrightEngine` и `MathwrightScene` реализуют `AutoCloseable`.
- `registerFont(name, bytes)`, `registerFont(name, File)`, `registerFont(name, AssetManager, path)` и `setDefaultMathFont(id)` настраивают math-шрифты, а `registerTextFont` и `setDefaultTextFont` настраивают text-шрифты.
- `parse`, `validate`, `inspect` и `measure` принимают вход и значение перечисления `InputFormat` по умолчанию `TEX` и возвращают JSON-строки.
- `capabilities()` возвращает `Capabilities` с сырым JSON `capabilities/1`, хостом `android-jni`, выводами `svg`, `rgba`, `canvas-commands`, `scene` и `mathml` и пустым списком отклонений.
- `renderBitmap(tex, LayoutOptions, RenderOptions)` сразу рисует в `ARGB_8888` Android `Bitmap`.
- `layout(tex, LayoutOptions)` возвращает принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize`, `renderSvg`, `renderRgba` и `toCommands`, а `layoutInput(InputFormat, input, LayoutOptions)` обрабатывает любой входной формат.
- `renderSvg`, `renderRgba` и `sceneToCommands` это удобные методы поверх вёрстки TeX.
- `limits()`, `setLimits(Limits)` и `clearCache()` открывают снимок лимитов C ABI и управление кэшем.
- `setPreamble(String)` компилирует и атомарно заменяет или очищает активную TeX-преамбулу, а `renderMathml` и `takeWarningsJson` открывают MathML и предупреждения вёрстки.
- `RgbaImage` хранит прямой RGBA с положительными размерами, `BitmapHelper.toBitmap` возвращает `ARGB_8888` bitmap, а `FontLoader` читает assets, файлы и пути.
- Нативные ошибки бросают проверяемый `MathwrightException` с общим числовым кодом, kind, diagnosticCode, nullable offset, непустым stage, необязательными format, path, detailsJson и сообщением, а ошибки загрузки бросают `MathwrightLoadException`.

Хост не заявляет вывод PDF или PNG, потому что C ABI не экспортирует эти операции. MathML-вывод доступен через `renderMathml`.
Локальные JVM unit-тесты и инструментальные эмуляционные smoke-тесты покрывают API, а CI собирает и проверяет AAR.

## WebAssembly API

`MathwrightEngine` это класс wasm-bindgen с типизированными TypeScript-декларациями результатов и опций.

- `new MathwrightEngine({ cacheEntries? })` создаёт движок с необязательными лимитами кэша.
- `registerFont(name, bytes)` возвращает идентификатор шрифта и выбирает его по умолчанию, если он ещё не задан.
- `registerTextFont(name, bytes)` возвращает идентификатор текстового шрифта и выбирает его по умолчанию, если default ещё не задан.
- `setDefaultMathFont(id)` и `setDefaultTextFont(id)` выбирают шрифты по умолчанию.
- `setPreamble(preamble)` компилирует и атомарно заменяет или очищает активную TeX-преамбулу.
- `capabilities()` возвращает декодированный документ возможностей хоста.
- `parse(input, format?, opts?)`, `inspect(input, format?, opts?)`, `measure(input, format?, opts?)` и `validate(input, format?)` принимают `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `omml` или `auto`, по умолчанию `auto` для разбора и `tex` для отрисовки.
- `layout(input, { display, format, color? })` возвращает `{ width, ascent, descent }` в `em`.
- `sceneToCommands(input, { display, format, color? }, pxPerEm)` возвращает `{ schemaVersion, width, height, pxPerEm, ascent, descent, items }`.
- `renderSvg(input, { display, format, color? }, pxPerEm)` возвращает полную SVG-строку.
- `renderRgba(input, { display, format, color? }, pxPerEm)` возвращает `{ width, height, data }` с `ArrayBuffer` байтов прямого RGBA.
- `renderPdf(input, { display, format, color? }, ptPerEm)` возвращает `Uint8Array` с векторным PDF-документом.
- `renderMathMl(input, { display, format })` возвращает строку `<math>` MathML Core.
- `clearCache()` очищает кэш вёрстки.
Опции отрисовки принимают `color` в виде CSS hex-строки и `format` со значениями `tex`, `typst-math`, `unicodemath`, `mathml`, `omml`, `ast-json` или `auto`, по умолчанию `tex`.

Модуль также экспортирует `version()`, возвращающий версию крейта.
Элементы команд имеют поля `d`, `fill`, `stroke` и необязательный `strokeWidth`.

## API OpenHarmony

Точка входа ArkTS `ohos/index.ets` оборачивает модуль N-API `mathwright_ohos`.
Экспорты: `MathwrightEngine`, `parseMathwrightError`, `abiVersion` и экспорт по умолчанию.

- `new MathwrightEngine({ cacheEntries? })` создаёт нативный движок.
- `registerFont(name, bytes)` регистрирует шрифт, возвращает его идентификатор и выбирает его по умолчанию, если он ещё не задан.
- `registerTextFont(name, bytes)` регистрирует текстовый шрифт для `\text{}`.
- `setDefaultMathFont(id)` и `setDefaultTextFont(id)` выбирают шрифты по умолчанию.
- `setPreamble(preamble)` компилирует и атомарно заменяет или очищает активную TeX-преамбулу.
- `capabilities()` возвращает декодированный документ возможностей.
- `parse(input, format?, opts)`, `inspect(input, format?, opts)`, `measure(input, format?, opts)` и `validate(input, format?)` предоставляют общий контракт в виде типизированных объектов вместо JSON-строк.
- `layout(input, { display?, format?, color? })` возвращает `{ width, ascent, descent }`.
- `sceneToCommands(input, opts, pxPerEm)` возвращает команды отрисовки в пикселях с `strokeWidth`.
- `renderSvg(input, opts, pxPerEm)` возвращает SVG-строку.
- `renderMathMl(input, opts)` возвращает строку `<math>` MathML Core.
- `renderRgba(input, opts, pxPerEm)` возвращает `{ width, height, data: Uint8Array }`.
- `renderRgbaAsync(input, opts, pxPerEm)` выполняет отрисовку в рабочем потоке.
- `renderPngDataUri(input, opts, pxPerEm)` возвращает data URI PNG в base64.
- `clearCache()` очищает кэш вёрстки, а `dispose()` освобождает нативную ручку, не выгружая библиотеку.

`parseMathwrightError(error)` читает структурированные свойства JS-ошибки `{ status, kind, code, stage, message, offset?, span?, format?, path?, details? }` и сохраняет запасной разбор устаревших сообщений `MW:<code>:...`. `abiVersion()` возвращает версию нативного ABI.

## API Node.js N-API

Крейт `mathwright-node` собирает нативный аддон через `@napi-rs/cli` и публикует его как `@mathwright/core`.
Пакет поставляет `index.js`, `index.d.ts`, сгенерированный `binding.cjs` и README, а нативные бинарники `index.node` лежат в пяти платформенных пакетах `@mathwright/core-<platform>`.
Пакет без области видимости `mathwright` реэкспортирует ту же поверхность.
Установка: `npm install mathwright` или `npm install @mathwright/core`.
Он отделён от адаптера N-API OpenHarmony и бросает JS `Error` с именем `MathwrightError` и структурированными свойствами `status`, `kind`, `code` и `stage`, а также экспортирует `parseMathwrightError(error)`.

- `new MathwrightEngine({ cacheEntries? })` создаёт движок.
- `registerFont(name, bytes)` и `registerTextFont(name, bytes)` принимают `Buffer` или `Uint8Array`.
- `setDefaultMathFont(id)` и `setDefaultTextFont(id)` выбирают шрифты по умолчанию.
- `setPreamble(preamble)` компилирует и атомарно заменяет или очищает активную TeX-преамбулу.
- `capabilities()` возвращает документ возможностей хоста.
- `parse`, `inspect`, `measure` и `validate` принимают вход, необязательный формат и опции display и возвращают типизированные значения `ParseResult`, `Inspection`, `Measurements` и `ValidationReport`.
- `layout`, `sceneToCommands`, `renderSvg`, `renderMathMl`, `renderRgba` и `renderPdf` принимают опции `{ display, format, color }` с форматом `tex` по умолчанию для отрисовки и `auto` для разбора.
- `index.d.ts` объявляет типизированные интерфейсы возможностей, диагностики, потерь, Math IR, измерений, валидации и команд отрисовки.
- `clearCache()` очищает кэш вёрстки.

Модуль также экспортирует `version()`, `abiVersion()` и `parseMathwrightError(error)`.

## npm-пакеты

| Пакет | Содержимое |
|---|---|
| `@mathwright/core` | Загрузчик Node.js, `index.js`, `index.d.ts`, сгенерированный `binding.cjs` и README, с необязательными платформенными зависимостями в манифесте релиза |
| `@mathwright/core-linux-x64-gnu` | `index.node` для Linux x64 glibc |
| `@mathwright/core-linux-arm64-gnu` | `index.node` для Linux arm64 glibc |
| `@mathwright/core-darwin-x64` | `index.node` для macOS x64 |
| `@mathwright/core-darwin-arm64` | `index.node` для macOS arm64 |
| `@mathwright/core-win32-x64-msvc` | `index.node` для Windows x64 MSVC |
| `@mathwright/wasm` | Сгенерированный модуль WASM, бинарник `.wasm`, декларации и README |
| `mathwright` | Мост без области видимости, реэкспортирующий `@mathwright/core` |

Доверенную публикацию и порядок выпуска смотрите в разделе [Публикация npm-пакетов](../../contributing/publish-npm/).
