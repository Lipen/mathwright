# Mathwright Apple host

Thin Swift package for macOS 12+ and iOS 15+ over the Mathwright C ABI.

The package combines a binary XCFramework target `CMathwrightFFI` with a Swift wrapper target `Mathwright`.
The Swift wrapper owns native engine and Scene handles, validates empty arguments and invalid sizes before native calls, and converts `mw_status` values into `MathwrightError` without losing shared numeric codes.
The C header and module map are taken from the workspace `include/mathwright.h` and `crates/mathwright-ffi/include/mathwright.h`.
The package version is synchronized with the workspace `Cargo.toml` by the XCFramework and packaging scripts.

## Requirements and slices

- macOS 12 or newer, Swift 5.9 and Xcode 15 or newer.
- iOS 15 or newer for device and simulator builds.
- Rust targets `aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-apple-ios`, `aarch64-apple-ios-sim` and `x86_64-apple-ios`.

The XCFramework contains these slices:

| Slice | Platforms |
|---|---|
| `macos-arm64_x86_64` | macOS arm64 and x86_64 |
| `ios-arm64` | iOS device arm64 |
| `ios-arm64_x86_64-simulator` | iOS Simulator arm64 and x86_64 |

tvOS, watchOS, visionOS and Mac Catalyst are not supported by this package.

## Build and test

From the repository root on macOS:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
bash apple/scripts/build-xcframework.sh
cd apple
swift test
```

`build-xcframework.sh` builds `mathwright-ffi` as a static library for each target, combines macOS and Simulator arch pairs with `lipo`, copies `mathwright.h` and `Support/module.modulemap`, and runs `xcodebuild -create-xcframework`.
The output is `apple/Artifacts/MathwrightFFI.xcframework`. `swift test` runs the XCTest smoke suite against the macOS slice.

Build the iOS slices from the same directory with Xcode:

```sh
xcodebuild -scheme Mathwright -destination 'generic/platform=iOS' -derivedDataPath .build/ios-device build
xcodebuild -scheme Mathwright -destination 'generic/platform=iOS Simulator' -derivedDataPath .build/ios-simulator build
```

Create the distributable package zip with:

```sh
bash apple/scripts/package.sh
```

The archive `dist/mathwright-apple-<version>.zip` contains `Package.swift`, `Sources`, `Tests`, `Artifacts/MathwrightFFI.xcframework`, `fonts/latinmodern-math.otf`, the font license, `LICENSE-MIT`, `LICENSE-APACHE`, `README.md` and `VERSION`.
The artifact is local and CI-built.
It is not published to the Swift Package Index or another registry.

## Use from an app

Extract `dist/mathwright-apple-<version>.zip`.
In Xcode choose **File > Add Package Dependencies > Add Local**, select the extracted directory or `apple/`, add the `Mathwright` product to the app target and add `fonts/latinmodern-math.otf` to Copy Bundle Resources.
For a `Package.swift` consumer, put the package in a directory named `Mathwright` and add:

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

Import `Mathwright` and render from Swift.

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
print(parsed.format, validated.valid, measured.width, commands.items.count, capabilities.host)
```

`registerFont` copies font bytes into the native engine, so the source `Data` can be released after the call.
There is no system font fallback for math glyphs, and a missing glyph returns `ErrorCode.missingGlyph`.
`RgbaImage` stores straight RGBA8 bytes row-major with four bytes per pixel in `R`, `G`, `B`, `A` order and records `RgbaPixelFormat.straightRGBA8` and `RgbaColorSpace.sRGB`. `makeCGImage()` uses CoreGraphics only and does not require UIKit.
The image uses straight alpha via `CGImageAlphaInfo.last`.

Show the returned image directly in SwiftUI with `Image(decorative: cgImage, scale: 1.0)`.
The full SwiftUI view example and Xcode resource steps are in the [Apple host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/).

## Errors, limits, capabilities and threading

`MathwrightError` carries `code`, `kind`, `diagnosticCode`, `stage`, optional `format`, `offset`, `path` and `detailsJson`, and the native message read from the structured C ABI error snapshot.
Shared numeric codes match the C ABI: invalid argument 1, parse 2, unsupported 3, missing glyph 4, font 5, resource limit 6, Scene 7, render 8, internal 9, IR 10, frontend 11, cancelled 12 and io 13.
Empty byte inputs, empty font names, non-positive or non-finite `pxPerEm` values and invalid RGBA dimensions are rejected with `invalidArgument` before the native call.
Native validation remains authoritative for syntax, formats, fonts and resource limits.

`parse`, `inspect`, `measure` and `validate` return decoded Swift structs, and `sceneToCommands` returns `DrawCommands`.
Schema-driven payloads such as IR expression nodes and model blocks decode into the `JSONValue` enum.
`engine.limits()` reads the full 16-field `mw_limits_t` snapshot through `mw_engine_get_limits`, and `engine.setLimits(_:)` replaces it through `mw_engine_set_limits` and clears the layout cache.
`engine.setPreamble(_:)` compiles and atomically replaces or clears the active TeX preamble, and an invalid preamble keeps the previous state.
`registerTextFont(name:data:)`, `layoutInput(_:format:options:)`, `renderMathml`, `takeWarningsJson()`, `defaultLimits()` and `resetLimits()` mirror the new C ABI operations.
Every `Limits` field is a literal limit including zero, unlike `EngineOptions.maxCacheEntries` where zero keeps the default. `engine.clearCache()` calls `mw_engine_clear_cache`. `capabilities()` returns the raw `capabilities/1` JSON document from the `c-abi` host with inputs, outputs, active limits, thread model and deviations.

`MathwrightEngine` and `MathwrightScene` are `@unchecked Sendable` and synchronize handle access with a lock, matching the C ABI thread model.
A `MathwrightScene` owns its immutable handle and font data and can outlive the engine that created it.
Methods after `close()` throw `MathwrightError` with `invalidArgument`, and repeated `close()` calls are safe. `deinit` also releases native handles.

## Tests and CI

The XCTest suite in `Tests/MathwrightTests` covers version and capabilities, font registration from `Data` and a URL, layout and scene lifecycle, Scene metrics and serialization, parse/inspect/measure/validate, SVG, RGBA and Canvas commands, limits, cache clearing, invalid UTF-8, unsupported commands, parse errors, missing glyphs, repeated close and closed-engine errors, multiple engines, determinism, RGBA channel order and the `CGImage` helper.
CI builds and tests on macOS x86_64 and arm64 and builds the package for iOS device and iOS Simulator. `tools/check_swift_surface.py` keeps the Swift error codes, C ABI calls, module map and package manifest aligned with `include/mathwright.h`.
Tests make no external network requests.

## Limitations

The C ABI exposes SVG, RGBA, Canvas commands and format-neutral JSON parse, inspect, measure and validate operations.
PDF and PNG rendering are not part of this first Apple host slice because the C ABI does not export them.
The library is statically linked through the XCFramework, so a missing slice fails at package resolution or link time instead of surfacing as a parse error.
There is no SwiftUI application or editor in this package.

See the [Apple host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/) for the full API, build and CI reference.
