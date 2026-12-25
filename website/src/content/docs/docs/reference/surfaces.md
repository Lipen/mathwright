---
title: "Surfaces reference"
description: "Mathwright ships one core engine and adapters that share one canonical operation contract."
---

Mathwright ships one core engine and several adapters.
Every adapter lays out through `mathwright-core` and implements the same canonical operations, formats, limits, diagnostics and defaults.
The internal Scene is a backend seam, while [`trace/1`](../scene-format/) is the public editor geometry contract.

## Crates

| Crate | Type | Artifact |
|---|---|---|
| `mathwright-contract` | Rust library | Shared version constants, public schema identifiers and canonical operation list |
| `mathwright` | Thin Rust facade | Re-exports core, font, scene and optional render APIs |
| `mathwright-ir` | Rust library | Canonical Math IR, diagnostics, source map, validation and JSON |
| `mathwright-input` | Rust library | `Frontend`, `NamedFrontend` plugin contract, TeX, AST JSON, MathML, UnicodeMath, Typst math and OMML adapters |
| `mathwright-model` | Rust library | Public virtual model, block geometry, font metrics and fonts reports |
| `mathwright-core` | Rust library | Frontend integration, layout engine, limits profiles, cache, inspection filters, measurements, trace, verification and MathML |
| `mathwright-agent` | Rust library | Agent envelopes, artifact metadata and SHA-256, capabilities assembly and shared render operation with optional backends |
| `mathwright-font` | Rust library | Font parsing, cmap, MATH tables, text font fallback chain and Harfrust shaping |
| `mathwright-fontgen` | Tool crate | Independent JSON oracle generator |
| `mathwright-render` | Rust library | `RenderBackend` plugin contract, color modes, driver and `draw-commands/1` |
| `mathwright-pdf` | Rust library | Path-only and optional text-layer PDF backend |
| `mathwright-svg` | Rust library and CLI binary | Path-only SVG backend |
| `mathwright-raster` | Rust library | tiny-skia raster backend and PNG output |
| `mathwright-viewer` | Desktop binary | `eframe` viewer with SVG, PNG and PDF export |
| `mathwright-cli` | CLI and test crate | `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `verify`, `hash`, `golden`, `verify-font`, `corpus`, `report` |
| `mathwright-mcp` | Stdio MCP host | Thin JSON-RPC adapter exposing the same agent operations over stdio |
| `mathwright-ffi` | C ABI and optional Android JNI | `libmathwright_ffi`, `include/mathwright.h` and JNI exports behind `--features jni` |
| `mathwright-wasm` | WebAssembly | `MathwrightEngine` for browsers and npm package `@mathwright/wasm` |
| `mathwright-ohos` | OHOS N-API | `libmathwright_ohos.so` and HAR |
| `mathwright-node` | Node.js N-API | npm package `@mathwright/core`, five platform packages and bridge `mathwright` |

## Canonical operation matrix

Every host exposes the operations below or declares an explicit deviation in `capabilities.deviations`.
`capabilities.operations` is assembled from the same operation registry as the actual surface.
Convenience methods use `tex` by default, and `auto` is selected only by an explicit value.
C ABI takes an explicit format string, with `mw_request_options_init` setting `"tex"`.
All hosts accept UTF-8 strings or bytes, apply the same `Limits` semantics and return warnings with the operation result.

| Operation | Semantics |
|---|---|
| `version` | Report engine version and build identity |
| `abiVersion` | Report the numeric C ABI version where the host wraps C ABI |
| `capabilities` | Return `capabilities/1` with schemas, inputs, outputs, operations, features, limits, profiles, thread model and deviations |
| `registerFont` | Register a math font and return its id |
| `registerTextFont` | Register a text font for `\text{}` and return its id |
| `setDefaultMathFont` | Select the default math font id |
| `setDefaultTextFont` | Select the default text font id and remove it from the fallback chain |
| `addTextFontFallback` | Append a text font to the ordered fallback chain |
| `setTextFontFallbacks` | Replace the text fallback chain with an ordered id list |
| `clearTextFontFallbacks` | Clear the explicit text fallback chain |
| `fonts` | Return the compact `fonts/1` report with roles, chain positions, fingerprints and coverage |
| `setPreamble` | Compile and atomically replace or clear the engine-scoped TeX preamble |
| `requestPreamble` | Pass a request-scoped TeX preamble in request options without changing engine state or clearing the cache |
| `getLimits`, `setLimits`, `defaultLimits`, `resetLimits` | Read, replace, read defaults and reset the 16-field `Limits` snapshot |
| `limitsProfiles` | Expose the `default`, `untrusted` and `editor` profiles |
| `parse` | Parse any input format to `ParsedInput` with schema version, source map and diagnostics |
| `validate` | Validate input without layout and return a deterministic diagnostic list |
| `inspect` | Return IR, virtual model, font metrics and diagnostics with optional section, depth, limit and offset filter |
| `measure` | Return `measurements/1` with `em` units, `baseline`, `ink_bounds` and `layout_fingerprint` |
| `layout` | Lay out input into an owned Scene and return metrics with warnings |
| `sceneMetrics`, `sceneWarnings` | Read Scene metrics in `em` and warnings attached to that Scene |
| `sceneToCommands` | Convert a Scene to `draw-commands/1` with units, paint, precision, viewport and cull options |
| `renderSvg` | Render a Scene to SVG with current-color or resolved color mode |
| `renderRgba` | Render a Scene to RGBA with full raster metadata and resolved colors |
| `renderMathMl` | Render input to MathML Core with warnings |
| `trace`, `sceneHitTest`, `sceneSelectionRects` | Build `trace/1`, hit-test scene-space points and compute highlight rectangles |
| `clearCache` | Clear cached layouts |
| `dispose` | Release a host handle where the runtime needs explicit disposal |
| `sceneSerialize`, `sceneDeserialize` | Experimental internal Scene helpers with no payload portability |
| `renderPdf` | Feature-gated vector PDF output where the host compiles the PDF backend |

Host extensions such as OHOS `renderRgbaAsync` and `renderPngDataUri`, Android `BitmapHelper` and `FontLoader`, JVM and Apple path-based font registration and Node `Buffer` PDF output appear in `capabilities.features`.
Every extension that changes observable behavior is also listed in `capabilities.deviations` with reason and impact.

## CLI commands

| Command | Purpose |
|---|---|
| `version` | Print engine version, build hash and schema versions |
| `capabilities` | Print host capabilities as JSON |
| `parse` | Parse input into canonical Math IR with source map and diagnostics |
| `validate` | Validate input without layout |
| `inspect` | Inspect IR, virtual model, metrics, coverage and diagnostics with filters |
| `measure` | Measure layout geometry without rendering |
| `render` | Render to SVG, PNG, PDF, RGBA, `draw-commands/1`, MathML or experimental Scene |
| `verify` | Verify a file or corpus for expected errors and deterministic output |
| `hash` | Hash one standard artifact with SHA-256 |
| `golden` | Assert Scene JSON and SVG snapshots with insta, or print a scene hash |
| `corpus` | Lay out all corpus formulas and print statistics |
| `verify-font` | Report font coverage and optionally compare subset fonts over the corpus |
| `report` | Generate an HTML contact sheet with inline SVG for the corpus |

Agent commands accept `--json` for the [`agent-response/1`](../agent-surface/) envelope and shared limit flags.
Input commands accept `--format` defaulting to `tex` and `--preamble <FILE>` for bounded TeX macro definitions.
`--profile default|untrusted|editor` applies a limits profile before individual limit flags.
Useful `render` flags are `--format`, `--preamble`, `--inspect`, `--display`, `--size`, `--color`, `--svg`, `--png`, `--pdf`, `--rgba`, `--commands`, `--mathml`, `--scene`, `--json` and `--font`.
Passing no output flag and no `--json` prints SVG to stdout.
`inspect` accepts `--section`, `--depth`, `--limit` and `--offset` for the `document`, `model`, `font_metrics` and `diagnostics` sections.
`verify` accepts `--file`, `--corpus`, `--format`, `--display` and `--expect-error`.
`golden` accepts `--update`, `--hash`, `--font` and `--dir`.
`corpus` accepts `--font`, `--dir` and `--parallel`.
`verify-font` accepts `--json`, `--corpus` and `--reference`.
`report` accepts `--font`, `--dir`, `--out`, `--size` and `--limit`.

## Agent surface and MCP

The `mathwright-agent` crate owns `ResponseEnvelope`, `Artifact`, `ArtifactKind`, `EngineInfo`, capabilities assembly and the shared render operation.
Its `svg`, `pdf`, `raster` and `render` features enable only the requested render backends, while the crate builds without any render backend for envelope and capability use.
The thin `mathwright` facade re-exports backend-independent helpers from `mathwright-core`: `InspectionFilter`, `filter_inspection`, `PixelMeasurements`, `scale_measurements`, `VerifyReport` and `verify_bytes`.
Those helpers require no render backend and remain available under `mathwright` with `default-features = false`.
The CLI and `mathwright-mcp` call the same agent operations and emit the same JSON envelope.
The MCP host speaks JSON-RPC over stdio, exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify`, defaults formula tools to `tex` and the `untrusted` limits profile, and confines file paths to the working directory or `MATHWRIGHT_MCP_ROOT`.
Published JSON schemas live in `website/assets/schemas/` and are staged to `/docs/reference/schemas/`, and are listed in the [agent surface reference](../agent-surface/).

## C ABI

The generated header `include/mathwright.h` is the source of truth and the full contract lives in the [C API reference](../c-api/).
`MW_ABI_VERSION` is `1` for the 0.6.0 baseline, and 0.5.0 prebuilt libraries used the same ABI number and SONAME as a preview.
Hosts and consumers check `mw_version_string()` or capabilities `engine_version` and `schemas` for 0.6.0 compatibility.
The C ABI exposes explicit operations with append-only option structs and init functions:
`mw_limits_init`, `mw_engine_options_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init`, `mw_draw_options_init` and `mw_trace_filter_init`.
Requests use `mw_request_options_t` with explicit format, optional request-scoped preamble and optional complete limits override.
There is no engine-wide warning queue, layout warnings belong to the Scene through `mw_scene_warnings_json`, and MathML warnings return through `mw_engine_render_mathml`'s optional warnings buffer.
Font fallback chain operations, `mw_engine_fonts_json`, limits profiles, filtered inspect, `mw_scene_trace_json`, `mw_scene_hit_test`, `mw_scene_selection_rects` and `mw_draw_options_t` are part of the 0.6.0 surface.
`mw_scene_serialize` and `mw_scene_deserialize` remain experimental with no payload portability.
`mw_render_options_init` defaults to SVG `currentColor`, while raster requires resolved colors and returns full RGBA metadata.
PDF is absent from C ABI and capabilities reflects compiled outputs truthfully.

## PDF API

`mathwright-pdf` exposes `PdfOptions`, `PdfBackend` and `render_pdf(scene, fonts, options) -> Result<Vec<u8>, MathwrightError>`.
`PdfOptions` fields are `pt_per_em`, `padding_pt`, `default_color`, `background`, `page_size`, `title`, `precision_digits` and `text`.
The page wraps the formula when `page_size` is `None` and uses a fixed MediaBox otherwise.
PDF requires resolved colors and does not accept `currentColor`.
`PdfBackend` implements `RenderBackend`, so it shares glyph outline transformation and validation with SVG and raster backends.
The facade re-exports the API under the `pdf` feature, enabled by default.

## Rust API

`Engine` owns font registration, limits, preamble, layout cache and request operations.
`Engine::layout` and `Engine::layout_request` return `LayoutOutput` with Scene, virtual model, diagnostics and warnings attached to the layout result.
`Engine::parse_request`, `validate_request`, `inspect_request`, `measure_request` and `render_mathml_request` share shared request options with format, display, request-scoped preamble and optional limits override.
`Engine::add_text_font_fallback`, `set_text_font_fallbacks`, `clear_text_font_fallbacks` and `fonts_report` manage text fallback and the `fonts/1` report.
`Engine::trace`, `hit_test` and `selection_rects` build `trace/1` and editor selection data without changing layout.
`LimitsProfile` and `Limits::for_profile` back the named profiles, and `set_limits_profile` updates engine limits and clears the cache.
`LayoutOutput` exposes warnings per result instead of an engine-wide warning queue.

## JVM API

The Java 22+ host lives in `java/` and wraps the C ABI through the Foreign Function and Memory API.
The public classes are also callable from Kotlin/JVM with the same jar.
The package is `org.mathwright`, and the Gradle JAR includes Java classes, the platform native library, licenses and the host README.
The loader resolves `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` and the classpath resource `org/mathwright/native/<platform>/<library>` in that order.
The host checks the native version against the expected engine version and exposes `version()` and `abiVersion()`.

- `new MathwrightEngine()` and `new MathwrightEngine(EngineOptions)` create an engine, and `MathwrightEngine` implements `AutoCloseable`.
- `registerFont(name, bytes)` and `registerFont(name, Path)` register math fonts, `registerTextFont` registers text fonts, and `setDefaultMathFont` and `setDefaultTextFont` select defaults.
- `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage the text fallback chain and report.
- `parse`, `validate`, `inspect` and `measure` accept input, `InputFormat`, `RequestOptions` or `InspectOptions`, default to TeX, and return JSON strings with `schema_version`.
- `layout` and `layoutInput` return an owned `MathwrightScene` with `metrics`, `itemCount`, `serialize`, `warningsJson`, `traceJson`, `hitTest`, `selectionRects`, `renderSvg`, `renderRgba` and `toCommands`.
- `renderSvg`, `renderRgba`, `renderBitmap`, `sceneToCommands` and `renderMathml` are convenience methods with shared render options.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `limitsForProfile` and `clearCache` expose the C ABI limits contract.
- `setPreamble` compiles and atomically replaces or clears the engine-scoped TeX preamble, and request options carry request-scoped preambles.
- Native failures throw checked `MathwrightException` with the shared numeric code, kind, diagnostic code, stage, local UTF-16 `offset` and `span`, `byteSpan`, format, path, details JSON, line, column, typed limit and glyph fields and message.

The supported CI matrix is Linux x64, macOS arm64 and Windows x64.

## Apple Swift API

The Apple host lives in `apple/` and is a Swift 5.9 package for macOS 12+ and iOS 15+.
The package combines a binary XCFramework target `CMathwrightFFI`, built from `mathwright-ffi` by `apple/scripts/build-xcframework.sh`, with the Swift wrapper target `Mathwright`.
The host checks the native version and exposes `version()` and `abiVersion()`.

- `MathwrightEngine(options:)` creates an engine, while `close()` and `deinit` release the native handle.
- `registerFont` and `registerTextFont` accept `Data` or `URL`, `setDefaultMathFont` and `setDefaultTextFont` select defaults, and `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks`, `fontsJson()` and `fonts()` manage fallback and reporting.
- `parse`, `validate`, `inspect` and `measure` accept `String`, `Data`, a format string defaulting to `tex` or `RequestOptions`, and return decoded results with schema-driven payloads.
- `layout` and `layoutInput` return an owned `MathwrightScene` with `metrics`, `itemCount`, `serialize(format:)`, `warningsJson`, `warnings()`, `traceJson`, `trace`, `hitTest`, `selectionRects`, `renderSvg`, `renderRgba` and `sceneToCommands`.
- `renderSvg`, `renderRgba` and `sceneToCommands` are convenience methods over layout, and `renderMathml` returns MathML with warnings.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `clearCache` and `setPreamble` expose the shared engine state.
- `DrawCommands` decodes the snake_case `draw-commands/1` schema with `stroke_width`.
- `RgbaImage` owns straight or premultiplied RGBA8 bytes with pixel format and color space metadata, and `makeCGImage()` builds a sRGB `CGImage`.
- Native failures throw `MathwrightError` with shared `ErrorCode`, kind, diagnostic code, stage, format, local `offset` and `span`, `byteSpan`, path, details JSON, line, column, typed limit and glyph fields and message.

The supported slices are macOS arm64 and x86_64, iOS device arm64 and iOS Simulator arm64 and x86_64.
CI runs `swift test` on macOS arm64 and x86_64 and builds the iOS device and Simulator package targets.

## Android API

The Android host lives in `android/` and builds an AAR for `arm64-v8a` and `x86_64` with JNI exports from `mathwright-ffi` feature `jni`.
The package is `org.mathwright.android` and the AAR includes classes, JNI libraries, manifest, README, licenses and version metadata.
The version is read from the workspace `Cargo.toml`, and capabilities report host `android-jni`.

- `new MathwrightEngine()` and `new MathwrightEngine(EngineOptions)` create an engine, and `MathwrightEngine` and `MathwrightScene` implement `AutoCloseable`.
- `registerFont`, `registerTextFont`, `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` configure fonts and reporting.
- `parse`, `validate`, `inspect` and `measure` accept input, `InputFormat`, `RequestOptions` or `InspectOptions`, default to TeX, and return JSON strings.
- `capabilities()` returns a `Capabilities` object with the raw `capabilities/1` JSON, host `android-jni`, outputs, operations, limits profiles, thread model and deviations.
- `renderBitmap` renders straight to an `ARGB_8888` Android `Bitmap`.
- `layout` and `layoutInput` return an owned `MathwrightScene` with metrics, serialization, warnings, trace, hit-testing, selection, SVG, RGBA and draw commands.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `limitsForProfile` and `clearCache` expose the C ABI limits contract.
- `setPreamble` compiles and atomically replaces or clears the engine-scoped TeX preamble, and request options carry request-scoped preambles.
- `RgbaImage` carries RGBA with explicit metadata, `BitmapHelper.toBitmap` returns an `ARGB_8888` bitmap, and `FontLoader` reads assets, files and paths.
- Native failures throw checked `MathwrightException` with shared code, kind, diagnostic code, stage, local UTF-16 `offset` and `span`, `byteSpan`, format, path, details JSON, line, column, typed limit and glyph fields and message.

Local JVM unit tests and instrumented emulator smoke tests cover the API, and CI builds and verifies the AAR.

## WebAssembly API

`MathwrightEngine` is a wasm-bindgen class with typed TypeScript declarations for its results and options.
Convenience options default `format` to `tex`, and `auto` is explicit.

- `new MathwrightEngine({ cacheEntries? })` creates an engine, while `limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose the full limits contract.
- `registerFont(name, bytes)` and `registerTextFont(name, bytes)` return font ids and select them as defaults when none is set.
- `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage font roles, fallback and reporting.
- `setPreamble(preamble)` compiles and atomically replaces or clears the engine-scoped TeX preamble, and request options accept a request-scoped `preamble` and partial `limits`.
- `capabilities()` returns the decoded `capabilities/1` document.
- `parse`, `inspect`, `measure` and `validate` accept `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `omml` or explicit `auto`, and return typed objects with `schema_version`.
- `layout(input, opts)` returns `{ width, ascent, descent, warnings }` in `em`.
- `sceneToCommands` returns `draw-commands/1` with `schema_version`, `units`, `paint`, `stroke_width` and optional `px_per_em`.
- `renderSvg`, `renderRgba` and `renderMathMl` return results with warnings, and SVG defaults to `currentColor` unless a resolved color is requested.
- `renderRgba` returns full metadata: `width`, `height`, `row_stride`, `pixel_format`, `color_space`, `premultiplied` and `data`.
- `renderPdf` returns a `Uint8Array` containing a vector PDF document.
- `trace`, `hitTest` and `selectionRects` expose `trace/1` and editor selection helpers.
- `clearCache()` clears the layout cache.

The module also exports `version()` and `abiVersion()`, and errors carry local UTF-16 `offset` and `span` plus `byte_span`.
Commands items use `d`, `fill`, `stroke` and `stroke_width`.

## OpenHarmony API

The ArkTS entry point `ohos/index.ets` wraps the N-API module `mathwright_ohos`.
Exports are `MathwrightEngine`, `parseMathwrightError`, `abiVersion` and a default export.

- `new MathwrightEngine({ cacheEntries? })` creates a native engine, while `limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose the full limits contract.
- `registerFont` and `registerTextFont` register fonts, `setDefaultMathFont` and `setDefaultTextFont` select defaults, and `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage fallback and reporting.
- `setPreamble` compiles and atomically replaces or clears the engine-scoped TeX preamble, and request options accept request-scoped `preamble` and partial `limits`.
- `capabilities()` returns the decoded capabilities document with outputs, operations, features, limits, profiles and deviations.
- `parse`, `inspect`, `measure` and `validate` expose the shared contract as typed objects with local UTF-16 spans and `byte_span`.
- `layout` returns metrics with warnings, and `sceneToCommands` returns `draw-commands/1` with `units`, `paint` and `stroke_width`.
- `renderSvg`, `renderMathMl` and `renderRgba` return results with warnings.
- `renderRgbaAsync` runs rendering on a worker thread, and `renderPngDataUri` returns a base64 PNG data URI.
- `trace`, `hitTest` and `selectionRects` expose `trace/1` and editor selection helpers.
- `clearCache()` clears the layout cache, and `dispose()` releases the native handle without unloading the library.

OHOS declares deviation `platform = "ohos"`, `capability = "async-cancel"`.
Cancellation of `renderRgbaAsync` before it starts rejects with a host-local `MathwrightError` where `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"` and `hostLocal = true`.
Common status 12 remains `io`.
`parseMathwrightError(error)` reads the structured properties `{ status, kind, code, stage, message, offset?, span?, byte_span?, format?, path?, details? }`.
`abiVersion()` returns the native ABI version.

## Node.js N-API API

The `mathwright-node` crate builds the native addon with `@napi-rs/cli` and publishes it as `@mathwright/core`.
The package ships `index.js`, `index.d.ts`, generated `binding.cjs` and a README, while the native `index.node` binaries live in the five `@mathwright/core-<platform>` packages.
The unscoped package `mathwright` re-exports the same surface.
The host checks the native version against the expected engine version.
It is separate from the OpenHarmony N-API adapter and throws JS `Error` instances named `MathwrightError` with structured fields and local UTF-16 `offset` and `span` plus `byte_span`.

- `new MathwrightEngine({ cacheEntries? })` creates an engine, while `limits()`, `setLimits()`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose limits.
- `registerFont` and `registerTextFont` accept `Buffer` or `Uint8Array`, and `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage fonts.
- `setPreamble(preamble)` manages the engine preamble, and request options accept a request-scoped `preamble` and partial `limits`.
- `capabilities()` returns the host capabilities document.
- `parse`, `inspect`, `measure` and `validate` default to `tex` and return typed values with `schema_version`.
- `layout` returns metrics with warnings, while `sceneToCommands` emits `draw-commands/1` snake_case fields.
- `renderSvg`, `renderRgba`, `renderMathMl` and `renderPdf` return results with warnings, and SVG defaults to `currentColor`.
- `trace`, `hitTest` and `selectionRects` expose `trace/1` and selection helpers.
- `index.d.ts` declares typed interfaces for capabilities, diagnostics, Math IR, measurements, validation, trace, fonts and draw commands.
- `clearCache()` clears the layout cache.

The module also exports `version()`, `abiVersion()` and `parseMathwrightError(error)`.

## npm packages

| Package | Contents |
|---|---|
| `@mathwright/core` | Node.js loader, `index.js`, `index.d.ts`, generated `binding.cjs` and README, with optional platform dependencies in the release manifest |
| `@mathwright/core-linux-x64-gnu` | `index.node` for Linux x64 glibc |
| `@mathwright/core-linux-arm64-gnu` | `index.node` for Linux arm64 glibc |
| `@mathwright/core-darwin-x64` | `index.node` for macOS x64 |
| `@mathwright/core-darwin-arm64` | `index.node` for macOS arm64 |
| `@mathwright/core-win32-x64-msvc` | `index.node` for Windows x64 MSVC |
| `@mathwright/wasm` | Generated WASM module, `.wasm` binary, declarations and README |
| `mathwright` | Unscoped bridge that re-exports `@mathwright/core` |

See [Publish npm packages](../../contributing/publish-npm/) for trusted publishing and release order.
