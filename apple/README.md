# Mathwright Apple host

Thin Swift package for macOS 12+ and iOS 15+ over the Mathwright C ABI.

The package combines a binary XCFramework target `CMathwrightFFI` with the Swift wrapper target `Mathwright`.
The Swift wrapper owns native engine and Scene handles, validates empty arguments and invalid sizes before native calls, and maps `mw_status` values into `MathwrightError` with the shared numeric codes.
The C header and module map come from `include/mathwright.h` and `crates/mathwright-ffi/include/mathwright.h`.

[Apple host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/)

## Requirements and slices

- macOS 12 or newer, Swift 5.9 and Xcode 15 or newer.
- iOS 15 or newer for device and Simulator builds.
- Rust targets `aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-apple-ios`, `aarch64-apple-ios-sim` and `x86_64-apple-ios`.

| XCFramework slice | Platforms |
|---|---|
| `macos-arm64_x86_64` | macOS arm64 and x86_64 |
| `ios-arm64` | iOS device arm64 |
| `ios-arm64_x86_64-simulator` | iOS Simulator arm64 and x86_64 |

## Build and package

From the repository root on macOS:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
bash apple/scripts/build-xcframework.sh
cd apple
swift test
```

`build-xcframework.sh` builds `mathwright-ffi` as a static library for each target, combines macOS and Simulator arch pairs with `lipo`, copies the header and module map, and creates `apple/Artifacts/MathwrightFFI.xcframework`.

Build the iOS slices in Xcode:

```sh
cd apple
xcodebuild -scheme Mathwright -destination 'generic/platform=iOS' -derivedDataPath .build/ios-device build
xcodebuild -scheme Mathwright -destination 'generic/platform=iOS Simulator' -derivedDataPath .build/ios-simulator build
```

Create the package archive:

```sh
bash apple/scripts/package.sh
```

The archive `dist/mathwright-apple-<version>.zip` contains `Package.swift`, `Sources`, `Tests`, the XCFramework, the bundled Latin Modern Math font, licenses, `README.md` and `VERSION`.

## Use from an app

Extract the archive and add the package locally in Xcode with **File > Add Package Dependencies > Add Local**, then add the `Mathwright` product and `fonts/latinmodern-math.otf` to Copy Bundle Resources.
For a `Package.swift` consumer, place the package in a directory named `Mathwright` and add:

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

## Usage

```swift
import Foundation
import Mathwright

let engine = try MathwrightEngine()
let font = try Data(contentsOf: URL(fileURLWithPath: "fonts/latinmodern-math.otf"))
let fontId = try engine.registerFont(name: "latinmodern", data: font)
try engine.setDefaultMathFont(fontId)

let textId = try engine.registerTextFont(name: "latinmodern-text", data: font)
try engine.setDefaultTextFont(textId)

let request = RequestOptions(
    format: "tex",
    display: true,
    preamble: "\\newcommand{\\R}{\\mathbb{R}}",
    limits: try MathwrightEngine.limits(for: .untrusted)
)
let scene = try engine.layout("\\frac{a+b}{c}", options: .displayStyle)
let svg = try scene.renderSvg(
    options: SvgOptions(pxPerEm: 32.0, colorMode: .currentColor)
)
let image = try scene.renderRgba(
    options: RgbaOptions(pxPerEm: 32.0, widthPx: 160, heightPx: 96)
)
let cgImage = try image.makeCGImage()
let validated = try engine.validate("\\R", options: request)
let inspected = try engine.inspect("\\frac{a+b}{c}", options: request)
let measured = try engine.measure("\\frac{a+b}{c}", options: request)
let mathml = try engine.renderMathml("\\frac{a+b}{c}", options: request)
let commands = try scene.sceneToCommands(options: DrawOptions(units: .em, paint: .theme))
let capabilities = try engine.capabilities()
print(validated.valid, measured.width, mathml.warnings.count, commands.items.count, capabilities.host)
```

Show the returned image in SwiftUI with `Image(decorative: cgImage, scale: 1.0)`.

## API overview

| Area | Surface |
|---|---|
| Engine | `MathwrightEngine`, `MathwrightScene`, font registration and fallback chains, `fonts()`, `setPreamble`, limits and profiles, `capabilities()` |
| Inputs | `parse`, `validate`, `inspect`, `inspectJson`, `measure`, `sourceRegions` with `format` defaulting to TeX and explicit `"auto"` detection |
| Rendering | `renderSvg`, `renderRgba`, `renderMathml`, `sceneToCommands`, `makeCGImage()` |
| Types and options | Typed result structs including `SourceRegionsResult`, `JSONValue` for schema-driven payloads, `SvgOptions`, `RgbaOptions`, `DrawOptions`, `RequestOptions`, `InspectOptions` |

- `registerFont` and `registerTextFont` copy font bytes into the native engine, so the source `Data` can be released after the call.
- Math glyphs have no system fallback and a missing math glyph returns `ErrorCode.missingGlyph`.
- `\text{}` uses the ordered text fallback chain from `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks` and `clearTextFontFallbacks`.
- `RgbaImage` stores row-major RGBA bytes in `R`, `G`, `B`, `A` order and records `pixelFormat`, `colorSpace` and `premultiplied`.
- `MathwrightEngine` and `MathwrightScene` are `@unchecked Sendable` and synchronize handle access with a lock.
- A Scene owns its immutable handle and font data and can outlive the engine that created it.
- Methods after `close()` throw `MathwrightError` with `invalidArgument`, repeated `close()` calls are safe, and `deinit` releases native handles.

- `MathwrightError` carries `status`, `code`, `kind`, `message`, `stage`, optional `format` and `path`, local `span`, `byteSpan`, `line`, `column`, `detailsJson` and decoded `details`.
- `span` uses local units: UTF-16 code units for Swift `String` input or UTF-8 bytes for `Data` input, while `byteSpan` mirrors the wire UTF-8 span.
- Empty byte inputs, empty font names, NUL characters in format or preamble strings, non-positive or non-finite `pxPerEm` values and invalid RGBA dimensions are rejected with `invalidArgument` before the native call.
- Native validation remains authoritative for syntax, formats, fonts and resource limits.
- `MathmlResult` returns markup and parsed `Diagnostic` values; Scenes expose warnings through `warnings()` and `warningsJson()`.

- `engine.limits()` reads the 16-field snapshot, `setLimits(_:)` replaces it and clears the layout cache, and `defaultLimits()` and `resetLimits()` expose defaults.
- `limits(for:)` and `setLimitsProfile(_:)` select the `default` and `untrusted` profiles.
- `RequestOptions` carries request-scoped format, display, wrapWidth, wrapAlign, preamble and complete limits overrides without mutating the engine; wrap fields apply only to layout-producing operations.
- For host-controlled placeholders, compose `measure` or `MathwrightScene.metrics()` with `sceneToCommands` using `DrawOptions(units: .em, paint: .theme)`. See [compose formulas in paragraphs](https://lipen.github.io/mathwright/docs/how-to/compose-formulas-in-paragraphs/).
- `engine.capabilities()` decodes `capabilities/1` with schemas, inputs, outputs, limits profiles, active limits, thread model and determinism.
- Compare `engine.version()` with `capabilities.engineVersion` when validating a native library.

The XCTest suite covers version, capabilities, fonts, layout and Scene lifecycle, serialization, warnings, parse, inspect, measure, validate, request options, limits and every renderer.
`tools/check_swift_surface.py` keeps error codes, C ABI calls, module map and manifest aligned with `include/mathwright.h`.
CI builds and tests macOS x86_64 and arm64 plus the iOS device and Simulator builds, with no external network requests in tests.

See the [Apple host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/) for the full API, build and CI reference.
