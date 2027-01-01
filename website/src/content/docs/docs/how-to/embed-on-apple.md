---
title: "Embed Mathwright on Apple platforms"
description: "Use the Mathwright Swift package for macOS and iOS with a thin wrapper over the C ABI and a packaged XCFramework."
---

The Apple host is a thin Swift package for macOS 12+ and iOS 15+ over the Mathwright C ABI.
It delegates parsing, layout and rendering to the C ABI.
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

CI builds the full XCFramework on macOS x86_64 and macOS arm64, runs `swift test` on both, and builds the Swift package for iOS device and iOS Simulator on arm64.
Every shipped slice is built and checked in CI.

## Build the XCFramework and test

From the repository root on macOS:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin \
  aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
bash apple/scripts/build-xcframework.sh
cd apple
swift test
```

`build-xcframework.sh` reads the workspace version from `Cargo.toml`, checks that `include/mathwright.h` and `crates/mathwright-ffi/include/mathwright.h` match, builds `mathwright-ffi` as a static library for the five targets, combines macOS and Simulator architecture pairs with `lipo`, copies the header and `apple/Support/module.modulemap`, and runs `xcodebuild -create-xcframework`.
The output is `apple/Artifacts/MathwrightFFI.xcframework`. `swift test` runs the XCTest suite against the macOS slice with `fonts/latinmodern-math.otf`.

Build the iOS package slices from `apple/` with Xcode:

```sh
xcodebuild -scheme Mathwright \
  -destination 'generic/platform=iOS' \
  -derivedDataPath .build/ios-device build
xcodebuild -scheme Mathwright \
  -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath .build/ios-simulator build
```

Stage the distributable package with:

```sh
bash apple/scripts/package.sh
```

The archive `dist/mathwright-apple-<version>.zip` contains `Package.swift`, `Sources`, `Tests`, `Artifacts/MathwrightFFI.xcframework`, `fonts/latinmodern-math.otf`, the font license, `LICENSE-MIT`, `LICENSE-APACHE`, `README.md` and `VERSION`.
Release archives attach `mathwright-apple-<version>.zip` to GitHub Releases.
The package version stays synchronized with the workspace `Cargo.toml`.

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
The `CGImage` keeps straight alpha for straight images and premultiplied alpha for premultiplied images, and can be wrapped in `UIImage` on iOS or `NSImage` on macOS.

## Fonts, layout and render helpers

`registerFont(name:data:)` and `registerFont(name:url:)` copy OpenType math font bytes into the native engine, so the caller may free the source `Data` or file buffer after registration. `setDefaultMathFont(_:)` selects the math font by the returned `UInt32` id. `setPreamble(_:)` compiles and atomically replaces the engine-scoped TeX preamble, while an empty string clears it and embedded NUL bytes throw `MathwrightError` with `.invalidArgument`. `RequestOptions` carries a request-scoped preamble, a complete request-scoped limits override and opt-in display `wrapWidth`/`wrapAlign` for layout-producing calls only.
`registerTextFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks` and `clearTextFontFallbacks` manage the text fallback chain, and `fonts()` returns the `fonts/1` report.
Mathwright never falls back to a system font for math glyphs.
A missing math glyph fails with `ErrorCode.missingGlyph`, while an uncovered `\text{}` cluster produces a `text_missing_glyph` warning and `.notdef`.

`layout(_:options:)` returns an owned `MathwrightScene` with `metrics()`, `itemCount()`, `serialize(format:)`, `warningsJson()`, `warnings()`, `renderSvg(options:)`, `renderRgba(options:)` and `sceneToCommands(options:)`. `deserializeScene(_:)` reads a postcard or JSON Scene through `mw_scene_deserialize`.
Convenience methods `renderSvg`, `renderRgba` and `sceneToCommands` lay out TeX and render it in one call, and `renderMathml` returns MathML with warnings.
The format-neutral `parse`, `validate`, `inspect` and `measure` methods default to `tex` and accept `RequestOptions`. `inspectJson(..., filter: InspectOptions?)` supplies the inspection filter.

## RGBA and CGImage helper

`RgbaImage` owns row-major straight RGBA8 bytes with four bytes per pixel in `R`, `G`, `B`, `A` order.
It records `width`, `height`, `rgba`, `bytesPerRow`, `pixelFormat == .straightRGBA8`, `colorSpace == .sRGB` and validates positive dimensions and the exact byte count.
The `makeCGImage()` helper lives behind `#if canImport(CoreGraphics)` and does not import UIKit.
It creates an sRGB `CGImage` with `CGImageAlphaInfo.last` for straight images and `CGImageAlphaInfo.premultipliedLast` for premultiplied images.
The test suite renders `\textcolor{red}{x}` and checks that red pixels stay red, which guards against channel swaps.

## Errors, limits and capabilities

Native failures map to `MathwrightError` values read from the structured native error snapshot: `status`, `code`, `stage`, spans, optional `format`, `path`, `details` and the native message.
The numeric `ErrorCode` values match the C ABI: invalid argument 1, parse 2, unsupported 3, missing glyph 4, font 5, resource limit 6, Scene 7, render 8, internal 9, IR 10, frontend 11 and io 12. There is no shared cancelled code.
Empty byte inputs, empty font names, non-positive or non-finite `pxPerEm` values and invalid RGBA dimensions are rejected with `invalidArgument` before the native call.
Native validation remains authoritative for syntax, input formats, font tables and resource limits.
Local span data uses UTF-16 for `String` input and UTF-8 bytes for `Data` input, while `byteSpan` always uses UTF-8 wire bytes.

```swift
let active = try engine.limits()
var tight = active
tight.maxInputBytes = 4
try engine.setLimits(tight)
try engine.clearCache()
```

`limits()` reads all 16 fields through `mw_engine_get_limits`, `setLimits(_:)` replaces them and clears the layout cache, and `defaultLimits()`, `resetLimits()`, `setLimitsProfile(_:)` and `limitsForProfile(_:)` expose defaults and named profiles.
Every `Limits` field is a literal limit including zero, so a zero field rejects matching work instead of selecting a default.
`capabilities()` decodes the [`capabilities/1`](../../reference/schemas/) document into `Capabilities` with inputs, outputs, active limits, limits profiles, thread model and the determinism flag.
`parse`, `validate`, `inspect` and `measure` decode native JSON into `ParseResult`, `ValidationReport`, `Inspection` and `Measurements`, while schema-driven payloads use `JSONValue`.
`sceneToCommands` returns decoded `DrawCommands` with snake_case `stroke_width` fields.

`MathwrightEngine` and `MathwrightScene` synchronize handle access with a lock, matching the C ABI thread model.
A Scene owns its font data and can outlive the engine that created it. `close()` releases the native handle, repeated `close()` calls are safe, and `deinit` also closes the handle.
Public methods return owned Swift values and never expose pointers to native buffers.
Methods called after `close()` throw `MathwrightError` with `invalidArgument`.

## Tests and CI

The XCTest suite covers version and capabilities, font registration from `Data` and a URL, layout, Scene metrics and serialization, parse/inspect/measure/validate, SVG, RGBA and Canvas commands, limits, cache clearing, invalid UTF-8, unsupported commands, parse errors, missing glyphs, repeated close, closed handles, multiple engines, determinism, RGBA channel order and the `CGImage` helper.
Tests make no external network requests. `tools/check_swift_surface.py` keeps Swift error codes, C ABI calls, the module map and `Package.swift` aligned with `include/mathwright.h`.

The host exposes SVG, RGBA, Canvas commands, Scene, MathML and format-aware layout, parse, inspect, measure and validate operations.
The library is statically linked through the XCFramework, so a missing slice fails during package resolution or linking and is never reported as a parse error.

See [C API reference](../../reference/c-api/) and [platform adapters](../../explanation/platform-adapters/) for the shared contract.
