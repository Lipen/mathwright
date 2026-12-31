---
title: "Выбор пакета"
description: "Сравните крейты, npm-пакеты, готовые архивы и платформенные хосты Mathwright перед установкой."
---

Mathwright держит разбор, вёрстку и рендеринг в одном ядре на Rust и поставляет его через небольшие адаптеры хостов.
Выберите хост под своё окружение, а детали API смотрите в руководстве хоста.
Общие операции перечислены в [справочнике API и адаптеров](../surfaces/), а [Платформенные адаптеры](../../explanation/platform-adapters/) связывают каждый хост с его выводами и покрытием в CI.

## Матрица пакетов

| Экосистема | Пакет или артефакт | Где взять | Когда выбрать | Шрифт в хосте |
|---|---|---|---|---|
| Rust-библиотека | Фасадный крейт `mathwright` | crates.io | Приложения и сервисы, которые встраивают движок напрямую | Зарегистрируйте шрифт OpenType MATH самостоятельно |
| Крейты-строительные блоки | `mathwright-core`, `mathwright-input`, `mathwright-ir`, `mathwright-scene`, `mathwright-render`, `mathwright-svg`, `mathwright-pdf`, `mathwright-raster`, `mathwright-speech`, `mathwright-agent`, `mathwright-font` и остальные крейты рабочего пространства | crates.io | Свои фронтенды, бэкенды рендеринга, контракты и общие версии | Как у фасада |
| Аддон Node.js | `@mathwright/core` | npm | Node.js, Electron и worker threads с готовыми нативными бинарниками | Зарегистрируйте шрифт OpenType MATH самостоятельно |
| Мост Node.js | `mathwright` | npm | Проекты, которым нужно имя без скоупа и тот же API, что у `@mathwright/core` | Как у `@mathwright/core` |
| Браузерный WASM | `@mathwright/wasm` | npm | Полный API для браузера и сборщика: SVG, MathML, RGBA, PDF, команды отрисовки, экспорт текста, частичная вёрстка и диапазоны исходника | Получите или включите шрифт и вызовите `registerFont` |
| Slim WASM | `@mathwright/wasm/slim` | подпуть npm-пакета `@mathwright/wasm` | Все входные форматы, SVG, MathML, команды отрисовки и экспорт текста без PDF- и raster-бэкендов | Тот же явный вызов `registerFont` |
| Веб-компонент | `@mathwright/wasm/element` | подпуть npm-пакета `@mathwright/wasm` | Обычный HTML или сборщик с тегами `<mathwright-formula>` | Встроенный Latin Modern Math загружается при первом рендере, а `font-url` его заменяет |
| Node SSR | `@mathwright/wasm/ssr` | подпуть npm-пакета `@mathwright/wasm` | Серверный SVG, MathML и декларативный shadow DOM в Node | Встроенный Latin Modern Math, свой шрифт передаётся байтами через `font` и `fontUrl` |
| C ABI | `mathwright-ffi`, `include/mathwright.h` и готовые архивы | крейт на crates.io и архивы GitHub Releases | Хосты на C, FFI и привязки к другим языкам | В готовых архивах есть шрифты, хост регистрирует их явно |
| C++ | Обёртка `cpp/include/mathwright.hpp` и пакет CMake | Входит в архив C ABI и в репозиторий | Приложения на C++17 с RAII-типами и исключениями | Как в архиве C ABI |
| JVM | JAR `org.mathwright`, собранный из `java/` | Локальная сборка Gradle, файловая зависимость | Приложения на Java 22+ и Kotlin/JVM | Передайте шрифт путём или байтами |
| Android | AAR `org.mathwright.android` и опциональный AAR `mathwright-compose` | Архивы GitHub Releases и локальная сборка Gradle | Android-приложения с API 24+ и ABI `arm64-v8a` и `x86_64` | AAR не содержит шрифт, положите его в assets и загрузите через `FontLoader` |
| Apple | Swift-пакет `Mathwright` | Zip на GitHub Releases и локальный Swift-пакет | Приложения для macOS 12+ и iOS 15+ | В архиве есть Latin Modern Math, добавьте файл в ресурсы приложения и зарегистрируйте его |
| OpenHarmony | HAR `mathwright-ohos` и N-API-модуль `mathwright_ohos` | Архив GitHub Releases и локальная сборка HAR | Приложения ArkTS с ABI `arm64-v8a` и `x86_64` | HAR не содержит шрифт, положите его в rawfile и передайте байты |
| CLI | Крейт `mathwright-cli` и бинарник `mathwright` | crates.io | Скрипты, CI, пакетная конвертация и проверка | Latin Modern Math встроен |
| MCP-сервер | Бинарник `mathwright-mcp` | Репозиторий и тег GitHub, `publish = false` | Агенты через JSON-RPC по stdio | Latin Modern Math встроен |

Рабочее пространство публикует фасад `mathwright` и вспомогательные крейты на crates.io.
У `mathwright-viewer`, `mathwright-node` и `mathwright-mcp` стоит `publish = false`, а адаптер Node поставляется в npm как `@mathwright/core`.
Для обычного встраивания в Rust используйте фасад, а небольшие крейты подключайте только ради собственных фронтендов, бэкендов рендеринга или общих контрактов.
`@mathwright/core` объявляет пять платформенных пакетов точными опциональными зависимостями: `@mathwright/core-linux-x64-gnu`, `@mathwright/core-linux-arm64-gnu`, `@mathwright/core-darwin-x64`, `@mathwright/core-darwin-arm64` и `@mathwright/core-win32-x64-msvc`.
Устанавливайте `@mathwright/core` или мост `mathwright`, а не платформенный пакет вручную.
Android AAR, Swift-пакет Apple и HAR OpenHarmony это архивы релиза или локальные сборки, а не пакеты npm или crates.io.
JVM JAR собирается локально из `java/`.

## Крейты Rust

Подключите фасадный крейт и включите только нужные бэкенды рендеринга.
Возможности `svg` и `pdf` включены по умолчанию, `raster` добавляет PNG и RGBA, а `speech` добавляет нейтральный план `speech/1` и базовый English-рендерер.

```toml
[dependencies]
mathwright = { version = "0.12", features = ["svg", "pdf", "raster"] }
```

В крейте нет файла шрифта.
Зарегистрируйте `fonts/latinmodern-math.otf` из этого репозитория или шрифт OpenType MATH из бандла приложения до первой вёрстки.
Текстовые шрифты для `\text{}` живут отдельно от математического и образуют упорядоченную цепочку запасных вариантов.
Устройство движка, параметры запроса и собственные фронтенды описаны в руководстве [Встроить в Rust](../../how-to/embed-in-rust/).

## Пакеты Node.js

Установите канонический пакет Node.js или мост без скоупа, если вам нужно такое имя пакета.

```sh
npm install @mathwright/core
npm install mathwright
```

`@mathwright/core` поддерживает Node.js 18 и новее и выбирает готовый нативный аддон для Linux x64 и arm64, macOS x64 и arm64, а также Windows x64.
Мост `mathwright` построчно реэкспортирует все экспорты `@mathwright/core` и не добавляет собственного API.
В пакете нет файла шрифта, поэтому прочитайте байты шрифта из файла или бандла и вызовите `engine.registerFont(name, bytes)` до рендеринга.
Для сервера без нативных бинарников используйте `@mathwright/wasm/ssr` из того же семейства пакетов.
Подробности смотрите в разделе [Работа в браузере](../../how-to/render-on-the-web/#использование-из-nodejs) и в [Node.js N-API API](../surfaces/#nodejs-n-api-api).

## Пакеты WASM для браузера и Node

Установите один пакет и выберите точку входа под свою страницу.

```sh
npm install @mathwright/wasm
```

| Точка входа | Движок | Когда выбрать | Шрифт |
|---|---|---|---|
| `@mathwright/wasm` | Полный движок | Нужны все рендереры, включая `renderRgba` и `renderPdf`, а также частичная вёрстка и диапазоны исходника | Получите или включите шрифт OpenType MATH и вызовите `registerFont` |
| `@mathwright/wasm/slim` | Урезанный движок | Нужны все входные форматы и SVG, MathML, команды отрисовки и экспорт текста без PDF- и raster-бэкендов | Тот же явный вызов `registerFont` |
| `@mathwright/wasm/element` | Урезанный движок внутри `<mathwright-formula>` | Нужны декларативные HTML-теги с shadow DOM, потоковым режимом, выделением, синхронизацией с исходником и измерениями | Встроенный Latin Modern Math загружается лениво при первом рендере, `font-url` его заменяет |
| `@mathwright/wasm/ssr` | Урезанный движок из Node | Нужны SVG, MathML и декларативный shadow DOM на сервере для гидрации | Встроенный Latin Modern Math, свой серверный шрифт передаётся байтами через `font` и `fontUrl` |

Корневая точка входа и `/slim` дают прямой доступ к движку.
Корневая точка входа предоставляет полный API.
Точка входа `/slim` сохраняет все входные форматы, SVG, MathML, команды отрисовки и экспорт текста, но убирает `renderPdf` и `renderRgba`.
Элемент `<mathwright-formula>` и серверный помощник SSR используют урезанный движок внутри.
Пакет поставляет `fonts/latinmodern-math.otf` в каталоге `fonts/`, но корневой и урезанный движки не загружают его сами.
Раздайте этот файл или свой шрифт OpenType MATH и передайте его байты в `registerFont`.
Элемент по умолчанию загружает встроенный шрифт и принимает `font-url` для математического шрифта и `text-font-url` для текстовых шрифтов.
Серверный помощник принимает байты `font` и `fontUrl` для своего математического шрифта, а также `textFonts` для упорядоченной цепочки текстовых шрифтов.
Пакет содержит сгенерированные модули WASM, бинарники `.wasm`, декларации TypeScript, веб-компонент, помощники SSR, встроенный шрифт и лицензии.

```js
import init, { MathwrightEngine } from "@mathwright/wasm"

await init()
const engine = new MathwrightEngine()
```

```js
import "@mathwright/wasm/element"
```

```js
import { renderFormulaSvg } from "@mathwright/wasm/ssr"
```

Смотрите [Работу в браузере](../../how-to/render-on-the-web/), [Как использовать веб-компонент](../../how-to/use-web-component/) и [WebAssembly API](../surfaces/#webassembly-api).

## C ABI и C++

Готовые архивы C ABI публикуются на [GitHub Releases](https://github.com/Lipen/mathwright/releases) для Linux x64 и arm64, Windows x64, macOS x64 и arm64, а также OpenHarmony arm64 и x64.
Каждый архив содержит `include/mathwright.h`, header-only обёртку `include/mathwright.hpp`, shared-библиотеку, `lib/cmake/Mathwright`, `lib/pkgconfig/mathwright.pc`, `share/mathwright/fonts/latinmodern-math.otf` для математики, `share/mathwright/fonts/lmroman10-regular.otf` для `\text{}` и лицензии.

```sh
tar -xzf mathwright-0.12.0-linux-x64.tar.gz
```

В CMake используйте `find_package(Mathwright CONFIG REQUIRED)` и линкуйте `Mathwright::mathwright`, а в Meson берите `dependency('mathwright')`.
Если нужна локальная статическая библиотека или своя цель, соберите из исходников командой `cargo build --release -p mathwright-ffi`.
Шрифты в архиве лежат для удобства, и хост всё равно регистрирует шрифт OpenType MATH явно через `mw_engine_register_font` или обёртку C++.
Смотрите [Встроить через C ABI](../../how-to/embed-via-c-abi/) и [Встроить в C++](../../how-to/embed-in-cpp/).

## JVM

JVM-хост представляет собой библиотеку для Java 22+ поверх C ABI через Foreign Function and Memory API.
Она предоставляет классы `org.mathwright`, и тот же JAR работает из Java и Kotlin/JVM без зависимостей во время выполнения.

```sh
cargo build --locked -p mathwright-ffi
cd java
./gradlew jar
```

Скопируйте `java/build/libs/mathwright-jvm-<version>.jar` в приложение как `libs/mathwright-jvm.jar`.

```kotlin
dependencies {
    implementation(files("libs/mathwright-jvm.jar"))
}
```

JAR содержит Java-классы и нативную библиотеку той платформы, на которой он собран.
Файла шрифта в нём нет, поэтому зарегистрируйте шрифт путём или массивом байтов до рендеринга.
На JDK 24 и новее добавьте `--enable-native-access=ALL-UNNAMED`.
CI проверяет Linux x64, macOS arm64 и Windows x64.
Смотрите [Встроить в JVM](../../how-to/embed-in-jvm/).

## Android

Релизные сборки прикладывают к [GitHub Releases](https://github.com/Lipen/mathwright/releases) два архива Android: `mathwright-android-<version>-release.aar` для базового хоста и `mathwright-compose-<version>-release.aar` для опционального слоя Compose.
Оба AAR содержат библиотеки `arm64-v8a` и `x86_64` и требуют Android API 24 или новее.
Скопируйте базовый AAR в модуль приложения как файловую зависимость.

```sh
cp android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar \
  app/libs/mathwright-android.aar
```

```kotlin
dependencies {
    implementation(files("libs/mathwright-android.aar"))
}
```

Базовый AAR не содержит шрифт.
Положите шрифт OpenType MATH в `app/src/main/assets/fonts/` и прочитайте его через `FontLoader.readAsset` до регистрации.
Опциональный AAR `mathwright-compose` добавляет `MathBlock`, строчный `MathText` и `MathEditor` и не тянет зависимости Compose в базовый AAR.
Смотрите [Встроить в Android](../../how-to/embed-on-android/).

## Apple

Swift-пакет публикуется как `mathwright-apple-<version>.zip` на [GitHub Releases](https://github.com/Lipen/mathwright/releases).
Он поддерживает macOS 12+ и iOS 15+ со Swift 5.9 и содержит `MathwrightFFI.xcframework` со слайсами macOS arm64 и x86_64, iOS device arm64, а также iOS Simulator arm64 и x86_64.
Добавьте распакованный каталог пакета как локальную зависимость Swift Package и подключите продукт `Mathwright`.

```swift
dependencies: [
    .package(path: "../Mathwright"),
],
targets: [
    .target(
        name: "MathDemo",
        dependencies: [
            .product(name: "Mathwright", package: "Mathwright"),
        ]
    ),
]
```

В архиве есть `fonts/latinmodern-math.otf`.
Добавьте этот файл в Copy Bundle Resources цели приложения и зарегистрируйте его байты через `registerFont` до рендеринга.
Смотрите [Встроить на Apple](../../how-to/embed-on-apple/).

## OpenHarmony

Хост OpenHarmony публикуется как `mathwright-ohos-<version>.har` на [GitHub Releases](https://github.com/Lipen/mathwright/releases).
Имя пакета `mathwright-ohos`, N-API-модуль называется `mathwright_ohos`, точка входа ArkTS лежит в `ohos/index.ets`, а HAR содержит библиотеки `arm64-v8a` и `x86_64`.
Добавьте HAR как локальную файловую зависимость и выполните `ohpm install`.

```json5
{
  "dependencies": {
    "mathwright-ohos": "file:../libs/mathwright-ohos.har"
  }
}
```

```sh
ohpm install
```

HAR не содержит шрифт.
Положите шрифт OpenType MATH в `entry/src/main/resources/rawfile/fonts/`, прочитайте его байты и передайте в `registerFont`.
Крейт и его публичная поверхность `MathwrightEngine` собраны из того же ядра, что и остальные хосты.
Смотрите [Встроить в OpenHarmony](../../how-to/embed-on-openharmony/).

## CLI и MCP

CLI публикуется как крейт `mathwright-cli` на crates.io и устанавливает бинарник `mathwright`.

```sh
cargo install mathwright-cli --locked
```

Latin Modern Math встроен, внешний шрифт не нужен.
Это основной вход для скриптов, CI, пакетной конвертации, проверки и отчётов по корпусу.
Смотрите [Как пользоваться CLI](../../how-to/use-the-cli/) и [Справочник CLI](../cli/).

У крейта `mathwright-mcp` стоит `publish = false`, поэтому сервер не публикуется на crates.io.
Крейт собирает отдельный от CLI бинарник, который говорит по JSON-RPC через stdio.
Установите его из клонированного репозитория или прямо из тега релиза.

```sh
cargo install --path crates/mathwright-mcp --locked
```

```sh
cargo install --git https://github.com/Lipen/mathwright --tag v0.12.0 --locked mathwright-mcp
```

Latin Modern Math встроен, а пути из аргументов ограничены каталогом `MATHWRIGHT_MCP_ROOT` или рабочим каталогом процесса.
Смотрите [Как использовать Mathwright из агентов](../../how-to/use-mathwright-from-agents/) и [Справочник по интерфейсу для агентов](../agent-surface/).

## Шрифты

Каждый математический глиф берётся из зарегистрированного шрифта OpenType MATH, и математические глифы никогда не подменяются системными шрифтами.
CLI, MCP-сервер, `<mathwright-formula>` и помощник SSR выбирают Latin Modern Math без настройки шрифта.
Остальным хостам нужен явный вызов регистрации.
В крейтах Rust, пакетах Node, JVM JAR, Android AAR и HAR OpenHarmony нет файла шрифта.
В npm-пакете `@mathwright/wasm` есть `latinmodern-math.otf` в каталоге `fonts/`, но корневой движок и `/slim` не загружают его сами, и хост должен раздать файл или передать его байты.
В готовых архивах C ABI и архиве Apple Swift тоже есть `latinmodern-math.otf`, и их хосты всё равно регистрируют его явно.
Текстовые шрифты независимы от математического.
Подключайте текстовые шрифты для `\text{}`, если в прозе встречаются письменности, которых нет в математическом шрифте, или задавайте цепочку запасных вариантов через `setTextFontFallbacks`.
Отсутствующий математический глиф даёт ошибку, а непокрытый текстовый кластер даёт предупреждение `text_missing_glyph`.
Смотрите [Шрифты и вёрстка](../../explanation/math-fonts-and-layout/).

## Что и где публикуется

- В npm публикуется восемь пакетов: `@mathwright/core`, пять его платформенных пакетов `@mathwright/core-<platform>`, `@mathwright/wasm` и мост `mathwright`.
- На crates.io попадают корневой крейт `mathwright` и восемнадцать крейтов рабочего пространства, всего девятнадцать пакетов, а `mathwright-viewer`, `mathwright-node` и `mathwright-mcp` остаются с `publish = false`.
- На GitHub Releases лежат архивы C ABI и C++, AAR хоста Android и Compose, zip Apple Swift и HAR OpenHarmony вместе с `SHA256SUMS`.
- JVM JAR собирается локально из `java/`, а настольный просмотрщик запускается из клона командой `cargo run -p mathwright-viewer`.
- MCP-сервер ставится из клона или тега Git, потому что его нет на crates.io.
