---
title: "Платформенные адаптеры и расширения"
description: "Mathwright держит вёрстку, Math IR и шрифты в общем ядре, а платформенные особенности выносит в тонкие адаптеры."
---

Mathwright держит вёрстку, Math IR и шрифты в общем ядре, а платформенные особенности выносит в тонкие адаптеры.
Контракт одинаков для каждого хоста: разобрать, проинспектировать, измерить, проверить, отрисовать и сообщить возможности.
Реализации могут различаться, когда общая сборка была бы неполной, тяжёлой или неудобной на платформе, но они должны сходиться к одним контрактам, кодам ошибок и ограничениям.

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
    <p>Android, Apple и OpenHarmony линкуют Rust-ядро внутрь приложения, кладут рядом шрифт OpenType MATH и используют платформенные API вроде Bitmap, CGImage, PixelMap и ImageSpan. Они не запускают WebView и сохраняют те же Math IR, Scene, лимиты и числовые коды ошибок, что CLI и браузерный хост.</p>
  </div>
  <div class="mw-native-note">
    <h3>Почему не просто KaTeX в WebView?</h3>
    <p>Веб-рендереру вроде KaTeX или MathJax нужны HTML, CSS и JavaScript-рантайм плюс мост для пикселей или данных доступности. WebView может быть правильным выбором для web-first приложения, но это не нативный путь встраивания. Mathwright оставляет <code>@mathwright/wasm</code> одним из хостов и даёт нативным приложениям тот же движок без браузерного рантайма.</p>
  </div>
</div>

## Матрица хостов

| Хост | Транспорт | Статус | Вывод | CI |
|---|---|---|---|---|
| Rust API | Фасадный крейт | готово | SVG, PDF, PNG, RGBA, команды Canvas, MathML | тесты workspace |
| CLI | Нативный бинарник и WASI | готово | SVG, PDF, PNG, RGBA, команды Canvas, JSON, MathML | эталонные проверки, корпус, хеш wasmtime, тесты CLI для агентов |
| MCP host | stdio JSON-RPC в `mathwright-mcp` | готово | Общие агентские операции и конверты | тесты протокола |
| C ABI | `mathwright-ffi` | готово | SVG, RGBA, команды Canvas, JSON-разбор, инспекция, измерение и валидация | C-smoke, проверка заголовка |
| WASM browser | `@mathwright/wasm` из цели web у `mathwright-wasm` | готово | SVG, PDF, RGBA, команды Canvas, MathML, JSON-разбор, инспекция, измерение и валидация | headless Chrome, ограничение размера, npm staging |
| Node.js WASM | цель nodejs у `mathwright-wasm` | готово | SVG, PDF, RGBA, команды Canvas, MathML, JSON-разбор, инспекция, измерение и валидация | Node smoke |
| Node.js N-API | `@mathwright/core` из `mathwright-node` | готово | SVG, PDF, RGBA, команды Canvas, MathML, JSON-разбор, инспекция, измерение и валидация | Node smoke, npm staging, проверка потребителем |
| OpenHarmony | N-API и HAR в `mathwright-ohos` | готово | SVG, PNG, RGBA, команды Canvas, MathML, JSON-разбор, инспекция, измерение и валидация | кросс-сборка, проверка символов, HAR |
| JVM | Java 22+ FFM поверх C ABI для Java и Kotlin | готово | SVG, RGBA, команды Canvas, JSON-разбор, инспекция, измерение и валидация | Linux x64, macOS arm64, Windows x64 JVM smoke |
| Apple | Swift-пакет поверх C ABI с XCFramework | готово | SVG, RGBA, команды Canvas, JSON-разбор, инспекция, измерение и валидация | Swift-тесты macOS arm64 и x86_64, сборки iOS устройства и симулятора |
| Android | JNI поверх C ABI и AAR | готово | SVG, RGBA, команды Canvas, Scene, JSON-разбор, инспекция, измерение и валидация | unit-тесты, проверки AAR, эмуляционный smoke на x86_64 |
| GPU | Потребитель Scene или команд Canvas | исследование | GPU-холст хоста | сначала прототип |
| no_std и MCU | Лёгкий проигрыватель Scene | исследование | Запечённые глифы и команды Scene | сначала прототип |

## Контракт возможностей

Каждый хост предоставляет `capabilities` и возвращает версионированный JSON-документ со схемой [`capabilities/1`](../../reference/schemas/).
Документ содержит:

- Идентификатор хоста и версия движка.
- Версии схем для Math IR, модели, метрик шрифта, фронтендов, внутренней Scene и вёрстки.
- Поддерживаемые входные форматы с версиями, поддерживаемыми конструкциями, неподдерживаемыми конструкциями, политикой неизвестных атрибутов и кодами потерь.
- Выводы, операции и скомпилированные возможности.
- Активные ограничения ресурсов.
- Модель потоков и флаг детерминированности.
- Явные платформенные отклонения.

Отклонение записывает платформу, затронутую возможность, причину и наблюдаемое влияние.
Побайтово идентичный вывод это свойство конкретной реализации бэкенда, и его проверяют эталонные тесты и хеши Scene.
Платформенный вариант, который не может сохранить общую возможность, должен объявить отклонение в capabilities и документации.

## Владение и потоки

Движок владеет зарегистрированными байтами шрифтов после регистрации, поэтому хостам не нужно держать исходные буферы живыми.
Результаты рендеринга возвращаются как владеемые буферы или типизированные массивы JavaScript.
Дескрипторы C ABI освобождаются через `mw_engine_destroy`, `mw_scene_destroy` и `mw_buf_free`.
Rust-движок реализует `Send + Sync` и синхронизирует кэш вёрстки внутри себя.
Хосты с однопоточным временем выполнения сериализуют вызовы и сообщают об этом в `capabilities.thread_model`.
Паника никогда не пересекает границу C ABI, N-API или JNI.
Точки входа FFI перехватывают панику и возвращают `MW_ERR_INTERNAL`.

## Паритет ошибок и ограничений

Все хосты используют одни и те же числовые коды ошибок: неверный аргумент 1, разбор 2, неподдерживаемая конструкция 3, отсутствующий глиф 4, шрифт 5, лимит ресурсов 6, Scene 7, рендеринг 8, внутренняя ошибка 9, IR 10, фронтенд 11, отмена 12 и io 13.
C ABI возвращает `mw_status` и структурированный потокобезопасный снимок `mw_last_error_info()` со статусом, кодом, категорией, стадией, сообщением, форматом, путём, JSON-деталями и байтовым диапазоном.
C++, JVM, Android и Apple читают этот снимок напрямую, а WASM, Node и OHOS бросают JS `Error` с именем `MathwrightError` и свойствами `status`, `kind`, `code`, `stage`, `message` и необязательными исходными полями.
Каждый хост применяет один и тот же объект `Limits` и может только ужесточать ограничения по платформенным причинам.
Каждый хост также предоставляет engine-scoped операцию `setPreamble(text)`, которая компилирует и атомарно заменяет или очищает ограниченную TeX-преамбулу, а преамбула влияет только на TeX-вход.
Ошибки разбора входа используют стадию диагностики `input` и структурированные записи диагностики.

## JVM-хост

JVM-хост живёт в `java/` и рассчитан на Java 22+ с Foreign Function and Memory API поверх C ABI.
Публичный API состоит из Java-классов, поэтому Kotlin/JVM-приложения используют тот же jar напрямую.
В нём нет JNI или JNA-моста и runtime-зависимостей; нативная библиотека `mathwright-ffi` упаковывается как ресурс classpath для каждой платформы.
Загрузчик проверяет `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY`, а затем упакованный ресурс, и при ошибке сообщает все проверенные пути и определённую платформу.
Поддерживаемая матрица CI: Linux x64, macOS arm64 и Windows x64.
Нативные ошибки превращаются в проверяемый `MathwrightException` с общими статусами, а ошибки загрузки библиотеки используют отдельный `MathwrightLoadException`.
Операции снимка лимитов и очистки кэша в C ABI обеспечивают `MathwrightEngine.limits()`, `setLimits()` и `clearCache()`.
См. [Встроить в JVM](../../how-to/embed-in-jvm/) для API и шагов сборки.

## Apple-хост

Apple-хост живёт в `apple/` и рассчитан на macOS 12+ и iOS 15+ со Swift 5.9 и Xcode 15.
Swift-пакет объединяет бинарную цель XCFramework `CMathwrightFFI` и Swift-цель обёртки `Mathwright`. `apple/scripts/build-xcframework.sh` собирает слайсы macOS arm64 и x86_64, iOS устройства arm64 и iOS Simulator arm64 и x86_64 из `mathwright-ffi` воспроизводимым шагом `xcodebuild -create-xcframework`.
`MathwrightEngine` и `MathwrightScene` владеют нативными дескрипторами и освобождают их в `deinit` и `close()`.
Нативные ошибки превращаются в значения `MathwrightError` с общими числовыми `ErrorCode`, `kind`, `diagnosticCode`, `stage`, необязательными `format`, `offset`, `path`, `detailsJson`, а также нативным сообщением.
`Limits`, `setLimits`, `clearCache` и `capabilities` используют общий контракт C ABI, а `parse`, `inspect`, `measure`, `validate` и `sceneToCommands` возвращают типизированные Swift-значения.
Поддерживаемая матрица CI это Swift-тесты macOS x86_64 и arm64 плюс сборки под iOS устройство и Simulator.
См. [Встроить на Apple](../../how-to/embed-on-apple/) для примеров API, шагов сборки и ограничений.

## Android-хост

Android-хост живёт в `android/` и упаковывает AAR с пакетом Kotlin/Java API `org.mathwright.android`.
JNI-экспорты живут в `crates/mathwright-ffi` за функцией `jni`, поэтому `unsafe` остаётся внутри существующего разрешённого крейта FFI, а символы C ABI не меняются.
Первая волна AAR поддерживает `arm64-v8a` и `x86_64` и содержит классы, JNI-библиотеки, манифест, README, лицензии, consumer-правила ProGuard и метаданные версии.
Сборка читает версию AAR из корневого `Cargo.toml`, а версию ABI из сгенерированного C-заголовка, и кросс-компилирует с закреплённым Android NDK и общим `Cargo.lock`.
Нативные Android-библиотеки линкуются с выравниванием страниц 16 КБ для устройств Android 15+, а проверка AAR проверяет выравнивание ELF `PT_LOAD`.
API предоставляет `MathwrightEngine`, `MathwrightScene`, `MathwrightException`, `MathwrightLoadException`, `ErrorCode`, `Capabilities`, `RenderOptions`, `RgbaImage`, `FontLoader` и `BitmapHelper`.
`RgbaImage` хранит прямой RGBA, а `BitmapHelper` преобразует его в `ARGB_8888` с проверенным порядком каналов. `capabilities()` сообщает хост `android-jni`, выводы `svg`, `rgba`, `canvas-commands` и `scene`, сериализованный доступ к одной ручке и пустой список отклонений, потому что доступны все операции C ABI.
Вывод PDF, PNG и MathML не входит в C ABI и поэтому не заявляется Android-хостом.
Ночная CI-задача собирает AAR, запускает host-JVM unit-тесты и проверяет обе ABI-библиотеки.
Еженедельный и ручной Android-эмуляторный workflow запускает инструментальные smoke-тесты на `x86_64` с образом API 30 `default` в программном режиме TCG.
См. [Встроить в Android](../../how-to/embed-on-android/) для API и шагов сборки.

## Адаптеры Node.js

Адаптер Node.js N-API находится в `crates/mathwright-node` и использует `@napi-rs/cli`.
Опубликованный пакет называется `@mathwright/core` и имеет пять платформенных пакетов под `@mathwright/core-<platform>`.
Первый срез поддерживает `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` и `win32-x64-msvc`.
Пакет `mathwright` без области видимости это тонкий мост, который реэкспортирует все экспорты `@mathwright/core`.
У пакета есть вручную поддерживаемый `index.d.ts` с типизированными интерфейсами результатов, который в CI сверяется со сгенерированным `binding.d.ts`.
Загрузчик сначала выбирает локальную сборку, затем подходящий платформенный пакет, а если ничего нет, сообщает ошибку с текущей платформой.
Адаптер не зависит от крейта OpenHarmony N-API и не должен тянуть код OHOS.
Браузерный пакет `@mathwright/wasm` собирается из `crates/mathwright-wasm` с `--target web` и никогда не откатывается к другому рендереру.
Путь Node.js WASM с `--target nodejs` остаётся целью дымовых проверок CI и в первом срезе не публикуется отдельным пакетом.
См. [Публикация npm-пакетов](../../contributing/publish-npm/) для структуры пакетов и trusted publishing.

## Политика веб-отката

Ядро и `mathwright-wasm` никогда не откатываются молча к KaTeX, MathJax или другому рендереру.
Неподдерживаемый ввод или отсутствующий глиф возвращает структурированный код ошибки.
Веб-приложение может реализовать явный откат по выбору на уровне страницы или фреймворка и должно записывать, какой рендерер дал каждый результат.

## Расширения и статические Rust-плагины

Расширения подключаются на этапе компиляции через узкие Rust-трейты; runtime-загрузчика и динамического ABI нет.

- **Плагин фронтенда:** реализуйте `NamedFrontend` из `mathwright-input` с `id()`, необязательным `capabilities()` и `parse()`, возвращающим `MathIrDocument`. Зарегистрируйте его через `Engine::register_frontend(Arc::new(frontend))`. `Engine::parse_with_frontend` и `Engine::layout_with_frontend` принимают строковый `FrontendId`, не меняя встроенный enum `InputFormat`, валидируют полученный IR, применяют input-лимиты, ставят `metadata.input_format` и сохраняют кастомный формат в `MathwrightError::Frontend`. Зарегистрированные фронтенды попадают в `capabilities().inputs`.
- **Плагин бэкенда отрисовки:** реализуйте `RenderBackend` из `mathwright-render` с `begin`, `glyph`, `rule`, `path` и `finish`, затем вызовите `render_scene` со Scene, `FontSet` и `RenderOptions`. Драйвер валидирует Scene и id глифов до отправки примитивов.
- **Встроенные фронтенды:** по-прежнему реализуют трейт `Frontend` с фиксированным `InputFormat`.
- **Провайдеры шрифтов:** `MathFontProvider` описывает метрики, покрытие и контуры для нестандартных источников; внедрение в `Engine` пока не открыто.
- **Привязки хостов:** оборачивают фасад или C ABI для языка или времени выполнения.

Статические плагины это доверенный compile-time код. Они должны быть детерминированными, уважать `InputLimits` и отображать кастомный синтаксис в существующий канонический Math IR или потреблять существующие примитивы Scene. Пользовательские IR-узлы, layout-хуки, недоверенные WASM-плагины и динамический нативный ABI намеренно отсутствуют до появления конкретного потребителя.

## Проверка

Общий корпус соответствия проверяет эквивалентность фронтендов, детерминированность Scene, эталонные проверки рендереров и дымовые тесты хостов.
Добавление хоста требует проходящей сборки, дымового теста на вёрстке, инспекции и рендеринге, документированных возможностей и записей в CI и матрице хостов.
