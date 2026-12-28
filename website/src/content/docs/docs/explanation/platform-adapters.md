---
title: "Platform adapters"
description: "One core engine behind thin adapters: the shared contract every Mathwright host exposes."
---

Mathwright keeps parsing, layout, fonts and rendering in one core. Every adapter wraps that core and exposes the same formats, defaults, limits and error codes, even when the host API differs.

The browser is one host, not a separate engine. Android, Apple and OpenHarmony applications link the core as a native library, web pages use the WASM package, and servers embed the Rust facade, C ABI or CLI.

<div class="mw-native-showcase">
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>AAR</span></div>
        <span class="mw-phone__kicker">Android · Kotlin</span>
        <img src="/mathwright/assets/examples/fraction-root-v2.svg" alt="Formula rendered by the Android native host" />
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
    <p>Android, Apple and OpenHarmony hosts link the Rust core into the app, bundle an OpenType MATH font and expose platform image APIs such as Bitmap, CGImage, PixelMap and ImageSpan. They keep the same Math IR, limits and numeric error codes as the CLI and browser host.</p>
  </div>
  <div class="mw-native-note">
    <h3>Browser option</h3>
    <p>For web-first apps, <code>@mathwright/wasm</code> runs the same engine inside the browser. Native apps can avoid a WebView and JavaScript bridge without giving up shared formats, limits or errors.</p>
  </div>
</div>

## Host matrix

| Host | Transport | Outputs and surface | CI |
|---|---|---|---|
| Rust API | Facade crate | SVG, PDF, PNG, RGBA, `draw-commands/1`, MathML, fonts, limits, profiles and request options | workspace tests |
| CLI | Native binary and WASI | SVG, PDF, PNG, RGBA, `draw-commands/1`, JSON, MathML, profiles and preamble | golden corpus, wasmtime hash, agent CLI tests |
| MCP host | `mathwright-mcp` stdio JSON-RPC | Shared agent operations, `untrusted` default profile and envelopes | protocol tests |
| C ABI | `mathwright-ffi` | SVG, RGBA, `draw-commands/1`, MathML, fonts, limits, profiles and JSON operations | C smoke and header check |
| C++ | Header-only wrapper over C ABI | RAII types and exceptions over the same operations | CMake and Meson smoke projects |
| WASM browser | `@mathwright/wasm` from `mathwright-wasm` | SVG, PDF, RGBA, `draw-commands/1`, MathML, fonts, limits and JSON operations | headless Chrome and size gate |
| Node.js WASM | `mathwright-wasm` nodejs target | SVG, PDF, RGBA, `draw-commands/1`, MathML, fonts, limits and JSON operations | Node smoke |
| Node.js N-API | `@mathwright/core` from `mathwright-node` | SVG, PDF, RGBA, `draw-commands/1`, MathML, fonts, limits and JSON operations | Node smoke and package checks |
| OpenHarmony | `mathwright-ohos` N-API and HAR | SVG, PNG, RGBA, `draw-commands/1`, MathML, fonts, limits, async and data-URI helpers | cross build, symbol check and HAR |
| JVM | Java 22+ FFM over C ABI | SVG, RGBA, `draw-commands/1`, MathML, fonts, limits and JSON operations | JVM smoke on Linux, macOS and Windows |
| Apple | Swift package over C ABI | SVG, RGBA, `draw-commands/1`, MathML, fonts, limits and JSON operations | Swift tests and iOS builds |
| Android | JNI over C ABI and AAR | SVG, RGBA, `draw-commands/1`, MathML, fonts, limits and JSON operations | unit tests, AAR checks and emulator smoke |

## Capabilities contract

Every host exposes `capabilities` and returns a versioned JSON document with schema [`capabilities/1`](../../reference/schemas/). The document contains the host identifier, engine version, public schema versions, input formats with `<format>/1` versions and profiles, available outputs, active limits, the `default` and `untrusted` profiles, thread model and determinism flag.

Public `schemas` lists only public contracts. Internal Scene and layout versions stay internal. Host-specific helpers such as OHOS async rendering or Android Bitmap conversion remain host-local and do not change this document.

## Shared semantics

- **Defaults and formats:** Convenience APIs default to `tex`, and `auto` is used only when selected explicitly. Results report the selected format.
- **Diagnostics and offsets:** Errors and warnings share `code`, `stage`, `severity`, `message`, `span`, `line`, `column`, `format`, `path` and `details`. Wire and C ABI offsets are UTF-8 bytes. JavaScript and OpenHarmony expose local UTF-16 `span` and UTF-8 `byte_span`, while JVM, Android and Swift expose local spans plus `byteSpan`.
- **Warnings and fonts:** Warnings return with the operation result. Fonts have explicit `math` and `text` roles. `\text{}` uses an ordered text fallback chain per HarfRust cluster, while math glyphs are strict. `fonts/1` describes roles, metrics, coverage and fallback positions.
- **Ownership and threading:** Engines own registered font bytes and return owned buffers or typed arrays. One handle serializes calls internally while independent engines run in parallel. Panics never cross C ABI, N-API or JNI boundaries.
- **Errors and limits:** All hosts use the same numeric error codes, limits fields and profiles, and zero is a literal limit. Request overrides are validated per call and never mutate engine state.
- **Preamble:** Every host exposes engine-scoped `setPreamble` and request-scoped preamble options. Preambles affect only TeX input, and request-scoped preambles do not clear the cache.

## Static plugins

Extensions are linked at compile time through narrow Rust traits.

- **Frontend plugin:** implement `NamedFrontend` from `mathwright-input` and register it with `Engine::register_frontend`. Custom format ids appear in `capabilities().inputs`, while built-in format names stay reserved.
- **Render backend plugin:** implement `RenderBackend` from `mathwright-render` and call `render_scene` with the Scene, font set and render options.
- **Font provider:** `MathFontProvider` supplies metrics, coverage and outlines for custom font sources.
- **Host binding:** wrap the facade or C ABI and report real outputs, limits, profiles and schemas in `capabilities/1`.

Static plugins are trusted code, must be deterministic, must respect `InputLimits` and must provide source map entries for every span-bearing node.

## Host guides

- **Native apps:** [Android](../../how-to/embed-on-android/), [Apple](../../how-to/embed-on-apple/), [OpenHarmony](../../how-to/embed-on-openharmony/).
- **Services and desktops:** [Rust](../../how-to/embed-in-rust/), [C ABI](../../how-to/embed-via-c-abi/), [C++](../../how-to/embed-in-cpp/), [JVM](../../how-to/embed-in-jvm/), [Desktop viewer](../../how-to/use-desktop-viewer/).
- **Web and Node.js:** [Render on the web](../../how-to/render-on-the-web/).
- **Paragraph layout:** [Compose formulas inside paragraphs](../../how-to/compose-formulas-in-paragraphs/).

## Verification

The shared corpus checks cross-frontend equivalence, Scene determinism, renderer goldens and host smoke tests. Adding a host requires a passing build, smoke coverage of version, layout, inspection, limits and rendering, documented capabilities and entries in the host matrix and CI.
