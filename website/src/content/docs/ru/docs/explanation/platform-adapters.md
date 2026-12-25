---
title: "Платформенные адаптеры и расширения"
description: "Mathwright держит вёрстку, Math IR и шрифты в общем ядре, а платформенные особенности выносит в тонкие адаптеры."
---

Mathwright держит вёрстку, Math IR и шрифты в общем ядре, а платформенные особенности выносит в тонкие адаптеры.
Контракт одинаков для каждого хоста: версия, capabilities, шрифты, преамбула, лимиты, parse, validate, inspect, measure, layout, render и trace.
Реализации могут различаться, когда общая сборка была бы неполной, тяжёлой или неудобной на платформе, но они должны сходиться к одним форматам, кодам ошибок, лимитам и значениям по умолчанию.
Каждый хост объявляет свои реальные операции, выходы, features и deviations в `capabilities/1`.

## Нативные хосты и веб-рендерер

Браузерный WASM-пакет это один из хостов Mathwright, а не весь продукт.
Android, Apple и OpenHarmony приложения линкуют то же Rust-ядро как нативную библиотеку и вызывают его без WebView и JavaScript-моста.
Макеты телефонов ниже показывают, как нативные API отдают отрисованные формулы внутри платформенного интерфейса.

<div class="mw-native-showcase">
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>AAR</span></div>
        <span class="mw-phone__kicker">Android · Kotlin</span>
        <img src="/mathwright/assets/examples/quadratic-v2.svg" alt="Формула, отрисованная нативным Android-хостом" />
        <div class="mw-phone__chips"><span>JNI</span><span>Bitmap</span><span>AssetManager</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>Android AAR</h3>
    <p>AAR упаковывает <code>libmathwright_ffi.so</code> для <code>arm64-v8a</code> и <code>x86_64</code> с помощниками Bitmap и AssetManager.</p>
  </article>
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>Swift</span></div>
        <span class="mw-phone__kicker">iOS · Swift</span>
        <img src="/mathwright/assets/examples/sum-v2.svg" alt="Формула, отрисованная нативным Apple Swift-хостом" />
        <div class="mw-phone__chips"><span>XCFramework</span><span>CGImage</span><span>Swift 5.9</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>Apple Swift Package</h3>
    <p>Swift-обёртка и XCFramework обслуживают слайсы macOS и iOS без WebView и JavaScript-моста.</p>
  </article>
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>HAR</span></div>
        <span class="mw-phone__kicker">OpenHarmony · ArkTS</span>
        <img src="/mathwright/assets/examples/matrix-v2.svg" alt="Формула, отрисованная нативным OpenHarmony ArkTS-хостом" />
        <div class="mw-phone__chips"><span>N-API</span><span>PixelMap</span><span>ImageSpan</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>OpenHarmony HAR</h3>
    <p>ArkTS N-API модуль поставляет библиотеки <code>arm64-v8a</code> и <code>x86_64</code> с интеграцией PixelMap и ImageSpan.</p>
  </article>
</div>

<div class="mw-native-notes">
  <div class="mw-native-note">
    <h3>Нативный путь приложения</h3>
    <p>Android, Apple и OpenHarmony линкуют Rust-ядро внутрь приложения, кладут рядом шрифт OpenType MATH и используют платформенные API вроде Bitmap, CGImage, PixelMap и ImageSpan. Они не запускают WebView и сохраняют те же Math IR, trace, лимиты и числовые коды ошибок, что CLI и браузерный хост.</p>
  </div>
  <div class="mw-native-note">
    <h3>Почему не просто KaTeX в WebView?</h3>
    <p>Веб-рендереру вроде KaTeX или MathJax нужны HTML, CSS и JavaScript-рантайм плюс мост для пикселей или данных доступности. WebView может быть правильным выбором для web-first приложения, но это не нативный путь встраивания. Mathwright оставляет <code>@mathwright/wasm</code> одним из хостов и даёт нативным приложениям тот же движок без браузерного рантайма.</p>
  </div>
</div>

## Матрица хостов

| Хост | Транспорт | Статус | Вывод и операции | CI |
|---|---|---|---|---|
| Rust API | Фасадный крейт | готово | SVG, PDF, PNG, RGBA, `draw-commands/1`, MathML, trace, fonts, полные лимиты и опции запроса | тесты workspace |
| CLI | Нативный бинарник и WASI | готово | SVG, PDF, PNG, RGBA, `draw-commands/1`, JSON, MathML, профили, преамбула | эталонные проверки, корпус, хеш wasmtime, тесты CLI для агентов |
| MCP host | stdio JSON-RPC в `mathwright-mcp` | готово | Общие агентские операции, профиль `untrusted` по умолчанию и конверты | тесты протокола |
| C ABI | `mathwright-ffi` | готово | SVG, RGBA, `draw-commands/1`, MathML, trace, fonts, профили лимитов, JSON parse, validate, inspect, measure и layout | C smoke, проверка заголовка |
| WASM browser | `@mathwright/wasm` из цели web у `mathwright-wasm` | готово | SVG, PDF, RGBA, `draw-commands/1`, MathML, trace, fonts, лимиты и JSON-операции | headless Chrome, ограничение размера, npm staging |
| Node.js WASM | цель nodejs у `mathwright-wasm` | готово | SVG, PDF, RGBA, `draw-commands/1`, MathML, trace, fonts, лимиты и JSON-операции | Node smoke |
| Node.js N-API | `@mathwright/core` из `mathwright-node` | готово | SVG, PDF, RGBA, `draw-commands/1`, MathML, trace, fonts, лимиты и JSON-операции | Node smoke, npm staging, проверка потребителем |
| OpenHarmony | N-API и HAR в `mathwright-ohos` | готово | SVG, PNG, RGBA, `draw-commands/1`, MathML, trace, fonts, лимиты и JSON-операции, плюс async и data-URI helpers | кросс-сборка, проверка символов, HAR |
| JVM | Java 22+ FFM поверх C ABI для Java и Kotlin | готово | SVG, RGBA, `draw-commands/1`, MathML, trace, fonts, лимиты и JSON-операции | Linux x64, macOS arm64, Windows x64 JVM smoke |
| Apple | Swift-пакет поверх C ABI с XCFramework | готово | SVG, RGBA, `draw-commands/1`, MathML, trace, fonts, лимиты и JSON-операции | Swift-тесты macOS arm64 и x86_64, сборки iOS устройства и симулятора |
| Android | JNI поверх C ABI и AAR | готово | SVG, RGBA, `draw-commands/1`, MathML, trace, fonts, лимиты и JSON-операции | unit-тесты, проверки AAR, эмуляционный smoke на x86_64 |
| GPU | Потребитель `draw-commands/1` или `trace/1` | исследование | GPU-холст хоста | сначала прототип |
| no_std и MCU | Лёгкий проигрыватель Scene | исследование | Запечённые глифы и команды Scene | сначала прототип |

## Контракт возможностей

Каждый хост предоставляет `capabilities` и возвращает версионированный JSON-документ со схемой [`capabilities/1`](../../reference/schemas/).
Документ содержит:

- идентификатор хоста, версию движка и публичные версии схем.
- блок `internal` с внутренними версиями Scene и вёрстки.
- поддерживаемые входные форматы с версиями `<format>/1`, описанием профиля, поддерживаемыми конструкциями, неподдерживаемыми конструкциями, политикой неизвестных атрибутов и кодами потерь.
- выходы, операции и скомпилированные features.
- активные лимиты ресурсов и профили `default`, `untrusted` и `editor` в `limits_profiles`.
- модель потоков и флаг детерминизма.
- явные платформенные deviations.

Публичный `schemas` перечисляет только публичные контракты вроде Math IR, модели, метрик шрифтов, fonts, входных форматов, диагностик, измерений, draw commands, trace, parsed input, inspection и validation.
Внутренние версии Scene и вёрстки живут только в `internal` и не несут обязательств совместимости.
Операции генерируются из одного канонического реестра, и `capabilities.operations` совпадает с реальной поверхностью хоста.
Хостовые расширения используют имена с префиксом хоста или попадают в `features`, а наблюдаемые отличия попадают в `deviations`.

Deviation фиксирует платформу, затронутую возможность, причину и наблюдаемое влияние.
Побайтовая идентичность вывода является свойством одной реализации бэкенда и проверяется golden-тестами и хешами сцен.
Платформенный вариант, который не может сохранить общую возможность, обязан объявить deviation в capabilities и документации.

## Значения по умолчанию, форматы и предупреждения

Удобные API всех хостов по умолчанию используют `tex`, потому что TeX является эталонным авторским входом.
`auto` выбирается только явным значением `auto` и никогда не перекрывает явный формат.
C ABI принимает явную строку формата в `mw_request_options_t`, при этом `mw_request_options_init` ставит `"tex"`.
Каждый хост возвращает выбранный формат в результатах разбора и валидации.
Байтовые смещения на проводе и в C ABI заданы UTF-8 байтами с необязательными 1-based `line` и `column` в скалярных значениях Unicode.
Исключения JavaScript, OpenHarmony, JVM и Android используют локальные UTF-16 единицы для `offset` и `span` и также отдают `byte_span` или `byteSpan`.
Swift использует локальные UTF-16 единицы для входа `String`, UTF-8 байты для входа `Data` и всегда отдаёт `byteSpan`.

Предупреждения возвращаются вместе с результатом операции, а не хранятся в общем состоянии движка.
Вёрстка возвращает предупреждения в результате, Scene несёт предупреждения вёрстки для доступа из C ABI, MathML возвращает предупреждения разбора и потерь, а вызовы рендера выставляют предупреждения явно.
Ни один хост не зависит от того, успел ли другой поток забрать предупреждения из общего движка.

Шрифты имеют явные роли `math` и `text`.
`\text{}` формируется основным текстовым шрифтом и затем упорядоченной цепочкой текстовых fallback-шрифтов по кластерам HarfRust.
Непокрытый текстовый кластер использует `.notdef` и предупреждение `text_missing_glyph`, а отсутствующий математический глиф остаётся фатальной ошибкой `MissingGlyph` и никогда не использует текстовую цепочку.
`fonts()` и `mw_engine_fonts_json` возвращают отчёт `fonts/1` с id, ролями, fingerprints, покрытием и позициями fallback.
Неявный fallback `\text{}` на math-шрифт действует только когда не выбран ни один текстовый шрифт.

## Владение и потоки

Движки владеют зарегистрированными байтами шрифтов после регистрации, и хостам не нужно держать исходные буферы живыми.
Результаты рендера возвращаются как принадлежащие вызывающему буферы или JavaScript typed arrays.
Handle C ABI освобождаются через `mw_engine_destroy`, `mw_scene_destroy` и `mw_buf_free`.
Один движок безопасно разделять между потоками, потому что вызовы сериализуются внутренним мьютексом.
Независимые движки работают параллельно и владеют отдельными кешами для пропускной способности.
`capabilities.thread_model` описывает сериализованный доступ к одному handle и параллельные вызовы независимых движков.
Синхронного токена отмены в ядре нет, а отмена асинхронных обёрток является политикой хоста.
Паники никогда не пересекают границу C ABI, N-API или JNI.
Точки входа FFI ловят паники и возвращают `MW_ERR_INTERNAL`.

## Паритет ошибок и лимитов

Все хосты используют одни и те же числовые коды ошибок: invalid argument 1, parse 2, unsupported 3, missing glyph 4, font 5, resource limit 6, scene 7, render 8, internal 9, IR 10, frontend 11 и io 12.
Общего кода `Cancelled` нет, а статус 12 означает `io`.
C ABI возвращает `mw_status` плюс структурированный thread-local снимок из `mw_last_error_info()` со status, code, kind, stage, message, format, path, details JSON, байтовым span, строкой, колонкой и типизированными полями command, limit и glyph.
C++, JVM, Android и Apple читают этот снимок напрямую, а WASM, Node и OHOS бросают JS `Error` с именем `MathwrightError`, типизированными полями, локальными UTF-16 смещениями и `byte_span`.
Отмена `renderRgbaAsync` в OHOS является хостовой ошибкой вне `ErrorKind` и `mw_status` с `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"` и `hostLocal = true`.
OHOS объявляет deviation `platform = "ohos"`, `capability = "async-cancel"` для такого поведения.

Каждый хост выставляет `getLimits`, `setLimits`, `defaultLimits` и `resetLimits` с одинаковой семантикой 16 полей.
Ноль является буквальным лимитом во всех хостах.
Профили `default`, `untrusted` и `editor` доступны через ядро, хосты, CLI `--profile` и MCP `profile`, а инструменты формул MCP по умолчанию используют `untrusted`.
Опции запроса принимают переопределение лимитов на вызов, которое валидируется до изменения состояния и никогда не меняет лимиты движка.
MCP принимает частичный объект `limits`, примешиваемый поверх выбранного профиля на один вызов.
Флаги лимитов CLI ужесточают выбранный профиль и не могут его ослабить.

Каждый хост также выставляет engine-scoped операцию `setPreamble`, которая компилирует и атомарно заменяет или очищает ограниченную TeX-преамбулу.
Request-scoped преамбулы входят через общие опции запроса и не меняют состояние движка и не очищают общий кеш.
Преамбула влияет только на TeX-вход.
Ошибки разбора входа используют стадию диагностики `input` и структурированные записи диагностики с типизированными полями.

## Trace и геометрия редактора

`trace/1` это публичный контракт геометрии редактора во всех хостах.
Scene вёрстки и её виртуальная модель дают блоки с координатами сцены `x`, `baseline`, `width`, `ascent`, `descent`, spans исходника и диапазонами элементов.
Bounds элементов и текстовые прогоны можно отключить фильтром для более лёгких ответов.
Hit-testing и прямоугольники выделения это чистые функции ядра, выставляемые через обёртки хостов, а C ABI выставляет `mw_scene_trace_json`, `mw_scene_hit_test` и `mw_scene_selection_rects`.
Координаты заданы в `em` сцены с y вверх и базовой линией корня в нуле.

## JVM-хост

JVM-хост живёт в `java/` и нацелен на Java 22+ с Foreign Function and Memory API поверх C ABI.
Публичный API это обычные Java-классы, поэтому Kotlin/JVM приложения используют тот же jar напрямую.
У него нет JNI или JNA моста и нет runtime-зависимостей, а нативная библиотека `mathwright-ffi` упакована как classpath-ресурс по платформам.
Загрузчик проверяет `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` и затем упакованный ресурс и сообщает все проверенные места и определённую платформу при ошибке.
Поддерживаемая матрица CI: Linux x64, macOS arm64 и Windows x64.
Нативные ошибки отображаются в проверяемые значения `MathwrightException` с общими статусами, локальными UTF-16 spans, `byteSpan` и типизированными полями диагностик, а ошибки загрузки библиотеки используют отдельный `MathwrightLoadException`.
Хост имеет `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile` и `limitsForProfile` движка, плюс `fonts`, операции цепочки текстового fallback, `RequestOptions` с форматом, преамбулой и переопределением лимитов и `InspectOptions`.
Объекты Scene выставляют предупреждения, trace, hit-testing, прямоугольники выделения, опции рендера и draw commands через операции `mw_engine_*` и `mw_scene_*` C ABI.
Смотрите [Встраивание в JVM](../../how-to/embed-in-jvm/) для API и сборки.

## Apple-хост

Apple-хост живёт в `apple/` и нацелен на macOS 12+ и iOS 15+ со Swift 5.9 и Xcode 15.
Swift-пакет объединяет бинарную цель XCFramework `CMathwrightFFI` с целью обёртки `Mathwright`. `apple/scripts/build-xcframework.sh` собирает слайсы macOS arm64 и x86_64, iOS device arm64 и iOS Simulator arm64 и x86_64 из `mathwright-ffi` воспроизводимым шагом `xcodebuild -create-xcframework`.
`MathwrightEngine` и `MathwrightScene` владеют нативными handle и освобождают их в `deinit` и `close()`.
Нативные ошибки отображаются в значения `MathwrightError` с общими числовыми `ErrorCode`, kind, кодом диагностики, стадией, форматом, локальными offset и span, `byteSpan`, путём, details JSON, строкой, колонкой, типизированными полями лимита и глифа и нативным сообщением.
`Limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `clearCache` и `capabilities` используют общий контракт C ABI.
`parse`, `inspect`, `measure`, `validate`, `layout`, `renderSvg`, `renderRgba`, `sceneToCommands` и `renderMathml` возвращают типизированные Swift-значения, а `fonts()` и методы текстового fallback выставляют интроспекцию шрифтов.
Поддерживаемая матрица CI: Swift-тесты macOS x86_64 и arm64 плюс сборки iOS device и Simulator.
Смотрите [Встраивание в Apple](../../how-to/embed-on-apple/) для примеров API и сборки.

## Android-хост

Android-хост живёт в `android/` и упаковывает AAR с Kotlin/Java API пакета `org.mathwright.android`.
JNI-экспорты живут в `crates/mathwright-ffi` за feature `jni`, поэтому `unsafe` остаётся внутри разрешённого FFI-крейта, а символы C ABI не меняются.
AAR поддерживает `arm64-v8a` и `x86_64` и содержит классы, JNI-библиотеки, manifest, README, лицензии, consumer ProGuard rules и метаданные версии.
Сборка читает версию AAR и версию ABI из workspace `Cargo.toml` и сгенерированного C-заголовка и кросс-компилирует с закреплённым Android NDK и общим `Cargo.lock`.
Нативные Android-библиотеки слинкованы с выравниванием страниц 16 КБ для Android 15+, а AAR-чекер проверяет выравнивание ELF `PT_LOAD`.
API выставляет `MathwrightEngine`, `MathwrightScene`, `MathwrightException`, `MathwrightLoadException`, `ErrorCode`, `Capabilities`, `RenderOptions`, `RgbaImage`, `FontLoader` и `BitmapHelper`.
`RgbaImage` несёт RGBA с явными метаданными, а `BitmapHelper` конвертирует его в `ARGB_8888` с проверенным порядком каналов, тогда как `renderBitmap` возвращает `Bitmap` напрямую.
Формат-нейтральные методы принимают enum `InputFormat` и по умолчанию используют `InputFormat.TEX`.
`capabilities()` сообщает хост `android-jni`, выходы, операции, профили лимитов, сериализованный доступ к handle и текущие deviations.
Android-хост выставляет SVG, RGBA, команды Canvas, trace, fonts, MathML и формат-нейтральные операции, а его исключения используют локальные UTF-16 spans плюс `byteSpan`.
Ночная CI-задача собирает AAR, запускает host JVM unit-тесты и проверяет обе ABI-библиотеки.
Еженедельный и ручной workflow Android-эмулятора запускает инструментированный smoke на `x86_64` с образами API 30 `default` в программном режиме TCG.
Смотрите [Встраивание в Android](../../how-to/embed-on-android/) для API и сборки.

## Node.js-адаптеры

Node.js N-API адаптер живёт в `crates/mathwright-node` и использует `@napi-rs/cli`.
Опубликованный пакет это `@mathwright/core` с пятью платформенными пакетами `@mathwright/core-<platform>`.
Первый срез поддерживает `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` и `win32-x64-msvc`.
Пакет без области `mathwright` это тонкий мост, реэкспортирующий все экспорты `@mathwright/core`.
Пакет имеет вручную поддерживаемый `index.d.ts` с типизированными интерфейсами результатов, проверяемый против сгенерированного `binding.d.ts` в CI.
Загрузчик выбирает сначала локальную сборку, затем подходящий платформенный пакет и сообщает ошибку с текущей платформой, когда ничего не найдено.
Адаптер независим от OpenHarmony N-API крейта и не должен тянуть OHOS-код.
Node.js-хосты выставляют полные лимиты и профили, предупреждения в результатах, текстовый fallback-шрифт, `fonts()`, request-scoped преамбулы, фильтрованный inspect, `trace/1`, hit-testing, прямоугольники выделения и локальные UTF-16 смещения ошибок с `byte_span`.
Браузерный пакет `@mathwright/wasm` собирается из `crates/mathwright-wasm` с `--target web` и никогда не откатывается к другому рендереру.
Путь Node.js WASM с `--target nodejs` проверяется smoke-тестами CI.
Смотрите [Публикацию npm-пакетов](../../contributing/publish-npm/) для раскладки пакетов и trusted publishing.

## Политика веб-fallback

Ядро и `mathwright-wasm` никогда молча не откатываются к KaTeX, MathJax или другому рендереру.
Неподдерживаемый вход или отсутствующий математический глиф возвращает структурированный код ошибки.
Веб-приложение может реализовать явный opt-in fallback на уровне страницы или фреймворка и должно записывать, какой рендерер дал каждый результат.

## Расширения и статические Rust-плагины

Расширения линкуются во время компиляции через узкие Rust-трейты.

- **Плагин frontend-а:** реализуйте `NamedFrontend` из `mathwright-input` с `id()`, необязательным `capabilities()` и `parse()`, возвращающим `MathIrDocument`. Зарегистрируйте его через `Engine::register_frontend(Arc::new(frontend))`. `Engine::parse_with_frontend` и `Engine::layout_with_frontend` принимают строку `FrontendId` без изменения встроенного enum `InputFormat`, валидируют возвращённый IR, применяют входные лимиты, ставят `metadata.input_format` и сохраняют пользовательский формат в `MathwrightError::Frontend`. Зарегистрированные frontend-ы появляются в `capabilities().inputs`.
- **Плагин бэкенда рендера:** реализуйте `RenderBackend` из `mathwright-render` с `begin`, `glyph`, `rule`, `path` и `finish`, затем вызовите `render_scene` со Scene, `FontSet` и `RenderOptions`. Драйвер валидирует Scene и glyph id до отправки примитивов и учитывает resolved и current-color режимы.
- **Встроенные frontend-ы:** продолжают реализовывать трейт `Frontend` с фиксированным `InputFormat` и публикуют метаданные версии, профиля и возможностей.
- **Провайдеры шрифтов:** `MathFontProvider` определяет метрики, покрытие и контуры для пользовательских источников шрифтов.
- **Привязки хостов:** оборачивайте фасад или C ABI для языка или рантайма и сообщайте реальные capabilities, features и deviations.

Статические плагины это доверенный код времени компиляции.
Они обязаны быть детерминированными, уважать `InputLimits`, отображать пользовательский синтаксис в существующий канонический Math IR и заполнять записи source map для каждого узла со span.

## Проверка

Общий conformance-корпус проверяет кросс-форматную эквивалентность, детерминизм Scene, golden-снимки рендереров и smoke-тесты хостов.
Добавление хоста требует проходящей сборки, smoke-теста, который проверяет версию, вёрстку, инспекцию, лимиты и рендер, документированных capabilities и записей в CI и матрице хостов.
