---
title: "Встроить Mathwright на платформах Apple"
description: "Swift-пакет Mathwright для macOS и iOS с тонкой обёрткой над C ABI и упакованным XCFramework."
---

Apple-хост это тонкий Swift-пакет для macOS 12+ и iOS 15+ поверх C ABI Mathwright.
Он делегирует разбор, вёрстку и рендеринг C ABI.
Пакет объединяет бинарную цель XCFramework `CMathwrightFFI` и Swift-цель обёртки `Mathwright`.
См. [нативные хосты и веб-рендерер](../../explanation/platform-adapters/) для мобильных макетов и границы нативного встраивания.

## Требования и поддерживаемые слайсы

- macOS 12 или новее со Swift 5.9 и Xcode 15 или новее.
- iOS 15 или новее для сборок устройства и симулятора.
- Rust-цели `aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-apple-ios`, `aarch64-apple-ios-sim` и `x86_64-apple-ios`.

XCFramework содержит такие слайсы:

| Слайс | Платформы |
|---|---|
| `macos-arm64_x86_64` | macOS arm64 и x86_64 |
| `ios-arm64` | iOS устройство arm64 |
| `ios-arm64_x86_64-simulator` | iOS Simulator arm64 и x86_64 |

CI собирает полный XCFramework на macOS x86_64 и macOS arm64, запускает `swift test` на обеих платформах и собирает Swift-пакет под iOS устройство и iOS Simulator на arm64.
Каждый поставляемый слайс собирается и проверяется в CI.

## Сборка XCFramework и тесты

Из корня репозитория на macOS:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin \
  aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
bash apple/scripts/build-xcframework.sh
cd apple
swift test
```

`build-xcframework.sh` читает версию рабочего пространства из `Cargo.toml`, проверяет совпадение `include/mathwright.h` и `crates/mathwright-ffi/include/mathwright.h`, собирает `mathwright-ffi` как статическую библиотеку под пять целей, объединяет пары архитектур macOS и симулятора через `lipo`, копирует заголовок и `apple/Support/module.modulemap` и запускает `xcodebuild -create-xcframework`.
Результат лежит в `apple/Artifacts/MathwrightFFI.xcframework`. `swift test` запускает набор XCTest против слайса macOS со шрифтом `fonts/latinmodern-math.otf`.

Соберите слайсы iOS из каталога `apple/` через Xcode:

```sh
xcodebuild -scheme Mathwright \
  -destination 'generic/platform=iOS' \
  -derivedDataPath .build/ios-device build
xcodebuild -scheme Mathwright \
  -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath .build/ios-simulator build
```

Соберите распространяемый пакет командой:

```sh
bash apple/scripts/package.sh
```

Архив `dist/mathwright-apple-<version>.zip` содержит `Package.swift`, `Sources`, `Tests`, `Artifacts/MathwrightFFI.xcframework`, `fonts/latinmodern-math.otf`, лицензию шрифта, `LICENSE-MIT`, `LICENSE-APACHE`, `README.md` и `VERSION`.
Релизные архивы прикладывают `mathwright-apple-<version>.zip` к GitHub Releases.
Версия пакета синхронизируется с `Cargo.toml` рабочего пространства.

## Подключение пакета в приложении

Добавьте каталог пакета `apple/` или распакованный каталог `mathwright-apple-<version>/` как локальную зависимость Swift Package, затем подключите продукт `Mathwright` и импортируйте `Mathwright`.

### Настройка Xcode или SwiftPM

Распакуйте `dist/mathwright-apple-<version>.zip`.
В Xcode выберите **File > Add Package Dependencies > Add Local**, укажите распакованный каталог или `apple/` и добавьте продукт **Mathwright** в цель приложения.
Добавьте `fonts/latinmodern-math.otf` в Copy Bundle Resources цели приложения, чтобы `Bundle.main` загружал шрифт в рантайме.

Для потребителя `Package.swift` назовите локальный каталог пакета `Mathwright` и подключите продукт.

```swift
// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "MathDemo",
    platforms: [.macOS(.v12), .iOS(.v15)],
    dependencies: [
        .package(path: "../Mathwright"),
    ],
    targets: [
        .executableTarget(
            name: "MathDemo",
            dependencies: [
                .product(name: "Mathwright", package: "Mathwright"),
            ]
        ),
    ]
)
```

```swift
import Foundation
import Mathwright

let engine = try MathwrightEngine()
let font = try Data(contentsOf: URL(fileURLWithPath: "fonts/latinmodern-math.otf"))
let fontId = try engine.registerFont(name: "latinmodern", data: font)
try engine.setDefaultMathFont(fontId)

let svg = try engine.renderSvg(
    "\\frac{a+b}{c}",
    layout: .displayStyle,
    options: SvgOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
)
let image = try engine.renderRgba(
    "\\frac{a+b}{c}",
    layout: .displayStyle,
    options: RgbaOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
)
let cgImage = try image.makeCGImage()
let parsed = try engine.parse("\\frac{a+b}{c}", format: "tex")
let inspected = try engine.inspect("\\frac{a+b}{c}", format: "tex", display: true)
let measured = try engine.measure("\\frac{a+b}{c}", format: "tex", display: true)
let validated = try engine.validate("\\frac{a+b}{c}", format: "tex")
let commands = try engine.sceneToCommands("\\frac{a+b}{c}", layout: .displayStyle)
let capabilities = try engine.capabilities()
```

### Показать формулу в SwiftUI

`RgbaImage.makeCGImage()` возвращает `CGImage`, который SwiftUI показывает напрямую.

```swift
import CoreGraphics
import SwiftUI
import Mathwright

struct FormulaView: View {
    private let image: CGImage?

    init(tex: String) {
        image = Self.render(tex)
    }

    var body: some View {
        if let image {
            Image(decorative: image, scale: 1.0)
                .resizable()
                .scaledToFit()
        }
    }

    private static func render(_ tex: String) -> CGImage? {
        guard let fontURL = Bundle.main.url(forResource: "latinmodern-math", withExtension: "otf") else {
            return nil
        }
        do {
            let engine = try MathwrightEngine()
            let fontId = try engine.registerFont(name: "lm-math", url: fontURL)
            try engine.setDefaultMathFont(fontId)
            let image = try engine.renderRgba(
                tex,
                layout: .displayStyle,
                options: RgbaOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
            )
            return try image.makeCGImage()
        } catch {
            return nil
        }
    }
}
```

Используйте представление в SwiftUI как `FormulaView(tex: "\\frac{a+b}{c}")`.
`CGImage` сохраняет прямой alpha для прямых изображений и premultiplied alpha для premultiplied-изображений, и его можно обернуть в `UIImage` на iOS или `NSImage` на macOS.

## Шрифты, вёрстка и вспомогательные методы отрисовки

`registerFont(name:data:)` и `registerFont(name:url:)` копируют байты шрифта OpenType math в нативный движок, поэтому вызывающий код может освободить исходный `Data` или буфер файла после регистрации. `setDefaultMathFont(_:)` выбирает математический шрифт по возвращённому идентификатору `UInt32`. `setPreamble(_:)` компилирует и атомарно заменяет engine-scoped TeX-преамбулу, а пустая строка очищает её и встроенный NUL бросает `MathwrightError` с `.invalidArgument`. `RequestOptions` несёт request-scoped преамбулу, полное переопределение лимитов на время одного запроса и опциональные display `wrapWidth`/`wrapAlign` только для операций с вёрсткой.
`registerTextFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks` и `clearTextFontFallbacks` управляют цепочкой текстового fallback, а `fonts()` возвращает отчёт `fonts/1`.
Mathwright никогда не откатывается к системному шрифту для математических глифов.
Отсутствующий математический глиф завершается ошибкой `ErrorCode.missingGlyph`, а непокрытый кластер `\text{}` даёт предупреждение `text_missing_glyph` и `.notdef`.

`layout(_:options:)` возвращает принадлежащую вызывающему `MathwrightScene` с `metrics()`, `itemCount()`, `serialize(format:)`, `warningsJson()`, `warnings()`, `renderSvg(options:)`, `renderRgba(options:)` и `sceneToCommands(options:)`. `deserializeScene(_:)` читает postcard или JSON Scene через `mw_scene_deserialize`.
Удобные методы `renderSvg`, `renderRgba` и `sceneToCommands` верстают TeX и отрисовывают его одним вызовом, а `renderMathml` возвращает MathML с предупреждениями.
Не зависящие от формата `parse`, `validate`, `inspect` и `measure` по умолчанию используют `tex` и принимают `RequestOptions`. Фильтр инспекции передаётся через `inspectJson(..., filter: InspectOptions?)`.

## RGBA и вспомогательный метод CGImage

`RgbaImage` владеет построчными байтами прямого RGBA8 с четырьмя байтами на пиксель в порядке `R`, `G`, `B`, `A`.
Он записывает `width`, `height`, `rgba`, `bytesPerRow`, `pixelFormat == .straightRGBA8`, `colorSpace == .sRGB` и проверяет положительные размеры и точное число байтов.
Вспомогательный метод `makeCGImage()` живёт под `#if canImport(CoreGraphics)` и не импортирует UIKit.
Метод создаёт sRGB `CGImage` с `CGImageAlphaInfo.last` для прямых изображений и `CGImageAlphaInfo.premultipliedLast` для premultiplied-изображений.
Набор тестов рендерит `\textcolor{red}{x}` и проверяет, что красные пиксели остаются красными, что защищает от перепутанных каналов.

## Ошибки, лимиты и capabilities

Нативные ошибки превращаются в значения `MathwrightError`, прочитанные из структурированного нативного снимка ошибки: `status`, `code`, `stage`, spans, необязательные `format`, `path`, `details` и нативное сообщение.
Числовые значения `ErrorCode` совпадают с C ABI: неверный аргумент 1, разбор 2, неподдерживаемая конструкция 3, отсутствующий глиф 4, шрифт 5, лимит ресурсов 6, Scene 7, рендеринг 8, внутренняя ошибка 9, IR 10, фронтенд 11 и io 12. Общего кода отмены нет.
Пустые массивы байтов, пустые имена шрифтов, неположительные или неконечные значения `pxPerEm` и неверные размеры RGBA отклоняются с `invalidArgument` до нативного вызова.
Нативная проверка остаётся главной для синтаксиса, входных форматов, таблиц шрифтов и лимитов ресурсов.
Локальные данные span используют UTF-16 для входа `String` и UTF-8 байты для входа `Data`, а `byteSpan` всегда использует UTF-8 wire-байты.

```swift
let active = try engine.limits()
var tight = active
tight.maxInputBytes = 4
try engine.setLimits(tight)
try engine.clearCache()
```

`limits()` читает все 16 полей через `mw_engine_get_limits`, `setLimits(_:)` заменяет их и очищает кэш вёрстки, а `defaultLimits()`, `resetLimits()`, `setLimitsProfile(_:)` и `limitsForProfile(_:)` выставляют значения по умолчанию и именованные профили.
Каждое поле `Limits` буквально, включая ноль, поэтому нулевое поле отклоняет соответствующую работу, а не выбирает значение по умолчанию.
`capabilities()` декодирует документ [`capabilities/1`](../../reference/schemas/) в `Capabilities` со входами, выходами, активными лимитами, профилями лимитов, моделью потоков и флагом детерминизма.
`parse`, `validate`, `inspect` и `measure` декодируют нативный JSON в `ParseResult`, `ValidationReport`, `Inspection` и `Measurements`, а управляемые схемой части используют `JSONValue`.
`sceneToCommands` возвращает декодированный `DrawCommands` со snake_case полями `stroke_width`.

`MathwrightEngine` и `MathwrightScene` синхронизируют доступ к дескрипторам блокировкой, что соответствует модели потоков C ABI.
Scene владеет данными шрифта и может пережить движок, который её создал. `close()` освобождает нативный дескриптор, повторные вызовы `close()` безопасны, а `deinit` также закрывает дескриптор.
Публичные методы возвращают принадлежащие Swift значения и никогда не отдают указатели на нативные буферы.
Методы после `close()` бросают `MathwrightError` с `invalidArgument`.

## Тесты и CI

Набор XCTest покрывает версию и capabilities, регистрацию шрифта из `Data` и по URL, вёрстку, метрики и сериализацию Scene, parse/inspect/measure/validate, SVG, RGBA и команды Canvas, лимиты, очистку кэша, некорректный UTF-8, неподдерживаемые команды, ошибки разбора, отсутствующие глифы, повторное закрытие, закрытые дескрипторы, несколько движков, детерминизм, порядок каналов RGBA и вспомогательный метод `CGImage`.
Тесты не делают внешних сетевых запросов. `tools/check_swift_surface.py` держит коды ошибок Swift, вызовы C ABI, module map и `Package.swift` в соответствии с `include/mathwright.h`.

Хост предоставляет SVG, RGBA, команды Canvas, Scene, MathML и format-aware операции layout, parse, inspect, measure и validate.
Библиотека статически слинкована через XCFramework, поэтому отсутствующий слайс падает при разрешении пакета или линковке и никогда не сообщается как ошибка разбора.

См. [Справочник по C API](../../reference/c-api/) и [Платформенные адаптеры](../../explanation/platform-adapters/) для общего контракта.
