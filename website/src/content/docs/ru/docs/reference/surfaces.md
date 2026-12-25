---
title: "Справочник по поверхностям"
description: "Mathwright поставляет одно ядро движка и адаптеры, разделяющие единый канонический контракт операций."
---

Mathwright поставляет одно ядро движка и несколько адаптеров.
Каждый адаптер раскладывает формулы через `mathwright-core` и реализует одни и те же канонические операции, форматы, лимиты, диагностики и значения по умолчанию.
Внутренняя Scene является швом между бэкендами, а [`trace/1`](../scene-format/) это публичный контракт геометрии редактора.

## Крейты

| Крейт | Тип | Артефакт |
|---|---|---|
| `mathwright-contract` | Rust-библиотека | Общие константы версий, идентификаторы публичных схем и канонический список операций |
| `mathwright` | Тонкий Rust-фасад | Реэкспортирует core, font, scene и опциональные render API |
| `mathwright-ir` | Rust-библиотека | Канонический Math IR, диагностики, source map, валидация и JSON |
| `mathwright-input` | Rust-библиотека | Контракт плагинов `Frontend` и `NamedFrontend`, адаптеры TeX, AST JSON, MathML, UnicodeMath, Typst math и OMML |
| `mathwright-model` | Rust-библиотека | Публичная виртуальная модель, геометрия блоков, метрики шрифтов и отчёты о шрифтах |
| `mathwright-core` | Rust-библиотека | Интеграция frontend-ов, движок вёрстки, профили лимитов, кеш, фильтры инспекции, измерения, trace, проверка и MathML |
| `mathwright-agent` | Rust-библиотека | Конверты агентов, метаданные артефактов и SHA-256, сборка capabilities и общая операция рендера с опциональными бэкендами |
| `mathwright-font` | Rust-библиотека | Разбор шрифтов, cmap, таблицы MATH, цепочка текстовых fallback-шрифтов и shaping Harfrust |
| `mathwright-fontgen` | Инструментальный крейт | Независимый JSON oracle-генератор |
| `mathwright-render` | Rust-библиотека | Контракт плагина `RenderBackend`, режимы цвета, драйвер и `draw-commands/1` |
| `mathwright-pdf` | Rust-библиотека | Path-only PDF-бэкенд с опциональным текстовым слоем |
| `mathwright-svg` | Rust-библиотека и CLI-бинарник | Path-only SVG-бэкенд |
| `mathwright-raster` | Rust-библиотека | Растровый бэкенд tiny-skia и вывод PNG |
| `mathwright-viewer` | Десктопный бинарник | Просмотрщик `eframe` с экспортом SVG, PNG и PDF |
| `mathwright-cli` | CLI и тестовый крейт | `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `verify`, `hash`, `golden`, `verify-font`, `corpus`, `report` |
| `mathwright-mcp` | Stdio MCP-хост | Тонкий JSON-RPC адаптер, выставляющий те же агентские операции по stdio |
| `mathwright-ffi` | C ABI и опциональный Android JNI | `libmathwright_ffi`, `include/mathwright.h` и JNI-экспорты за `--features jni` |
| `mathwright-wasm` | WebAssembly | `MathwrightEngine` для браузеров и npm-пакет `@mathwright/wasm` |
| `mathwright-ohos` | OHOS N-API | `libmathwright_ohos.so` и HAR |
| `mathwright-node` | Node.js N-API | npm-пакет `@mathwright/core`, пять платформенных пакетов и мост `mathwright` |

## Каноническая матрица операций

Каждый хост выставляет операции ниже или объявляет явный deviation в `capabilities.deviations`.
`capabilities.operations` собирается из того же реестра операций, что и фактическая поверхность.
Удобные методы по умолчанию используют `tex`, а `auto` выбирается только явным значением.
C ABI принимает явную строку формата, при этом `mw_request_options_init` ставит `"tex"`.
Все хосты принимают UTF-8 строки или байты, применяют одну семантику `Limits` и возвращают предупреждения вместе с результатом операции.

| Операция | Семантика |
|---|---|
| `version` | Сообщить версию движка и идентичность сборки |
| `abiVersion` | Сообщить числовую версию C ABI там, где хост оборачивает C ABI |
| `capabilities` | Вернуть `capabilities/1` со схемами, входами, выходами, операциями, features, лимитами, профилями, моделью потоков и deviations |
| `registerFont` | Зарегистрировать math-шрифт и вернуть его id |
| `registerTextFont` | Зарегистрировать текстовый шрифт для `\text{}` и вернуть его id |
| `setDefaultMathFont` | Выбрать id math-шрифта по умолчанию |
| `setDefaultTextFont` | Выбрать id текстового шрифта по умолчанию и удалить его из цепочки fallback |
| `addTextFontFallback` | Добавить текстовый шрифт в конец упорядоченной цепочки fallback |
| `setTextFontFallbacks` | Заменить цепочку текстовых fallback-шрифтов упорядоченным списком id |
| `clearTextFontFallbacks` | Очистить явную цепочку текстовых fallback-шрифтов |
| `fonts` | Вернуть компактный отчёт `fonts/1` с ролями, позициями в цепочке, fingerprints и покрытием |
| `setPreamble` | Скомпилировать и атомарно заменить или очистить engine-scoped TeX-преамбулу |
| `requestPreamble` | Передать request-scoped TeX-преамбулу в опциях запроса без изменения состояния движка и очистки кеша |
| `getLimits`, `setLimits`, `defaultLimits`, `resetLimits` | Прочитать, заменить, прочитать значения по умолчанию и сбросить снимок `Limits` из 16 полей |
| `limitsProfiles` | Выставить профили `default`, `untrusted` и `editor` |
| `parse` | Разобрать входной формат в `ParsedInput` с версией схемы, source map и диагностиками |
| `validate` | Провалидировать вход без вёрстки и вернуть детерминированный список диагностик |
| `inspect` | Вернуть IR, виртуальную модель, метрики шрифтов и диагностики с необязательным фильтром секций, глубины, лимита и смещения |
| `measure` | Вернуть `measurements/1` в `em` с `baseline`, `ink_bounds` и `layout_fingerprint` |
| `layout` | Разложить вход в принадлежащую вызывающему Scene и вернуть метрики с предупреждениями |
| `sceneMetrics`, `sceneWarnings` | Прочитать метрики Scene в `em` и предупреждения, привязанные к этой Scene |
| `sceneToCommands` | Преобразовать Scene в `draw-commands/1` с опциями единиц, paint, точности, viewport и cull |
| `renderSvg` | Отрисовать Scene в SVG с режимом `currentColor` или resolved-цветов |
| `renderRgba` | Отрисовать Scene в RGBA с полными метаданными растра и resolved-цветами |
| `renderMathMl` | Отрисовать вход в MathML Core с предупреждениями |
| `trace`, `sceneHitTest`, `sceneSelectionRects` | Построить `trace/1`, выполнить hit-test точек сцены и посчитать прямоугольники подсветки |
| `clearCache` | Очистить закешированные вёрстки |
| `dispose` | Освободить handle хоста там, где рантайму нужно явное освобождение |
| `sceneSerialize`, `sceneDeserialize` | Экспериментальные внутренние помощники Scene без переносимости payload-ов |
| `renderPdf` | Векторный PDF за feature-флагом там, где хост собирает PDF-бэкенд |

Хостовые расширения вроде OHOS `renderRgbaAsync` и `renderPngDataUri`, Android `BitmapHelper` и `FontLoader`, регистрации шрифтов по пути в JVM и Apple и вывода PDF как `Buffer` в Node появляются в `capabilities.features`.
Каждое расширение, меняющее наблюдаемое поведение, также перечислено в `capabilities.deviations` с причиной и влиянием.

## Команды CLI

| Команда | Назначение |
|---|---|
| `version` | Напечатать версию движка, build hash и версии схем |
| `capabilities` | Напечатать capabilities хоста как JSON |
| `parse` | Разобрать вход в канонический Math IR с source map и диагностиками |
| `validate` | Провалидировать вход без вёрстки |
| `inspect` | Проинспектировать IR, виртуальную модель, метрики, покрытие и диагностики с фильтрами |
| `measure` | Измерить геометрию вёрстки без отрисовки |
| `render` | Отрисовать в SVG, PNG, PDF, RGBA, `draw-commands/1`, MathML или экспериментальную Scene |
| `verify` | Проверить файл или корпус на ожидаемые ошибки и детерминированный вывод |
| `hash` | Посчитать SHA-256 одного стандартного артефакта |
| `golden` | Проверить Scene JSON и SVG снимки через insta или напечатать хеш сцены |
| `corpus` | Разложить все формулы корпуса и напечатать статистику |
| `verify-font` | Сообщить покрытие шрифта и при желании сравнить subset-шрифты по корпусу |
| `report` | Сгенерировать HTML-таблицу корпуса с inline SVG |

Агентские команды принимают `--json` для конверта [`agent-response/1`](../agent-surface/) и общие флаги лимитов.
Входные команды принимают `--format` со значением по умолчанию `tex` и `--preamble <FILE>` для ограниченных определений TeX-макросов.
`--profile default|untrusted|editor` применяет профиль лимитов до индивидуальных флагов лимитов.
Полезные флаги `render`: `--format`, `--preamble`, `--inspect`, `--display`, `--size`, `--color`, `--svg`, `--png`, `--pdf`, `--rgba`, `--commands`, `--mathml`, `--scene`, `--json` и `--font`.
Без выходного флага и без `--json` команда печатает SVG в stdout.
`inspect` принимает `--section`, `--depth`, `--limit` и `--offset` для секций `document`, `model`, `font_metrics` и `diagnostics`.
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
MCP-хост говорит по JSON-RPC через stdio, выставляет `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify`, по умолчанию использует `tex` и профиль лимитов `untrusted` для инструментов формул и ограничивает файловые пути рабочей директорией или `MATHWRIGHT_MCP_ROOT`.
Опубликованные JSON-схемы лежат в `website/assets/schemas/` и раздаются из `/docs/reference/schemas/`, а их список находится в [справочнике по поверхности агентов](../agent-surface/).

## C ABI

Сгенерированный заголовок `include/mathwright.h` является источником истины, и полный контракт описан в [справочнике по C API](../c-api/).
`MW_ABI_VERSION` равен `1` для базовой линии 0.6.0, а prebuilt-библиотеки 0.5.0 использовали тот же номер ABI и SONAME как preview.
Хосты и потребители проверяют `mw_version_string()` или `engine_version` и `schemas` из capabilities на совместимость с 0.6.0.
C ABI выставляет явные операции с append-only опционными структурами и init-функциями:
`mw_limits_init`, `mw_engine_options_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init`, `mw_draw_options_init` и `mw_trace_filter_init`.
Запросы используют `mw_request_options_t` с явным форматом, необязательной request-scoped преамбулой и необязательным полным переопределением лимитов.
Общей очереди предупреждений движка нет, предупреждения вёрстки принадлежат Scene через `mw_scene_warnings_json`, а предупреждения MathML возвращаются через необязательный буфер предупреждений `mw_engine_render_mathml`.
Операции цепочки текстовых fallback-шрифтов, `mw_engine_fonts_json`, профили лимитов, фильтрованный inspect, `mw_scene_trace_json`, `mw_scene_hit_test`, `mw_scene_selection_rects` и `mw_draw_options_t` входят в поверхность 0.6.0.
`mw_scene_serialize` и `mw_scene_deserialize` остаются экспериментальными без переносимости payload-ов.
`mw_render_options_init` по умолчанию использует SVG `currentColor`, а растр требует resolved-цветов и возвращает полные метаданные RGBA.
PDF отсутствует в C ABI, и capabilities правдиво отражают скомпилированные выходы.

## PDF API

`mathwright-pdf` выставляет `PdfOptions`, `PdfBackend` и `render_pdf(scene, fonts, options) -> Result<Vec<u8>, MathwrightError>`.
Поля `PdfOptions`: `pt_per_em`, `padding_pt`, `default_color`, `background`, `page_size`, `title`, `precision_digits` и `text`.
Страница оборачивает формулу, когда `page_size` равен `None`, и использует фиксированный MediaBox иначе.
PDF требует resolved-цветов и не принимает `currentColor`.
`PdfBackend` реализует `RenderBackend` и разделяет преобразование контуров глифов и валидацию с бэкендами SVG и растра.
Фасад реэкспортирует API под feature `pdf`, включённой по умолчанию.

## Rust API

`Engine` владеет регистрацией шрифтов, лимитами, преамбулой, кешем вёрстки и операциями запросов.
`Engine::layout` и `Engine::layout_request` возвращают `LayoutOutput` со Scene, виртуальной моделью, диагностиками и предупреждениями, привязанными к результату вёрстки.
`Engine::parse_request`, `validate_request`, `inspect_request`, `measure_request` и `render_mathml_request` разделяют общие опции запроса с форматом, display, request-scoped преамбулой и необязательным переопределением лимитов.
`Engine::add_text_font_fallback`, `set_text_font_fallbacks`, `clear_text_font_fallbacks` и `fonts_report` управляют текстовым fallback и отчётом `fonts/1`.
`Engine::trace`, `hit_test` и `selection_rects` строят `trace/1` и данные выделения редактора без изменения вёрстки.
`LimitsProfile` и `Limits::for_profile` обосновывают именованные профили, а `set_limits_profile` обновляет лимиты движка и очищает кеш.
`LayoutOutput` выставляет предупреждения на результат вместо общей очереди предупреждений движка.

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
- `layout` и `layoutInput` возвращают принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize`, `warningsJson`, `traceJson`, `hitTest`, `selectionRects`, `renderSvg`, `renderRgba` и `toCommands`.
- `renderSvg`, `renderRgba`, `renderBitmap`, `sceneToCommands` и `renderMathml` это удобные методы с общими опциями рендера.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `limitsForProfile` и `clearCache` выставляют контракт лимитов C ABI.
- `setPreamble` компилирует и атомарно заменяет или очищает engine-scoped TeX-преамбулу, а опции запроса несут request-scoped преамбулы.
- Нативные ошибки бросают проверяемый `MathwrightException` с общим числовым кодом, kind, кодом диагностики, стадией, локальными UTF-16 `offset` и `span`, `byteSpan`, форматом, путём, details JSON, строкой, колонкой, типизированными полями лимита и глифа и сообщением.

Поддерживаемая матрица CI: Linux x64, macOS arm64 и Windows x64.

## Apple Swift API

Apple-хост живёт в `apple/` и является Swift 5.9 пакетом для macOS 12+ и iOS 15+.
Пакет объединяет бинарную цель XCFramework `CMathwrightFFI`, собранную из `mathwright-ffi` через `apple/scripts/build-xcframework.sh`, и цель обёртки `Mathwright`.
Хост проверяет нативную версию и выставляет `version()` и `abiVersion()`.

- `MathwrightEngine(options:)` создаёт движок, а `close()` и `deinit` освобождают нативный handle.
- `registerFont` и `registerTextFont` принимают `Data` или `URL`, `setDefaultMathFont` и `setDefaultTextFont` выбирают значения по умолчанию, а `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks`, `fontsJson()` и `fonts()` управляют fallback и отчётом.
- `parse`, `validate`, `inspect` и `measure` принимают `String`, `Data`, строку формата со значением по умолчанию `tex` или `RequestOptions` и возвращают декодированные результаты со schema-driven payload-ами.
- `layout` и `layoutInput` возвращают принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize(format:)`, `warningsJson`, `warnings()`, `traceJson`, `trace`, `hitTest`, `selectionRects`, `renderSvg`, `renderRgba` и `sceneToCommands`.
- `renderSvg`, `renderRgba` и `sceneToCommands` это удобные методы над вёрсткой, а `renderMathml` возвращает MathML с предупреждениями.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `clearCache` и `setPreamble` выставляют общее состояние движка.
- `DrawCommands` декодирует snake_case схему `draw-commands/1` с полем `stroke_width`.
- `RgbaImage` владеет прямыми или premultiplied байтами RGBA8 с метаданными формата пикселей и цветового пространства, а `makeCGImage()` строит sRGB `CGImage`.
- Нативные ошибки бросают `MathwrightError` с общим `ErrorCode`, kind, кодом диагностики, стадией, форматом, локальными `offset` и `span`, `byteSpan`, путём, details JSON, строкой, колонкой, типизированными полями лимита и глифа и сообщением.

Поддерживаемые срезы: macOS arm64 и x86_64, iOS device arm64 и iOS Simulator arm64 и x86_64.
CI запускает `swift test` на macOS arm64 и x86_64 и собирает цели iOS device и Simulator.

## Android API

Android-хост живёт в `android/` и собирает AAR для `arm64-v8a` и `x86_64` с JNI-экспортами из `mathwright-ffi` feature `jni`.
Пакет `org.mathwright.android`, а AAR включает классы, JNI-библиотеки, manifest, README, лицензии и метаданные версии.
Версия читается из workspace `Cargo.toml`, а capabilities сообщают хост `android-jni`.

- `new MathwrightEngine()` и `new MathwrightEngine(EngineOptions)` создают движок, а `MathwrightEngine` и `MathwrightScene` реализуют `AutoCloseable`.
- `registerFont`, `registerTextFont`, `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` настраивают шрифты и отчёты.
- `parse`, `validate`, `inspect` и `measure` принимают вход, `InputFormat`, `RequestOptions` или `InspectOptions`, по умолчанию используют TeX и возвращают JSON-строки.
- `capabilities()` возвращает объект `Capabilities` с сырым JSON `capabilities/1`, хостом `android-jni`, выходами, операциями, профилями лимитов, моделью потоков и deviations.
- `renderBitmap` отрисовывает прямо в Android `Bitmap` формата `ARGB_8888`.
- `layout` и `layoutInput` возвращают принадлежащую вызывающему `MathwrightScene` с метриками, сериализацией, предупреждениями, trace, hit-testing, выделением, SVG, RGBA и draw commands.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `limitsForProfile` и `clearCache` выставляют контракт лимитов C ABI.
- `setPreamble` компилирует и атомарно заменяет или очищает engine-scoped TeX-преамбулу, а опции запроса несут request-scoped преамбулы.
- `RgbaImage` несёт RGBA с явными метаданными, `BitmapHelper.toBitmap` возвращает `ARGB_8888` bitmap, а `FontLoader` читает assets, файлы и пути.
- Нативные ошибки бросают проверяемый `MathwrightException` с общим кодом, kind, кодом диагностики, стадией, локальными UTF-16 `offset` и `span`, `byteSpan`, форматом, путём, details JSON, строкой, колонкой, типизированными полями лимита и глифа и сообщением.

Локальные JVM unit-тесты и инструментированные emulator smoke-тесты покрывают API, а CI собирает и проверяет AAR.

## WebAssembly API

`MathwrightEngine` это класс wasm-bindgen с типизированными TypeScript-декларациями результатов и опций.
Удобные опции по умолчанию используют `format: tex`, а `auto` задаётся явно.

- `new MathwrightEngine({ cacheEntries? })` создаёт движок, а `limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` и `limitsProfiles()` выставляют полный контракт лимитов.
- `registerFont(name, bytes)` и `registerTextFont(name, bytes)` возвращают id шрифтов и выбирают их значением по умолчанию, когда оно не задано.
- `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют ролями шрифтов, fallback и отчётом.
- `setPreamble(preamble)` компилирует и атомарно заменяет или очищает engine-scoped TeX-преамбулу, а опции запроса принимают request-scoped `preamble` и частичный `limits`.
- `capabilities()` возвращает декодированный документ `capabilities/1`.
- `parse`, `inspect`, `measure` и `validate` принимают `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `omml` или явный `auto` и возвращают типизированные объекты с `schema_version`.
- `layout(input, opts)` возвращает `{ width, ascent, descent, warnings }` в `em`.
- `sceneToCommands` возвращает `draw-commands/1` с `schema_version`, `units`, `paint`, `stroke_width` и необязательным `px_per_em`.
- `renderSvg`, `renderRgba` и `renderMathMl` возвращают результаты с предупреждениями, а SVG по умолчанию использует `currentColor`, если не запрошен resolved-цвет.
- `renderRgba` возвращает полные метаданные: `width`, `height`, `row_stride`, `pixel_format`, `color_space`, `premultiplied` и `data`.
- `renderPdf` возвращает `Uint8Array` с векторным PDF-документом.
- `trace`, `hitTest` и `selectionRects` выставляют `trace/1` и помощники выделения редактора.
- `clearCache()` очищает кеш вёрстки.

Модуль также экспортирует `version()` и `abiVersion()`, а ошибки несут локальные UTF-16 `offset` и `span` плюс `byte_span`.
Элементы команд используют `d`, `fill`, `stroke` и `stroke_width`.

## OpenHarmony API

ArkTS-точка входа `ohos/index.ets` оборачивает N-API модуль `mathwright_ohos`.
Экспорты: `MathwrightEngine`, `parseMathwrightError`, `abiVersion` и экспорт по умолчанию.

- `new MathwrightEngine({ cacheEntries? })` создаёт нативный движок, а `limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` и `limitsProfiles()` выставляют полный контракт лимитов.
- `registerFont` и `registerTextFont` регистрируют шрифты, `setDefaultMathFont` и `setDefaultTextFont` выбирают значения по умолчанию, а `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют fallback и отчётом.
- `setPreamble` компилирует и атомарно заменяет или очищает engine-scoped TeX-преамбулу, а опции запроса принимают request-scoped `preamble` и частичный `limits`.
- `capabilities()` возвращает декодированный документ capabilities с выходами, операциями, features, лимитами, профилями и deviations.
- `parse`, `inspect`, `measure` и `validate` выставляют общий контракт типизированными объектами с локальными UTF-16 spans и `byte_span`.
- `layout` возвращает метрики с предупреждениями, а `sceneToCommands` возвращает `draw-commands/1` с `units`, `paint` и `stroke_width`.
- `renderSvg`, `renderMathMl` и `renderRgba` возвращают результаты с предупреждениями.
- `renderRgbaAsync` выполняет отрисовку в worker-потоке, а `renderPngDataUri` возвращает base64 PNG data URI.
- `trace`, `hitTest` и `selectionRects` выставляют `trace/1` и помощники выделения редактора.
- `clearCache()` очищает кеш вёрстки, а `dispose()` освобождает нативный handle без выгрузки библиотеки.

OHOS объявляет deviation `platform = "ohos"`, `capability = "async-cancel"`.
Отмена `renderRgbaAsync` до её старта отклоняет вызов хостовой ошибкой `MathwrightError`, где `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"` и `hostLocal = true`.
Общий статус 12 остаётся `io`.
`parseMathwrightError(error)` читает структурированные свойства `{ status, kind, code, stage, message, offset?, span?, byte_span?, format?, path?, details? }`.
`abiVersion()` возвращает нативную версию ABI.

## Node.js N-API API

Крейт `mathwright-node` собирает нативный аддон через `@napi-rs/cli` и публикует его как `@mathwright/core`.
Пакет поставляет `index.js`, `index.d.ts`, сгенерированный `binding.cjs` и README, а нативные бинарники `index.node` лежат в пяти пакетах `@mathwright/core-<platform>`.
Пакет без области `mathwright` реэкспортирует ту же поверхность.
Хост проверяет нативную версию против ожидаемой версии движка.
Он отделён от OpenHarmony N-API адаптера и бросает JS `Error` с именем `MathwrightError` и структурированными полями, локальными UTF-16 `offset` и `span` плюс `byte_span`.

- `new MathwrightEngine({ cacheEntries? })` создаёт движок, а `limits()`, `setLimits()`, `defaultLimits()`, `resetLimits()` и `limitsProfiles()` выставляют лимиты.
- `registerFont` и `registerTextFont` принимают `Buffer` или `Uint8Array`, а `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют шрифтами.
- `setPreamble(preamble)` управляет преамбулой движка, а опции запроса принимают request-scoped `preamble` и частичный `limits`.
- `capabilities()` возвращает документ capabilities хоста.
- `parse`, `inspect`, `measure` и `validate` по умолчанию используют `tex` и возвращают типизированные значения с `schema_version`.
- `layout` возвращает метрики с предупреждениями, а `sceneToCommands` выдаёт snake_case поля `draw-commands/1`.
- `renderSvg`, `renderRgba`, `renderMathMl` и `renderPdf` возвращают результаты с предупреждениями, а SVG по умолчанию использует `currentColor`.
- `trace`, `hitTest` и `selectionRects` выставляют `trace/1` и помощники выделения.
- `index.d.ts` объявляет типизированные интерфейсы capabilities, диагностик, Math IR, измерений, валидации, trace, шрифтов и draw commands.
- `clearCache()` очищает кеш вёрстки.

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
