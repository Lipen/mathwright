---
title: "Embed Mathwright on Apple platforms"
description: "Use the Mathwright Swift package for macOS and iOS with a thin wrapper over the C ABI and a packaged XCFramework."
---

The Apple host is a thin Swift package for macOS 12+ and iOS 15+ over the Mathwright C ABI.
It does not implement parsing, layout or rendering in Swift.
The package combines a binary XCFramework target `CMathwrightFFI` with a Swift wrapper target `Mathwright`.
See [native hosts versus the web renderer](../../explanation/platform-adapters/) for the mobile mockups and native embedding boundary.

## Requirements and supported slices

- macOS 12 or newer with Swift 5.9 and Xcode 15 or newer.
- iOS 15 or newer for device and simulator builds.
- Rust targets `aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-apple-ios`, `aarch64-apple-ios-sim` and `x86_64-apple-ios`.

The XCFramework ships these slices:

| Slice | Platforms |
|---|---|
| `macos-arm64_x86_64` | macOS arm64 and x86_64 |
| `ios-arm64` | iOS device arm64 |
| `ios-arm64_x86_64-simulator` | iOS Simulator arm64 and x86_64 |

CI builds the full XCFramework on macOS x86_64 and macOS arm64, runs `swift test` on both, and builds the Swift package for iOS device and iOS Simulator on arm64. tvOS, watchOS, visionOS and Mac Catalyst are not supported.
A slice that is not built and checked in CI is not advertised as supported.

## Build the XCFramework and test

From the repository root on macOS:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
bash apple/scripts/build-xcframework.sh
cd apple
swift test
```

`build-xcframework.sh` reads the workspace version from `Cargo.toml`, checks that `include/mathwright.h` and `crates/mathwright-ffi/include/mathwright.h` match, builds `mathwright-ffi` as a static library for the five targets, combines macOS and Simulator architecture pairs with `lipo`, copies the header and `apple/Support/module.modulemap`, and runs `xcodebuild -create-xcframework`.
The output is `apple/Artifacts/MathwrightFFI.xcframework`. `swift test` runs the XCTest suite against the macOS slice with `fonts/latinmodern-math.otf`.

Build the iOS package slices from `apple/` with Xcode:

```sh
xcodebuild -scheme Mathwright -destination 'generic/platform=iOS' -derivedDataPath .build/ios-device build
xcodebuild -scheme Mathwright -destination 'generic/platform=iOS Simulator' -derivedDataPath .build/ios-simulator build
```

Stage the distributable package with:

```sh
bash apple/scripts/package.sh
```

The archive `dist/mathwright-apple-<version>.zip` contains `Package.swift`, `Sources`, `Tests`, `Artifacts/MathwrightFFI.xcframework`, `fonts/latinmodern-math.otf`, the font license, `LICENSE-MIT`, `LICENSE-APACHE`, `README.md` and `VERSION`.
The package version stays synchronized with the workspace `Cargo.toml`.
The first slice is a local and CI artifact and is not published to the Swift Package Index, CocoaPods or another registry.

## Add the package to an app

Add the package directory `apple/` or the extracted `mathwright-apple-<version>/` directory as a local Swift package dependency, then depend on the `Mathwright` product and import `Mathwright`.

### Xcode or SwiftPM setup

Extract `dist/mathwright-apple-<version>.zip`.
In Xcode choose **File > Add Package Dependencies > Add Local**, select the extracted directory or `apple/`, and add the **Mathwright** product to the app target.
Add `fonts/latinmodern-math.otf` to the app target's Copy Bundle Resources so `Bundle.main` can load it at runtime.

For a `Package.swift` consumer, name the local package directory `Mathwright` and depend on the product.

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

### Show a rendered formula in SwiftUI

`RgbaImage.makeCGImage()` returns a `CGImage` that SwiftUI can display directly.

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

Use the view from SwiftUI as `FormulaView(tex: "\\frac{a+b}{c}")`.
The `CGImage` uses straight alpha and can also be wrapped in `UIImage` on iOS or `NSImage` on macOS.

## Fonts, layout and render helpers

`registerFont(name:data:)` and `registerFont(name:url:)` copy OpenType math font bytes into the native engine, so the caller may free the source `Data` or file buffer after registration. `setDefaultMathFont(_:)` selects the math font by the returned `UInt32` id. `setPreamble(_:)` compiles and atomically replaces the active TeX preamble, while an empty string clears it and embedded NUL bytes throw `MathwrightError` with `.invalidArgument`.
Mathwright never falls back to a system font for math glyphs.
A missing glyph fails with `ErrorCode.missingGlyph`.

`layout(_:options:)` returns an owned `MathwrightScene` with `metrics()`, `itemCount()`, `serialize(format:)`, `renderSvg(options:)`, `renderRgba(options:)` and `sceneToCommands(options:)`. `deserializeScene(_:)` reads a postcard or JSON Scene through `mw_scene_deserialize`.
Convenience methods `renderSvg`, `renderRgba` and `sceneToCommands` lay out TeX and render it in one call.
The format-neutral `parse`, `validate`, `inspect` and `measure` methods accept `tex`, `typst-math`, `mathml`, `unicodemath`, `omml`, `ast-json` or a nil format for auto-detection. `inspect` and `measure` accept a `display` flag.

## RGBA and CGImage helper

`RgbaImage` owns row-major straight RGBA8 bytes with four bytes per pixel in `R`, `G`, `B`, `A` order.
It records `width`, `height`, `rgba`, `bytesPerRow`, `pixelFormat == .straightRGBA8`, `colorSpace == .sRGB` and validates positive dimensions and the exact byte count.
The `makeCGImage()` helper lives behind `#if canImport(CoreGraphics)` and does not import UIKit.
It creates a straight-alpha sRGB `CGImage` with `CGImageAlphaInfo.last` from the owned bytes.
The test suite renders `\textcolor{red}{x}` and checks that red pixels stay red, which guards against channel swaps.

## Errors, limits and capabilities

Native failures map to `MathwrightError` values read from the structured native error snapshot: `code`, `kind`, `diagnosticCode`, `stage`, optional `format`, `offset`, `path`, `detailsJson`, and the native message.
The numeric `ErrorCode` values match the C ABI: invalid argument 1, parse 2, unsupported 3, missing glyph 4, font 5, resource limit 6, Scene 7, render 8, internal 9, IR 10, frontend 11, cancelled 12 and io 13.
Empty byte inputs, empty font names, non-positive or non-finite `pxPerEm` values and invalid RGBA dimensions are rejected with `invalidArgument` before the native call.
Native validation remains authoritative for syntax, input formats, font tables and resource limits.
Offsets and stages come from the native snapshot, not from parsing the message text.

```swift
let active = try engine.limits()
var tight = active
tight.maxInputBytes = 4
try engine.setLimits(tight)
try engine.clearCache()
```

`limits()` reads all 16 fields through `mw_engine_get_limits`, and `setLimits(_:)` replaces them through `mw_engine_set_limits` and clears the layout cache.
Every `Limits` field is a literal limit including zero, so a zero field rejects matching work instead of selecting a default.
This differs from `EngineOptions.maxCacheEntries`, where zero keeps the default cache size. `capabilities()` decodes the [`capabilities/1`](../../reference/schemas/) document into `Capabilities` with inputs, outputs, active limits, thread model and explicit deviations.
`parse`, `validate`, `inspect` and `measure` decode native JSON into `ParseResult`, `ValidationReport`, `Inspection` and `Measurements`, while schema-driven payloads use `JSONValue`.
`sceneToCommands` returns decoded `DrawCommands` with `strokeWidth` fields.

`MathwrightEngine` and `MathwrightScene` synchronize handle access with a lock, matching the C ABI thread model.
A Scene owns its font data and can outlive the engine that created it. `close()` releases the native handle, repeated `close()` calls are safe, and `deinit` also closes the handle.
Public methods return owned Swift values and never expose pointers to native buffers.
Methods called after `close()` throw `MathwrightError` with `invalidArgument`.

## Tests, CI and limitations

The XCTest suite covers version and capabilities, font registration from `Data` and a URL, layout, Scene metrics and serialization, parse/inspect/measure/validate, SVG, RGBA and Canvas commands, limits, cache clearing, invalid UTF-8, unsupported commands, parse errors, missing glyphs, repeated close, closed handles, multiple engines, determinism, RGBA channel order and the `CGImage` helper.
Tests make no external network requests. `tools/check_swift_surface.py` keeps Swift error codes, C ABI calls, the module map and `Package.swift` aligned with `include/mathwright.h`.

The C ABI exports SVG, RGBA, Canvas commands and format-neutral JSON parse, inspect, measure and validate operations.
PDF and PNG rendering are not part of this first Apple host slice because the C ABI does not export them.
The library is statically linked through the XCFramework, so a missing slice fails during package resolution or linking and is never reported as a parse error.

See [C API reference](../../reference/c-api/) and [platform adapters](../../explanation/platform-adapters/) for the shared contract.
