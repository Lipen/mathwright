---
title: "Platform adapters and extensions"
description: "Mathwright keeps layout, Math IR and fonts in the shared core and places platform concerns in thin adapters."
---

Mathwright keeps layout, Math IR and fonts in the shared core and places platform concerns in thin adapters.
The contract is the same for every host: version, capabilities, fonts, preamble, limits, parse, validate, inspect, measure, layout, render and trace.
Implementations may differ when a shared build would be lossy, heavy or awkward on a platform, but they must converge on the same formats, error codes, limits and defaults.
Every host declares its real operations, outputs, features and deviations in `capabilities/1`.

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
    <p>Android, Apple and OpenHarmony hosts link the Rust core into the app, bundle an OpenType MATH font and expose platform image APIs such as Bitmap, CGImage, PixelMap and ImageSpan. They do not start a WebView and keep the same Math IR, trace, limits and numeric error codes as the CLI and browser host.</p>
  </div>
  <div class="mw-native-note">
    <h3>Why not just KaTeX in a WebView?</h3>
    <p>A web renderer such as KaTeX or MathJax needs an HTML, CSS and JavaScript runtime plus a bridge to return pixels or accessibility data. A WebView can be the right choice for a web-first app, but it is not a native embedding path. Mathwright keeps <code>@mathwright/wasm</code> as one host and lets native apps use the same engine without a browser runtime.</p>
  </div>
</div>

## Host matrix

| Host | Transport | Status | Outputs and operations | CI |
|---|---|---|---|---|
| Rust API | Facade crate | shipped | SVG, PDF, PNG, RGBA, `draw-commands/1`, MathML, trace, fonts, full limits and request options | workspace tests |
| CLI | Native binary and WASI | shipped | SVG, PDF, PNG, RGBA, `draw-commands/1`, JSON, MathML, profiles, preamble | golden, corpus, wasmtime hash, agent CLI tests |
| MCP host | `mathwright-mcp` stdio JSON-RPC | shipped | Shared agent operations, `untrusted` default profile and envelopes | protocol tests |
| C ABI | `mathwright-ffi` | shipped | SVG, RGBA, `draw-commands/1`, MathML, trace, fonts, limits profiles, JSON parse, validate, inspect, measure and layout | C smoke, header check |
| WASM browser | `@mathwright/wasm` from `mathwright-wasm` web target | shipped | SVG, PDF, RGBA, `draw-commands/1`, MathML, trace, fonts, limits and JSON operations | headless Chrome, size gate, npm staging |
| Node.js WASM | `mathwright-wasm` nodejs target | shipped | SVG, PDF, RGBA, `draw-commands/1`, MathML, trace, fonts, limits and JSON operations | Node smoke |
| Node.js N-API | `@mathwright/core` from `mathwright-node` | shipped | SVG, PDF, RGBA, `draw-commands/1`, MathML, trace, fonts, limits and JSON operations | Node smoke, npm staging, consumer verification |
| OpenHarmony | `mathwright-ohos` N-API and HAR | shipped | SVG, PNG, RGBA, `draw-commands/1`, MathML, trace, fonts, limits and JSON operations, plus async and data-URI helpers | cross build, symbol check, HAR |
| JVM | Java 22+ FFM over C ABI for Java and Kotlin clients | shipped | SVG, RGBA, `draw-commands/1`, MathML, trace, fonts, limits and JSON operations | Linux x64, macOS arm64, Windows x64 JVM smoke |
| Apple | Swift package over C ABI with XCFramework | shipped | SVG, RGBA, `draw-commands/1`, MathML, trace, fonts, limits and JSON operations | macOS arm64 and x86_64 Swift tests, iOS device and simulator builds |
| Android | JNI over C ABI and AAR | shipped | SVG, RGBA, `draw-commands/1`, MathML, trace, fonts, limits and JSON operations | unit tests, AAR checks, emulator smoke on x86_64 |
| GPU | Consumer of `draw-commands/1` or `trace/1` | research | Host GPU canvas | prototype first |
| no_std and MCU | Lightweight Scene player | research | Baked glyphs and Scene commands | prototype first |

## Capabilities contract

Every host exposes `capabilities` and returns a versioned JSON document with schema [`capabilities/1`](../../reference/schemas/).
The document contains:

- host identifier, engine version and public schema versions.
- an `internal` block with the internal Scene and layout versions.
- supported input formats with `<format>/1` versions, profile description, supported constructs, unsupported constructs, unknown-attribute policy and loss codes.
- outputs, operations and compiled features.
- active resource limits and the `default`, `untrusted` and `editor` profiles in `limits_profiles`.
- thread model and determinism flag.
- explicit platform deviations.

Public `schemas` lists only public contracts such as Math IR, model, font metrics, fonts, input formats, diagnostics, measurements, draw commands, trace, parsed input, inspection and validation.
Internal Scene and layout versions live only in `internal` and carry no compatibility promise.
Operations are generated from one canonical registry, and `capabilities.operations` matches the real host surface.
Host extensions use host-prefixed names or appear in `features`, and observable differences appear in `deviations`.

A deviation records the platform, the affected capability, the reason and the observable impact.
Byte-identical output is a property of one backend implementation and is verified by golden tests and scene hashes.
A platform variant that cannot preserve a shared capability declares the deviation in capabilities and documentation.

## Defaults, formats and warnings

Convenience APIs on every host default to `tex`, because TeX is the reference authoring input.
`auto` is selected only by an explicit `auto` value and never overrides an explicit format.
C ABI takes an explicit format string in `mw_request_options_t`, with `mw_request_options_init` setting `"tex"`.
Every host returns the selected format in parse and validation results.
Byte offsets on the wire and in C ABI are UTF-8 bytes with optional 1-based `line` and `column` in Unicode scalar values.
JavaScript, OpenHarmony, JVM and Android exceptions use local UTF-16 code units for `offset` and `span` and also expose `byte_span` or `byteSpan`.
Swift uses local UTF-16 units for `String` input, UTF-8 bytes for `Data` input and always exposes `byteSpan`.

Warnings are returned with the operation result rather than stored in shared engine state.
Layout returns warnings with its result, Scene carries layout warnings for C ABI access, MathML returns parse and loss warnings, and render calls expose warnings explicitly.
No host relies on whether another thread already consumed warnings from a shared engine.

Fonts have explicit `math` and `text` roles.
`\text{}` shapes with the primary text font and then an ordered text fallback chain per HarfRust cluster.
A missing text cluster uses `.notdef` and a `text_missing_glyph` warning, while a missing math glyph remains a fatal `MissingGlyph` error and never uses the text chain.
`fonts()` and `mw_engine_fonts_json` return the `fonts/1` report with ids, roles, fingerprints, coverage and fallback positions.
The implicit fallback of `\text{}` to the math font applies only when no text font is selected.

## Ownership and threading

Engines own the registered font bytes after registration, and hosts do not need to keep source buffers alive.
Render results are returned as owned buffers or JavaScript typed arrays.
C ABI handles are released with `mw_engine_destroy`, `mw_scene_destroy` and `mw_buf_free`.
One engine is safe to share across threads because calls are serialized by an internal mutex.
Independent engines run in parallel and own separate caches for throughput.
`capabilities.thread_model` describes serialized access to one handle and parallel calls on independent engines.
There is no synchronous cancellation token in core, and async wrapper cancellation is host policy.
Panics never cross the C ABI, N-API or JNI boundary.
FFI entry points catch panics and return `MW_ERR_INTERNAL`.

## Error and limit parity

All hosts use the same numeric error codes: invalid argument 1, parse 2, unsupported 3, missing glyph 4, font 5, resource limit 6, scene 7, render 8, internal 9, IR 10, frontend 11 and io 12.
There is no shared `Cancelled` code, and status 12 means `io`.
C ABI returns `mw_status` plus a structured thread-local snapshot from `mw_last_error_info()` with status, code, kind, stage, message, format, path, details JSON, byte span, line, column and typed command, limit and glyph fields.
C++, JVM, Android and Apple read that snapshot directly, while WASM, Node and OHOS throw JS `Error` objects named `MathwrightError` with typed fields, local UTF-16 offsets and `byte_span`.
OHOS `renderRgbaAsync` cancellation is a host-local error outside `ErrorKind` and `mw_status` with `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"` and `hostLocal = true`.
OHOS declares deviation `platform = "ohos"`, `capability = "async-cancel"` for that behavior.

Every host exposes `getLimits`, `setLimits`, `defaultLimits` and `resetLimits` with identical 16-field semantics.
Zero is a literal limit on every host.
`default`, `untrusted` and `editor` profiles are available through core, hosts, CLI `--profile` and MCP `profile`, and MCP formula tools default to `untrusted`.
Request options accept a per-call limits override that is validated before state changes and never modifies engine limits.
MCP accepts a partial `limits` object merged over the selected profile for one call.
CLI limit flags tighten the selected profile and cannot loosen it.

Every host also exposes an engine-scoped `setPreamble` operation that compiles and atomically replaces or clears the bounded TeX preamble.
Request-scoped preambles enter through shared request options and do not change engine state or clear the shared cache.
The preamble affects only TeX input.
Input parse errors use the `input` diagnostic stage and structured diagnostic records with typed fields.

## Trace and editor geometry

`trace/1` is the public editor geometry contract across hosts.
A layout Scene and its virtual model produce blocks with scene-space `x`, `baseline`, `width`, `ascent`, `descent`, source spans and item ranges.
Item bounds and text runs can be filtered out for lighter responses.
Hit-testing and selection rectangles are pure core functions exposed through host wrappers, and the C ABI exposes `mw_scene_trace_json`, `mw_scene_hit_test` and `mw_scene_selection_rects`.
Coordinates are in scene `em` with y pointing up and the root baseline at zero.

## JVM host

The JVM host lives in `java/` and targets Java 22+ with the Foreign Function and Memory API over the C ABI.
The public API is plain Java classes, so Kotlin/JVM applications use the same jar directly.
It has no JNI or JNA bridge and no runtime dependencies, and the native `mathwright-ffi` library is packaged as a classpath resource per platform.
The loader checks `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` and then the packaged resource, and reports every searched location and the detected platform on failure.
The supported CI matrix is Linux x64, macOS arm64 and Windows x64.
Native failures map to checked `MathwrightException` values with shared status codes, local UTF-16 spans, `byteSpan` and typed diagnostic fields, while library loading failures use a separate `MathwrightLoadException`.
The host has engine `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile` and `limitsForProfile`, plus `fonts`, text fallback chain operations, `RequestOptions` with format, preamble and limits override, and `InspectOptions`.
Scene objects expose warnings, trace, hit-testing, selection rectangles, render options and draw commands over `mw_engine_*` and `mw_scene_*` C ABI operations.
See [Embed in JVM](../../how-to/embed-in-jvm/) for the API and build steps.

## Apple host

The Apple host lives in `apple/` and targets macOS 12+ and iOS 15+ with Swift 5.9 and Xcode 15.
The Swift package combines a binary XCFramework target `CMathwrightFFI` with a Swift wrapper target `Mathwright`. `apple/scripts/build-xcframework.sh` builds macOS arm64 and x86_64, iOS device arm64 and iOS Simulator arm64 and x86_64 slices from `mathwright-ffi` with a reproducible `xcodebuild -create-xcframework` step.
`MathwrightEngine` and `MathwrightScene` own their native handles and release them in `deinit` and `close()`.
Native failures map to `MathwrightError` values with shared numeric `ErrorCode` values, kind, diagnostic code, stage, format, local offset and span, `byteSpan`, path, details JSON, line, column, typed limit and glyph fields and the native message.
`Limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `clearCache` and `capabilities` use the shared C ABI contract.
`parse`, `inspect`, `measure`, `validate`, `layout`, `renderSvg`, `renderRgba`, `sceneToCommands` and `renderMathml` return typed Swift values, while `fonts()` and text fallback methods expose font inspection.
The supported CI matrix is macOS x86_64 and arm64 Swift tests plus iOS device and Simulator builds.
See [Embed on Apple](../../how-to/embed-on-apple/) for API examples and build steps.

## Android host

The Android host lives in `android/` and packages an AAR with Kotlin/Java API package `org.mathwright.android`.
The JNI exports live in `crates/mathwright-ffi` behind the `jni` feature, so `unsafe` stays inside the existing allowed FFI crate and C ABI symbols remain unchanged.
The AAR supports `arm64-v8a` and `x86_64` and contains classes, JNI libraries, manifest, README, licenses, consumer ProGuard rules and version metadata.
The build reads the AAR version and ABI version from the workspace `Cargo.toml` and generated C header, and cross-compiles with the pinned Android NDK and the shared `Cargo.lock`.
Native Android libraries are linked with 16 KB page alignment for Android 15+ devices, and the AAR checker verifies the ELF `PT_LOAD` alignment.
The API exposes `MathwrightEngine`, `MathwrightScene`, `MathwrightException`, `MathwrightLoadException`, `ErrorCode`, `Capabilities`, `RenderOptions`, `RgbaImage`, `FontLoader` and `BitmapHelper`.
`RgbaImage` carries RGBA with explicit metadata and `BitmapHelper` converts it to `ARGB_8888` with verified channel order, while `renderBitmap` returns the `Bitmap` directly.
Format-neutral methods take an `InputFormat` enum and default to `InputFormat.TEX`.
`capabilities()` reports host `android-jni`, outputs, operations, limits profiles, serialized per-handle access and current deviations.
The Android host exposes SVG, RGBA, Canvas commands, trace, fonts, MathML and format-aware operations, and its exceptions use local UTF-16 spans plus `byteSpan`.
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
Node.js hosts expose full limits and profiles, warnings on results, text font fallback, `fonts()`, request-scoped preambles, filtered inspect, `trace/1`, hit-testing, selection rectangles and local UTF-16 error offsets with `byte_span`.
The browser package `@mathwright/wasm` is built from `crates/mathwright-wasm` with `--target web` and never falls back to another renderer.
The Node.js WASM path with `--target nodejs` is exercised by CI smoke tests.
See [Publish npm packages](../../contributing/publish-npm/) for package layout and trusted publishing.

## Web fallback policy

The core and `mathwright-wasm` never silently fall back to KaTeX, MathJax or another renderer.
Unsupported input or a missing math glyph returns a structured error code.
A web application may implement an explicit opt-in fallback at the page or framework level and must record which renderer produced each result.

## Extensions and static Rust plugins

Extensions are linked at compile time through narrow Rust traits.

- **Frontend plugin:** implement `NamedFrontend` from `mathwright-input` with `id()`, optional `capabilities()` and `parse()` returning `MathIrDocument`. Register it with `Engine::register_frontend(Arc::new(frontend))`. `Engine::parse_with_frontend` and `Engine::layout_with_frontend` take the string `FrontendId` without changing the built-in `InputFormat` enum, validate the returned IR, enforce input limits, set `metadata.input_format` and preserve the custom format in `MathwrightError::Frontend`. Registered frontends appear in `capabilities().inputs`.
- **Render backend plugin:** implement `RenderBackend` from `mathwright-render` with `begin`, `glyph`, `rule`, `path` and `finish`, then call `render_scene` with the Scene, `FontSet` and `RenderOptions`. The driver validates the Scene and glyph ids before dispatching primitives and honors resolved and current-color modes.
- **Built-in frontends:** continue to implement the `Frontend` trait with a fixed `InputFormat` and publish version, profile and capability metadata.
- **Font providers:** `MathFontProvider` defines metrics, coverage and outlines for custom font sources.
- **Host bindings:** wrap the facade or C ABI for a language or runtime and report real capabilities, features and deviations.

Static plugins are trusted compile-time code.
They must be deterministic, respect `InputLimits`, map custom syntax into existing canonical Math IR and fill source map entries for every span-bearing node.

## Verification

The shared conformance corpus checks cross-frontend equivalence, Scene determinism, renderer goldens and host smoke tests.
Adding a host requires a passing build, a smoke test that exercises version check, layout, inspection, limits and render, documented capabilities and entries in CI and the host matrix.
