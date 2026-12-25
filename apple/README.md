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

The XCFramework ships the slices listed above, and CI builds and checks each one.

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
let perRequest = try engine.validate("\\R", options: request)
let inspected = try engine.inspect("\\frac{a+b}{c}", options: request)
let filteredJson = try engine.inspectJson(
    "\\frac{a+b}{c}",
    filter: InspectOptions(sections: ["document"], limit: 1)
)
let measured = try engine.measure("\\frac{a+b}{c}", options: request)
let mathml = try engine.renderMathml("\\frac{a+b}{c}", options: request)
let commands = try scene.sceneToCommands(options: DrawOptions(units: .em, paint: .theme))
let trace = try scene.trace()
let hit = try scene.hitTest(x: 1.0, y: 0.5)
let capabilities = try engine.capabilities()
print(perRequest.valid, measured.width, mathml.warnings.count, commands.items.count, trace.blocks.count, hit.block ?? 0, capabilities.host)
```

`registerFont` and `registerTextFont` copy font bytes into the native engine, so the source `Data` can be released after the call.
There is no system font fallback for math glyphs, and a missing math glyph returns `ErrorCode.missingGlyph`.
`\text{}` uses the ordered text fallback chain configured with `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks` and `clearTextFontFallbacks`; `engine.fonts()` returns the typed `fonts/1` report with roles, fallback positions and fingerprints.
`RgbaImage` stores row-major RGBA bytes with four bytes per pixel in `R`, `G`, `B`, `A` order and records `pixelFormat`, `colorSpace` and `premultiplied`. `makeCGImage()` uses CoreGraphics only and does not require UIKit.

Show the returned image directly in SwiftUI with `Image(decorative: cgImage, scale: 1.0)`.
The full SwiftUI view example and Xcode resource steps are in the [Apple host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/).

## Errors, limits, capabilities and threading

`MathwrightEngine` and `MathwrightScene` are `@unchecked Sendable` and synchronize handle access with a lock, matching the C ABI thread model.
One engine handle serializes calls with an internal mutex; independent engines run in parallel.
A `MathwrightScene` owns its immutable handle and font data and can outlive the engine that created it.
Methods after `close()` throw `MathwrightError` with `invalidArgument`, and repeated `close()` calls are safe. `deinit` also releases native handles.

`MathwrightError` carries `code`, `kind`, `diagnosticCode`, `stage`, optional `format`, `path`, `detailsJson`, `line`, `column`, `command`, `limitName`, `limit`, `actual`, glyph fields and `context`.
Shared numeric codes match the C ABI: invalid argument 1, parse 2, unsupported 3, missing glyph 4, font 5, resource limit 6, Scene 7, render 8, internal 9, IR 10, frontend 11 and io 12.
Cancellation is a host policy and is not part of the shared status list.

Source locations are reported in two coordinate systems. `span` and `offset` use local units: UTF-16 code units when the input came from a Swift `String`, or UTF-8 bytes when the input came from `Data`. `byteSpan` always mirrors the wire UTF-8 byte span from the C ABI.
Empty byte inputs, empty font names, NUL characters in format or preamble strings, non-positive or non-finite `pxPerEm` values and invalid RGBA dimensions are rejected with `invalidArgument` before the native call.
Native validation remains authoritative for syntax, formats, fonts and resource limits.

Format defaults to canonical TeX in every `String` and `Data` overload; pass `format: "auto"` explicitly to request detection.
`RequestOptions` carries request-scoped `format`, `display`, `preamble` and complete `limits` overrides without changing engine state or clearing its cache.
`LayoutOptions` remains available as a convenience for `layout(_:options:)`, `layoutInput(_:format:options:)` and the render helpers.
`MathmlResult` returns MathML markup together with parsed `Diagnostic` warnings; laid-out scenes expose the same warnings through `scene.warnings()` and `scene.warningsJson()`.
`scene.trace()` reads `trace/1` in scene `em` coordinates with y pointing up, `scene.hitTest(x:y:)` returns the deepest block and source span, and `scene.selectionRects(span:)` returns highlight rectangles for a UTF-8 source byte span.

`engine.limits()` reads the full 16-field `mw_limits_t` snapshot, `setLimits(_:)` replaces it and clears the layout cache, `defaultLimits()` and `resetLimits()` expose defaults, and `limits(for:)`/`setLimitsProfile(_:)` select the `default`, `untrusted` and `editor` profiles.
Every `Limits` field is a literal limit including zero.
`engine.setPreamble(_:)` compiles and atomically replaces or clears the active TeX preamble, and an invalid preamble keeps the previous state.
`engine.capabilities()` decodes `capabilities/1` with public schemas, internal versions, operations, features, limits profiles, active limits, thread model and deviations; `engine.version()` and `capabilities.engineVersion` should match before relying on the 0.6.0 ABI, because `MW_ABI_VERSION` remains `1`.

`parse`, `inspect`, `measure` and `validate` return decoded Swift structs, `inspectJson(...)` returns raw JSON optionally filtered by sections, depth, limit and offset, and `sceneToCommands` returns snake_case `draw-commands/1` with `px`/`em` units and `resolved`/`theme` paint.
Schema-driven payloads such as IR expression nodes and model blocks decode into the `JSONValue` enum.

## Tests and CI

The XCTest suite in `Tests/MathwrightTests` covers version and capabilities, font registration and the `fonts/1` fallback report, layout and scene lifecycle, Scene metrics, serialization, warnings, trace, hit-testing and selection rects, parse/inspect/filter/measure/validate, request-scoped preamble and limits, limits profiles, SVG, RGBA and Canvas commands, MathML warnings, invalid UTF-8, unsupported commands, parse errors with local and byte spans, missing glyphs, repeated close and closed-engine errors, multiple engines, determinism, RGBA channel order and the `CGImage` helper.
CI builds and tests on macOS x86_64 and arm64 and builds the package for iOS device and iOS Simulator. `tools/check_swift_surface.py` keeps the Swift error codes, C ABI calls, module map and package manifest aligned with `include/mathwright.h`.
Tests make no external network requests.

## Output and packaging

The host exposes SVG, RGBA, Canvas commands, Scene serialization, MathML, editor trace, hit-testing, selection rectangles, font introspection, format-aware layout, parse, inspect, measure and validate operations.
The library is statically linked through the XCFramework, so a missing slice fails at package resolution or link time.

See the [Apple host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-apple/) for the full API, build and CI reference.
