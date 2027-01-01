---
title: "Choose a package"
description: "Compare Mathwright crates, npm packages, release archives and platform hosts before you install."
---

Mathwright keeps parsing, layout and rendering in one Rust engine and ships it through small host adapters.
Pick the host that matches your runtime, then follow its guide for API details.
The [API and adapters reference](../surfaces/) lists the shared operations and [Platform adapters](../../explanation/platform-adapters/) maps every host to its outputs and CI coverage.

## Package matrix

| Ecosystem | Package or artifact | Distribution | Choose it when | Host font |
|---|---|---|---|---|
| Rust library | `mathwright` facade crate | crates.io | Applications and services that embed the engine directly | Register an OpenType MATH font yourself |
| Rust building blocks | `mathwright-core`, `mathwright-input`, `mathwright-ir`, `mathwright-scene`, `mathwright-render`, `mathwright-svg`, `mathwright-pdf`, `mathwright-raster`, `mathwright-speech`, `mathwright-agent`, `mathwright-font` and the other workspace crates | crates.io | Custom frontends, render backends, contracts and shared versions | Same as the facade |
| Node.js addon | `@mathwright/core` | npm | Node.js, Electron and worker threads with prebuilt native binaries | Register an OpenType MATH font yourself |
| Node.js bridge | `mathwright` | npm | Projects that want the unscoped package name with the same API as `@mathwright/core` | Same as `@mathwright/core` |
| Browser WASM | `@mathwright/wasm` | npm | Full browser and bundler API with SVG, MathML, RGBA, PDF, draw commands, text export, partial layout and source regions | Fetch or bundle a font and call `registerFont` |
| Slim WASM | `@mathwright/wasm/slim` | npm subpath of `@mathwright/wasm` | Every input format plus SVG, MathML, draw commands and text export without PDF or raster backends | Same explicit `registerFont` call |
| Web component | `@mathwright/wasm/element` | npm subpath of `@mathwright/wasm` | Plain HTML or bundler pages with `<mathwright-formula>` tags | Bundled Latin Modern Math loads on first render and `font-url` overrides it |
| Node SSR | `@mathwright/wasm/ssr` | npm subpath of `@mathwright/wasm` | Server-rendered SVG, MathML and declarative shadow DOM in Node | Bundled Latin Modern Math, custom bytes through `font` and `fontUrl` |
| C ABI | `mathwright-ffi`, `include/mathwright.h` and prebuilt archives | crates.io crate and GitHub Releases archives | C, FFI and binding hosts | Prebuilt archives include fonts that the host registers explicitly |
| C++ | `cpp/include/mathwright.hpp` wrapper and CMake package | Included in the C ABI archive and repository | C++17 applications that want RAII types and exceptions | Same as the C ABI archive |
| JVM | `org.mathwright` JAR built from `java/` | Local Gradle build, consumed as a file dependency | Java 22+ and Kotlin/JVM applications | Register a font by path or bytes |
| Android | `org.mathwright.android` AAR and optional `mathwright-compose` AAR | GitHub Releases archives and local Gradle build | Android apps on API 24+ with `arm64-v8a` and `x86_64` | The AAR is font-free, bundle a font and load it with `FontLoader` |
| Apple | `Mathwright` Swift package | GitHub Releases zip and local Swift package | macOS 12+ and iOS 15+ apps | The archive includes Latin Modern Math, add it to app resources and register it |
| OpenHarmony | `mathwright-ohos` HAR and `mathwright_ohos` N-API module | GitHub Releases archive and local HAR build | ArkTS apps with `arm64-v8a` and `x86_64` | The HAR is font-free, place a font in rawfile and pass its bytes |
| CLI | `mathwright-cli` crate and `mathwright` binary | crates.io | Scripts, CI, batch conversion and verification | Bundles Latin Modern Math |
| MCP server | `mathwright-mcp` binary | Repository and GitHub tag, `publish = false` | Agents over stdio JSON-RPC | Bundles Latin Modern Math |

The workspace publishes the `mathwright` facade and its supporting crates to crates.io.
`mathwright-viewer`, `mathwright-node` and `mathwright-mcp` set `publish = false`, and the Node adapter ships on npm as `@mathwright/core`.
Use the facade for normal Rust embedding and depend on the smaller crates only for custom frontends, render backends or shared contracts.
`@mathwright/core` declares five platform packages as exact optional dependencies: `@mathwright/core-linux-x64-gnu`, `@mathwright/core-linux-arm64-gnu`, `@mathwright/core-darwin-x64`, `@mathwright/core-darwin-arm64` and `@mathwright/core-win32-x64-msvc`.
Install `@mathwright/core` or the `mathwright` bridge, not a platform package by hand.
The Android AAR, Apple Swift package and OpenHarmony HAR are release archives or local builds, not npm or crates.io packages.
The JVM JAR is built locally from `java/`.

## Rust crates

Add the facade crate and enable only the render backends you need.
The `svg` and `pdf` features are enabled by default, `raster` adds PNG and RGBA output, and `speech` adds the neutral `speech/1` plan and basic English renderer.

```toml
[dependencies]
mathwright = { version = "0.13", features = ["svg", "pdf", "raster"] }
```

The crate carries no font file.
Register `fonts/latinmodern-math.otf` from this repository or an OpenType MATH font from your application bundle before the first layout.
Text fonts for `\text{}` are separate from the math font and use an ordered fallback chain.
See [Embed in Rust](../../how-to/embed-in-rust/) for the engine lifecycle, request options and custom frontends.

## Node.js packages

Install the canonical Node.js package, or install the unscoped bridge when you prefer that package name.

```sh
npm install @mathwright/core
npm install mathwright
```

`@mathwright/core` supports Node.js 18 and newer and resolves a prebuilt native addon for Linux x64 or arm64, macOS x64 or arm64, and Windows x64.
The `mathwright` bridge re-exports every `@mathwright/core` export line by line and adds no API of its own.
The package carries no font file, so read font bytes from a file or bundle and call `engine.registerFont(name, bytes)` before rendering.
For a server without native binaries, use `@mathwright/wasm/ssr` from the same repository package family.
See [Render on the web](../../how-to/render-on-the-web/#use-from-nodejs) and the [Node.js N-API API](../surfaces/#nodejs-n-api-api).

## Browser and Node WASM packages

Install one package and choose the entry point that fits your page.

```sh
npm install @mathwright/wasm
```

| Entry | Engine | Choose it when | Font |
|---|---|---|---|
| `@mathwright/wasm` | Full engine | You need every renderer, including `renderRgba` and `renderPdf`, plus partial layout and source regions | Fetch or bundle an OpenType MATH font and call `registerFont` |
| `@mathwright/wasm/slim` | Slim engine | You need every input format and SVG, MathML, draw commands and text export, without PDF or raster backends | Same explicit `registerFont` call |
| `@mathwright/wasm/element` | Slim engine inside `<mathwright-formula>` | You want declarative HTML tags with shadow DOM, streaming, selection, source sync and measurement | Bundled Latin Modern Math loads lazily on first render, `font-url` overrides it |
| `@mathwright/wasm/ssr` | Slim engine used from Node | You render SVG, MathML and declarative shadow DOM on a server for hydration | Bundled Latin Modern Math, custom server fonts pass bytes with `font` and `fontUrl` |

The root entry and `/slim` are direct engine modules.
The root entry exposes the full API.
The `/slim` entry keeps every input format plus SVG, MathML, draw commands and text export, and omits `renderPdf` and `renderRgba`.
The `<mathwright-formula>` element and the Node SSR helper use the slim engine internally.
The package ships `fonts/latinmodern-math.otf` under `fonts/`, but the root and slim engines do not load it automatically.
Serve that file or your own OpenType MATH font, then pass its bytes to `registerFont`.
The element loads the bundled font by default and accepts `font-url` and `text-font-url` for custom math and text fonts.
The SSR helper accepts `font` bytes and `fontUrl` for custom math fonts, and `textFonts` for an ordered text chain.
The package contains the generated WASM modules, `.wasm` binaries, TypeScript declarations, the element, the SSR helpers, the bundled font and licenses.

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

See [Render on the web](../../how-to/render-on-the-web/), [Use the web component](../../how-to/use-web-component/) and the [WebAssembly API](../surfaces/#webassembly-api).

## C ABI and C++

Prebuilt C ABI archives ship on [GitHub Releases](https://github.com/Lipen/mathwright/releases) for Linux x64 and arm64, Windows x64, macOS x64 and arm64, and OpenHarmony arm64 and x64.
Each archive contains `include/mathwright.h`, the header-only `include/mathwright.hpp` wrapper, the shared library, `lib/cmake/Mathwright`, `lib/pkgconfig/mathwright.pc`, `share/mathwright/fonts/latinmodern-math.otf` for math, `share/mathwright/fonts/lmroman10-regular.otf` for `\text{}`, and licenses.

```sh
tar -xzf mathwright-0.13.0-linux-x64.tar.gz
```

Use `find_package(Mathwright CONFIG REQUIRED)` and link `Mathwright::mathwright` from CMake, or use `dependency('mathwright')` from Meson.
Build from source with `cargo build --release -p mathwright-ffi` when you need a local static library or a custom target.
The archive includes fonts for convenience, but the host still registers an OpenType MATH font explicitly through `mw_engine_register_font` or the C++ wrapper.
See [Embed via C ABI](../../how-to/embed-via-c-abi/) and [Embed in C++](../../how-to/embed-in-cpp/).

## JVM

The JVM host is a Java 22+ library over the C ABI through the Foreign Function and Memory API.
It exposes `org.mathwright` classes and the same JAR works from Java and Kotlin/JVM without runtime dependencies.

```sh
cargo build --locked -p mathwright-ffi
cd java
./gradlew jar
```

Copy `java/build/libs/mathwright-jvm-<version>.jar` into your application as `libs/mathwright-jvm.jar`.

```kotlin
dependencies {
    implementation(files("libs/mathwright-jvm.jar"))
}
```

The JAR contains the Java classes and the native library for the platform that built it.
It carries no font file, so register a font by path or byte array before rendering.
On JDK 24 and newer add `--enable-native-access=ALL-UNNAMED`.
CI covers Linux x64, macOS arm64 and Windows x64.
See [Embed in JVM](../../how-to/embed-in-jvm/).

## Android

Release builds attach two Android archives to [GitHub Releases](https://github.com/Lipen/mathwright/releases): `mathwright-android-<version>-release.aar` for the base host and `mathwright-compose-<version>-release.aar` for the optional Compose layer.
Both AARs package `arm64-v8a` and `x86_64` libraries and require Android API 24 or newer.
Copy the base AAR into your app module as a file dependency.

```sh
cp android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar \
  app/libs/mathwright-android.aar
```

```kotlin
dependencies {
    implementation(files("libs/mathwright-android.aar"))
}
```

The base AAR is font-free.
Place an OpenType MATH font under `app/src/main/assets/fonts/` and read it with `FontLoader.readAsset` before registration.
The optional `mathwright-compose` AAR adds `MathBlock`, inline `MathText` and `MathEditor` while keeping Compose dependencies out of the base AAR.
See [Embed on Android](../../how-to/embed-on-android/).

## Apple

The Swift package ships as `mathwright-apple-<version>.zip` on [GitHub Releases](https://github.com/Lipen/mathwright/releases).
It supports macOS 12+ and iOS 15+ with Swift 5.9 and includes a `MathwrightFFI.xcframework` with macOS arm64 and x86_64, iOS device arm64 and iOS Simulator arm64 and x86_64 slices.
Add the extracted package directory as a local Swift package dependency and use the `Mathwright` product.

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

The archive includes `fonts/latinmodern-math.otf`.
Add that file to the app target's Copy Bundle Resources and register its bytes with `registerFont` before rendering.
See [Embed on Apple](../../how-to/embed-on-apple/).

## OpenHarmony

The OpenHarmony host ships as `mathwright-ohos-<version>.har` on [GitHub Releases](https://github.com/Lipen/mathwright/releases).
The package name is `mathwright-ohos`, the N-API module is `mathwright_ohos`, the ArkTS entry point is `ohos/index.ets`, and the HAR contains `arm64-v8a` and `x86_64` libraries.
Add the HAR as a local file dependency and run `ohpm install`.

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

The HAR is font-free.
Place an OpenType MATH font under `entry/src/main/resources/rawfile/fonts/`, read its bytes and pass them to `registerFont`.
The crate and its public `MathwrightEngine` surface come from the same core as the other hosts.
See [Embed on OpenHarmony](../../how-to/embed-on-openharmony/).

## CLI and MCP

The CLI is published as the `mathwright-cli` crate on crates.io and installs the `mathwright` binary.

```sh
cargo install mathwright-cli --locked
```

It bundles Latin Modern Math and needs no external font.
It is the right entry point for scripts, CI, batch conversion, verification and corpus reports.
See [Use the CLI](../../how-to/use-the-cli/) and the [CLI reference](../cli/).

The `mathwright-mcp` crate is `publish = false`, so the MCP server is not published on crates.io.
It provides a separate binary from the CLI and speaks JSON-RPC over stdio.
Install it from a checkout or directly from a release tag.

```sh
cargo install --path crates/mathwright-mcp --locked
```

```sh
cargo install --git https://github.com/Lipen/mathwright --tag v0.13.0 --locked mathwright-mcp
```

It bundles Latin Modern Math and confines path arguments to `MATHWRIGHT_MCP_ROOT` or the process working directory.
See [Use Mathwright from agents](../../how-to/use-mathwright-from-agents/) and the [agent surface reference](../agent-surface/).

## Fonts

Every math glyph comes from the registered OpenType MATH font, and math glyphs never fall back to system fonts.
The CLI, the MCP server, `<mathwright-formula>` and the SSR helper select Latin Modern Math without extra font setup.
Every other host requires an explicit registration call.
The Rust crates, Node packages, JVM JAR, Android AAR and OpenHarmony HAR do not include a font file.
The npm `@mathwright/wasm` package includes `latinmodern-math.otf` under `fonts/`, but the root and `/slim` engines do not load it automatically and the host must serve or pass the bytes.
The prebuilt C ABI archives and the Apple Swift archive also include `latinmodern-math.otf`, and their hosts still register it explicitly.
Text fonts are independent from the math font.
Register text fonts for `\text{}` when your prose needs scripts that the math font does not cover, or set a chain of fallbacks with `setTextFontFallbacks`.
A missing math glyph is an error, while a missing text cluster produces a `text_missing_glyph` warning.
See [Math fonts and layout](../../explanation/math-fonts-and-layout/).

## What is published where

- npm publishes eight packages: `@mathwright/core`, its five `@mathwright/core-<platform>` packages, `@mathwright/wasm` and the `mathwright` bridge.
- crates.io receives the root `mathwright` crate and eighteen workspace crates for nineteen published packages, while `mathwright-viewer`, `mathwright-node` and `mathwright-mcp` remain `publish = false`.
- GitHub Releases carry the C ABI and C++ archives, the Android host and Compose AARs, the Apple Swift zip and the OpenHarmony HAR, with `SHA256SUMS`.
- The JVM JAR is built locally from `java/`, and the desktop viewer runs from a checkout with `cargo run -p mathwright-viewer`.
- The MCP server installs from a checkout or a Git tag because it is not on crates.io.
