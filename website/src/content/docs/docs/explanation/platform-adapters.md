---
title: "Platform adapters and extensions"
description: "Mathwright keeps layout, Math IR and fonts in the shared core and places platform concerns in thin adapters."
---

Mathwright keeps layout, Math IR and fonts in the shared core and places platform concerns in thin adapters.
The contract is the same for every host: parse, inspect, measure, validate, render and report capabilities.
Implementations may differ when a shared build would be lossy, heavy or awkward on a platform, but they must converge on the same contracts, error codes and limits.

## Native hosts versus the web renderer

The browser WASM package is one Mathwright host, not the whole product.
Android, Apple and OpenHarmony applications link the same Rust core as a native library and call it without a WebView or JavaScript bridge.
The phone mockups below show how native APIs expose rendered formulas inside platform UI.

<div class="mw-native-showcase">
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>AAR</span></div>
        <span class="mw-phone__kicker">Android · Kotlin</span>
        <img src="/mathwright/assets/examples/quadratic-v2.svg" alt="Formula rendered by the Android native host" />
        <div class="mw-phone__chips"><span>JNI</span><span>Bitmap</span><span>AssetManager</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>Android AAR</h3>
    <p>The AAR packages <code>libmathwright_ffi.so</code> for <code>arm64-v8a</code> and <code>x86_64</code> with Bitmap and AssetManager helpers.</p>
  </article>
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>Swift</span></div>
        <span class="mw-phone__kicker">iOS · Swift</span>
        <img src="/mathwright/assets/examples/sum-v2.svg" alt="Formula rendered by the Apple Swift native host" />
        <div class="mw-phone__chips"><span>XCFramework</span><span>CGImage</span><span>Swift 5.9</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>Apple Swift Package</h3>
    <p>The Swift wrapper and XCFramework serve macOS and iOS slices without a WebView or JavaScript bridge.</p>
  </article>
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>HAR</span></div>
        <span class="mw-phone__kicker">OpenHarmony · ArkTS</span>
        <img src="/mathwright/assets/examples/matrix-v2.svg" alt="Formula rendered by the OpenHarmony ArkTS native host" />
        <div class="mw-phone__chips"><span>N-API</span><span>PixelMap</span><span>ImageSpan</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>OpenHarmony HAR</h3>
    <p>The ArkTS N-API module ships <code>arm64-v8a</code> and <code>x86_64</code> libraries with PixelMap and ImageSpan integration.</p>
  </article>
</div>

<div class="mw-native-notes">
  <div class="mw-native-note">
    <h3>Native application path</h3>
    <p>Android, Apple and OpenHarmony hosts link the Rust core into the app, bundle an OpenType MATH font and expose platform image APIs such as Bitmap, CGImage, PixelMap and ImageSpan. They do not start a WebView and keep the same Math IR, Scene, limits and numeric error codes as the CLI and browser host.</p>
  </div>
  <div class="mw-native-note">
    <h3>Why not just KaTeX in a WebView?</h3>
    <p>A web renderer such as KaTeX or MathJax needs an HTML, CSS and JavaScript runtime plus a bridge to return pixels or accessibility data. A WebView can be the right choice for a web-first app, but it is not a native embedding path. Mathwright keeps <code>@mathwright/wasm</code> as one host and lets native apps use the same engine without a browser runtime.</p>
  </div>
</div>

## Host matrix

| Host | Transport | Status | Outputs | CI |
|---|---|---|---|---|
| Rust API | Facade crate | shipped | SVG, PDF, PNG, RGBA, Canvas commands, MathML | workspace tests |
| CLI | Native binary and WASI | shipped | SVG, PDF, PNG, RGBA, Canvas commands, JSON, MathML | golden, corpus, wasmtime hash, agent CLI tests |
| MCP host | `mathwright-mcp` stdio JSON-RPC | shipped | Shared agent operations and envelopes | protocol tests |
| C ABI | `mathwright-ffi` | shipped | SVG, RGBA, Canvas commands, JSON parse, inspect, measure and validate | C smoke, header check |
| WASM browser | `@mathwright/wasm` from `mathwright-wasm` web target | shipped | SVG, PDF, RGBA, Canvas commands, MathML, JSON parse, inspect, measure and validate | headless Chrome, size gate, npm staging |
| Node.js WASM | `mathwright-wasm` nodejs target | shipped | SVG, PDF, RGBA, Canvas commands, MathML, JSON parse, inspect, measure and validate | Node smoke |
| Node.js N-API | `@mathwright/core` from `mathwright-node` | shipped | SVG, PDF, RGBA, Canvas commands, MathML, JSON parse, inspect, measure and validate | Node smoke, npm staging, consumer verification |
| OpenHarmony | `mathwright-ohos` N-API and HAR | shipped | SVG, PNG, RGBA, Canvas commands, MathML, JSON parse, inspect, measure and validate | cross build, symbol check, HAR |
| JVM | Java 22+ FFM over C ABI for Java and Kotlin clients | shipped | SVG, RGBA, Canvas commands, JSON parse, inspect, measure and validate | Linux x64, macOS arm64, Windows x64 JVM smoke |
| Apple | Swift package over C ABI with XCFramework | shipped | SVG, RGBA, Canvas commands, JSON parse, inspect, measure and validate | macOS arm64 and x86_64 Swift tests, iOS device and simulator builds |
| Android | JNI over C ABI and AAR | shipped | SVG, RGBA, Canvas commands, Scene, JSON parse, inspect, measure and validate | unit tests, AAR checks, emulator smoke on x86_64 |
| GPU | Consumer of Scene or Canvas commands | research | Host GPU canvas | prototype first |
| no_std and MCU | Lightweight Scene player | research | Baked glyphs and Scene commands | prototype first |

## Capabilities contract

Every host exposes `capabilities` and returns a versioned JSON document with schema [`capabilities/1`](../../reference/schemas/).
The document contains:

- host identifier and engine version;
- schema versions for Math IR, model, font metrics, frontends, internal Scene and layout;
- supported input formats with versions, supported constructs, unsupported constructs, unknown-attribute policy and loss codes;
- outputs, operations and compiled features;
- active resource limits;
- thread model and determinism flag;
- explicit platform deviations.

A deviation records the platform, the affected capability, the reason and the observable impact.
Byte-identical output is a property of one backend implementation and is verified by golden tests and scene hashes.
A platform variant that cannot preserve a shared capability must declare the deviation in capabilities and documentation.

## Ownership and threading

Engines own the registered font bytes after registration; hosts do not need to keep source buffers alive.
Render results are returned as owned buffers or JavaScript typed arrays.
C ABI handles are released with `mw_engine_destroy`, `mw_scene_destroy` and `mw_buf_free`.
The Rust engine is `Send + Sync` and synchronizes its layout cache internally.
Hosts with a single-threaded runtime serialize calls and report this in `capabilities.thread_model`.
Panics never cross the C ABI, N-API or JNI boundary.
FFI entry points catch panics and return `MW_ERR_INTERNAL`.

## Error and limit parity

All hosts use the same numeric error codes: invalid argument 1, parse 2, unsupported 3, missing glyph 4, font 5, resource limit 6, scene 7, render 8, internal 9, IR 10, frontend 11, cancelled 12 and io 13.
C ABI returns `mw_status` plus a structured thread-local snapshot from `mw_last_error_info()` with status, code, kind, stage, message, format, path, details JSON and byte span.
C++, JVM, Android and Apple read that snapshot directly, while WASM, Node and OHOS throw JS `Error` objects named `MathwrightError` with `status`, `kind`, `code`, `stage`, `message` and optional source fields.
Every host applies the same `Limits` object and can only tighten limits for platform reasons.
Every host also exposes an engine-scoped `setPreamble(text)` operation that compiles and atomically replaces or clears the bounded TeX preamble, while the preamble affects only TeX input.
Input parse errors use the `input` diagnostic stage and structured diagnostic records.

## JVM host

The JVM host lives in `java/` and targets Java 22+ with the Foreign Function and Memory API over the C ABI.
The public API is plain Java classes, so Kotlin/JVM applications use the same jar directly.
It has no JNI or JNA bridge and no runtime dependencies; the native `mathwright-ffi` library is packaged as a classpath resource per platform.
The loader checks `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` and then the packaged resource, and reports every searched location and the detected platform on failure.
The supported CI matrix is Linux x64, macOS arm64 and Windows x64.
Native failures map to checked `MathwrightException` values with the shared status codes, while library loading failures use a separate `MathwrightLoadException`.
The C ABI limits snapshot and clear-cache operations back `MathwrightEngine.limits()`, `setLimits()` and `clearCache()`.
See [Embed in JVM](../../how-to/embed-in-jvm/) for the API and build steps.

## Apple host

The Apple host lives in `apple/` and targets macOS 12+ and iOS 15+ with Swift 5.9 and Xcode 15.
The Swift package combines a binary XCFramework target `CMathwrightFFI` with a Swift wrapper target `Mathwright`. `apple/scripts/build-xcframework.sh` builds macOS arm64 and x86_64, iOS device arm64 and iOS Simulator arm64 and x86_64 slices from `mathwright-ffi` with a reproducible `xcodebuild -create-xcframework` step.
`MathwrightEngine` and `MathwrightScene` own their native handles and release them in `deinit` and `close()`.
Native failures map to `MathwrightError` values with shared numeric `ErrorCode` values, `kind`, `diagnosticCode`, `stage`, optional `format`, `offset`, `path`, `detailsJson`, and the native message.
`Limits`, `setLimits`, `clearCache` and `capabilities` use the shared C ABI contract, and `parse`, `inspect`, `measure`, `validate` and `sceneToCommands` return typed Swift values.
The supported CI matrix is macOS x86_64 and arm64 Swift tests plus iOS device and Simulator builds.
See [Embed on Apple](../../how-to/embed-on-apple/) for API examples, build steps and limitations.

## Android host

The Android host lives in `android/` and packages an AAR with Kotlin/Java API package `org.mathwright.android`.
The JNI exports live in `crates/mathwright-ffi` behind the `jni` feature, so `unsafe` stays inside the existing allowed FFI crate and C ABI symbols remain unchanged.
The AAR first wave supports `arm64-v8a` and `x86_64` and contains classes, JNI libraries, manifest, README, licenses, consumer ProGuard rules and version metadata.
The build reads the AAR version and ABI version from the workspace `Cargo.toml` and generated C header, and cross-compiles with the pinned Android NDK and the shared `Cargo.lock`.
Native Android libraries are linked with 16 KB page alignment for Android 15+ devices, and the AAR checker verifies the ELF `PT_LOAD` alignment.
The API exposes `MathwrightEngine`, `MathwrightScene`, `MathwrightException`, `MathwrightLoadException`, `ErrorCode`, `Capabilities`, `RenderOptions`, `RgbaImage`, `FontLoader` and `BitmapHelper`.
`RgbaImage` carries straight RGBA and `BitmapHelper` converts it to `ARGB_8888` with verified channel order, while `renderBitmap` returns the `Bitmap` directly. The format-neutral methods take an `InputFormat` enum. `capabilities()` reports host `android-jni`, outputs `svg`, `rgba`, `canvas-commands` and `scene`, serialized per-handle access and an empty deviations list because every C ABI operation is exposed.
PDF, PNG and MathML output are not part of the C ABI and therefore not claimed by the Android host.
The nightly CI job builds the AAR, runs host JVM unit tests and checks both ABI libraries.
The weekly and manual Android emulator workflow runs instrumented smoke on `x86_64` using API 30 `default` images in software TCG mode.
See [Embed on Android](../../how-to/embed-on-android/) for the API and build steps.

## Node.js adapters

The Node.js N-API adapter lives in `crates/mathwright-node` and uses `@napi-rs/cli`.
The published package is `@mathwright/core` with five platform packages under `@mathwright/core-<platform>`.
The first slice supports `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` and `win32-x64-msvc`.
The unscoped package `mathwright` is a thin bridge that re-exports every `@mathwright/core` export.
The package has a manually maintained `index.d.ts` with typed result interfaces checked against the generated `binding.d.ts` in CI.
The loader selects a local build first and then the matching platform package, and it reports an error with the current platform when none is available.
The adapter is independent from the OpenHarmony N-API crate and must not pull OHOS code.
The browser package `@mathwright/wasm` is built from `crates/mathwright-wasm` with `--target web` and never falls back to another renderer.
The Node.js WASM path with `--target nodejs` remains a CI smoke target and is not published as a separate package in the first slice.
See [Publish npm packages](../../contributing/publish-npm/) for package layout and trusted publishing.

## Web fallback policy

The core and `mathwright-wasm` never silently fall back to KaTeX, MathJax or another renderer.
Unsupported input or a missing glyph returns a structured error code.
A web application may implement an explicit opt-in fallback at the page or framework level and must record which renderer produced each result.

## Extensions and static Rust plugins

Extensions are linked at compile time through narrow Rust traits; there is no runtime loader or dynamic ABI.

- **Frontend plugin:** implement `NamedFrontend` from `mathwright-input` with `id()`, optional `capabilities()` and `parse()` returning `MathIrDocument`. Register it with `Engine::register_frontend(Arc::new(frontend))`. `Engine::parse_with_frontend` and `Engine::layout_with_frontend` take the string `FrontendId` without changing the built-in `InputFormat` enum, validate the returned IR, enforce input limits, set `metadata.input_format` and preserve the custom format in `MathwrightError::Frontend`. Registered frontends appear in `capabilities().inputs`.
- **Render backend plugin:** implement `RenderBackend` from `mathwright-render` with `begin`, `glyph`, `rule`, `path` and `finish`, then call `render_scene` with the Scene, `FontSet` and `RenderOptions`. The driver validates the Scene and glyph ids before dispatching primitives.
- **Built-in frontends:** continue to implement the `Frontend` trait with a fixed `InputFormat`.
- **Font providers:** `MathFontProvider` describes metrics, coverage and outlines for custom sources; injection into `Engine` is not exposed yet.
- **Host bindings:** wrap the facade or C ABI for a language or runtime.

Static plugins are trusted compile-time code. They must be deterministic, respect `InputLimits`, and map custom syntax into existing canonical Math IR or consume existing Scene primitives. Custom IR nodes, layout extension hooks, untrusted WASM plugins and a dynamic native ABI are intentionally absent until a concrete consumer requires them.

## Verification

The shared conformance corpus checks cross-frontend equivalence, Scene determinism, renderer goldens and host smoke tests.
Adding a host requires a passing build, a smoke test that exercises layout, inspection and render, documented capabilities and entries in CI and the host matrix.
