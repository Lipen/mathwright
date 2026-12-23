---
title: "Surfaces reference"
description: "Mathwright ships one core engine and several adapters."
---

Mathwright ships one core engine and several adapters.
Every adapter lays out through `mathwright-core` and paints the same [`Scene`](../scene-format/).

## Crates

| Crate | Type | Artifact |
|---|---|---|
| `mathwright` | Thin Rust facade | Re-exports core, font, scene and optional render APIs |
| `mathwright-ir` | Rust library | Canonical Math IR, diagnostics, source map, validation and JSON |
| `mathwright-input` | Rust library | `Frontend`, `NamedFrontend` plugin contract, TeX, AST JSON, MathML, UnicodeMath, Typst math and OMML adapters, loss model |
| `mathwright-model` | Rust library | Public virtual model, block geometry and font metrics report |
| `mathwright-core` | Rust library | Frontend integration, layout engine, limits, cache, inspection filters, measurements, verification and MathML |
| `mathwright-agent` | Rust library | Agent envelopes, artifact metadata and SHA-256, capabilities assembly and shared render operation with optional backends |
| `mathwright-font` | Rust library | Font parsing, cmap, MATH tables, shaped text |
| `mathwright-fontgen` | Tool crate | Independent JSON oracle generator |
| `mathwright-render` | Rust library | `RenderBackend` plugin contract, driver and `scene_to_commands` |
| `mathwright-pdf` | Rust library | Path-only vector PDF backend |
| `mathwright-svg` | Rust library and CLI binary | Path-only SVG backend |
| `mathwright-raster` | Rust library | tiny-skia raster backend and PNG output |
| `mathwright-viewer` | Desktop binary | `eframe` viewer with SVG, PNG and PDF export |
| `mathwright-cli` | CLI and test crate | `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `verify`, `hash`, `golden`, `verify-font`, `corpus`, `report` |
| `mathwright-mcp` | Stdio MCP host | Thin JSON-RPC adapter exposing the same agent operations over stdio |
| `mathwright-ffi` | C ABI and optional Android JNI | `libmathwright_ffi`, `include/mathwright.h` and JNI exports behind `--features jni` |
| `mathwright-wasm` | WebAssembly | `MathwrightEngine` for browsers and npm package `@mathwright/wasm` |
| `mathwright-ohos` | OHOS N-API | `libmathwright_ohos.so` and HAR |
| `mathwright-node` | Node.js N-API | npm package `@mathwright/core`, five platform packages and bridge `mathwright` |

## CLI commands

| Command | Purpose |
|---|---|
| `version` | Print engine version, build hash and schema versions |
| `capabilities` | Print host capabilities as JSON |
| `parse` | Parse input into canonical Math IR with source map and diagnostics |
| `validate` | Validate input without layout |
| `inspect` | Inspect IR, virtual model, metrics, coverage and diagnostics with filters |
| `measure` | Measure layout geometry without rendering |
| `render` | Render to SVG, PNG, PDF, RGBA, Canvas commands, MathML or Scene |
| `verify` | Verify a file or corpus for expected errors and deterministic output |
| `hash` | Hash one standard artifact with SHA-256 |
| `golden` | Assert Scene JSON and SVG snapshots with insta, or print a scene hash |
| `corpus` | Lay out all corpus formulas and print statistics |
| `verify-font` | Report font coverage and optionally compare subset fonts over the corpus |
| `report` | Generate an HTML contact sheet with inline SVG for the corpus |

Agent commands accept `--json` for the [`agent-response/1`](../agent-surface/) envelope and shared limit flags.
Input commands accept `--preamble <FILE>` for bounded TeX macro definitions.
Useful `render` flags are `--format`, `--preamble`, `--inspect`, `--display`, `--size`, `--color`, `--svg`, `--png`, `--pdf`, `--rgba`, `--commands`, `--mathml`, `--scene`, `--json` and `--font`.
Passing no output flag and no `--json` prints SVG to stdout. `inspect` accepts `--section`, `--depth`, `--limit` and `--offset`. `verify` accepts `--file`, `--corpus`, `--format`, `--display` and `--expect-error`. `golden` accepts `--update`, `--hash`, `--font` and `--dir`. `corpus` accepts `--font`, `--dir` and `--parallel`. `verify-font` accepts `--json`, `--corpus` and `--reference`. `report` accepts `--font`, `--dir`, `--out`, `--size` and `--limit`.

## Agent surface and MCP

The `mathwright-agent` crate owns `ResponseEnvelope`, `Artifact`, `ArtifactKind`, `EngineInfo`, `capabilities_for_host` and the shared `render_artifacts` operation.
Its `svg`, `pdf`, `raster` and `render` features enable only the requested render backends, while the crate builds without any render backend for envelope and capability use.
The thin `mathwright` facade re-exports backend-independent helpers from `mathwright-core`: `InspectionFilter`, `filter_inspection`, `PixelMeasurements`, `scale_measurements`, `VerifyReport` and `verify_bytes`.
Those helpers require no render backend and remain available under `mathwright` with `default-features = false`.
The CLI and `mathwright-mcp` call the same agent operations and emit the same JSON envelope.
The MCP host speaks JSON-RPC over stdio, exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify`, and confines file paths to the working directory or `MATHWRIGHT_MCP_ROOT`.
Published JSON schemas live in `website/assets/schemas/` and are staged to `/docs/reference/schemas/`, and are listed in the [agent surface reference](../agent-surface/).

## C ABI functions

The generated header `include/mathwright.h` is the source of truth.
Core groups are engine lifecycle, font registration, layout, Scene query, SVG render, RGBA render, capabilities and format-neutral parse, inspect, measure and validate JSON.

- `mw_abi_version()` and `mw_version_string()` report versions.
- `mw_engine_create(opts, out)` returns a status code and writes the handle to `out`. `mw_engine_options_t` carries `struct_size`, `abi_version`, `max_cache_entries` and `flags`.
- `mw_engine_clear_cache(engine)` clears cached layouts. `mw_engine_get_limits` and `mw_engine_set_limits` read and replace `mw_limits_t`, while `mw_engine_default_limits` and `mw_engine_reset_limits` expose compiled defaults.
- `mw_engine_set_preamble(engine, source, len)` compiles and atomically replaces the active TeX preamble, while an empty source or `NULL` with `len == 0` clears it.
- `mw_engine_register_font` and `mw_engine_register_text_font` copy font bytes, and `mw_engine_set_default_math_font`/`mw_engine_set_default_text_font` select defaults.
- `mw_engine_layout_input(engine, format, input, len, opts, out_scene)` lays out non-empty bytes in any input format, while `mw_engine_render_mathml` returns MathML Core markup through `mw_buffer_t`.
- `mw_engine_take_warnings_json(engine, out_buffer)` returns and clears warnings from the last layout or MathML call.
- `mw_engine_capabilities_json(engine, out_json, out_len)` returns the host capabilities document.
- `mw_engine_parse_json`, `mw_engine_inspect_json`, `mw_engine_measure_json` and `mw_engine_validate_json` accept a format identifier and return JSON.
- `mw_scene_metrics`, `mw_scene_item_count`, `mw_scene_serialize`, `mw_scene_deserialize` and `mw_scene_to_commands` inspect or move Scenes.
- `mw_render_svg(scene, opts, out_buffer)` returns SVG bytes through `mw_buffer_t`, and `mw_render_rgba(scene, opts, out_image)` returns straight RGBA through `mw_image_t`.
- `mw_buf_free(data, len)` releases owned buffers with the exact returned length, and `mw_last_error_info()` returns the structured thread-local error snapshot.

Option structs begin with `struct_size` and are append-only for forward compatibility. `mw_render_options_t` carries `px_per_em`, `rgba_color` as `0xRRGGBBAA`, flags and a pixel viewport rectangle.

## PDF API

`mathwright-pdf` exposes `PdfOptions`, `PdfBackend` and `render_pdf(scene, fonts, options) -> Result<Vec<u8>, MathwrightError>`.
`PdfOptions` fields are `pt_per_em`, `padding_pt`, `default_color`, `background`, `page_size`, `title` and `precision_digits`.
The page wraps the formula when `page_size` is `None` and uses a fixed MediaBox otherwise.
`PdfBackend` implements `RenderBackend`, so it shares glyph outline transformation and validation with SVG and raster backends.
The facade re-exports the API under the `pdf` feature, enabled by default.

## JVM API

The Java 22+ host lives in `java/` and wraps the C ABI through the Foreign Function and Memory API.
The public classes are also callable from Kotlin/JVM with the same jar.
The package is `org.mathwright`; the Gradle JAR includes Java classes, the platform native library, licenses and the host README.
The loader resolves `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` and the classpath resource `org/mathwright/native/<platform>/<library>` in that order.

- `new MathwrightEngine()` and `new MathwrightEngine(EngineOptions)` create an engine; `MathwrightEngine` implements `AutoCloseable`.
- `registerFont(name, bytes)` and `registerFont(name, Path)` register math fonts, `registerTextFont(name, bytes|Path)` registers a text font, and `setDefaultMathFont`/`setDefaultTextFont` select defaults.
- `parse`, `validate`, `inspect` and `measure` accept input plus an `InputFormat` enum value, defaulting to `TEX`, and return JSON strings; `capabilities()` returns the [`capabilities/1`](../schemas/) JSON string.
- `layout(tex, LayoutOptions)` returns an owned `MathwrightScene` with `metrics`, `itemCount`, `serialize`, `renderSvg`, `renderRgba` and `toCommands`, while `layoutInput(InputFormat, input, LayoutOptions)` handles every input format.
- `renderSvg`, `renderRgba` and `sceneToCommands` are convenience methods over a TeX layout.
- `limits()`, `setLimits(Limits)` and `clearCache()` expose the C ABI limits snapshot and cache control.
- `setPreamble(String)` compiles and atomically replaces or clears the active TeX preamble, and `renderMathml` and `takeWarningsJson` expose MathML and layout warnings.
- Native failures throw checked `MathwrightException` with the shared numeric code, kind, diagnosticCode, nullable offset, non-null stage, optional format, path, detailsJson and message; load failures throw `MathwrightLoadException`.

The host has no JNI or JNA transport and does not claim PDF or PNG output in this slice.
The supported CI matrix is Linux x64, macOS arm64 and Windows x64.

## Apple Swift API

The Apple host lives in `apple/` and is a Swift 5.9 package for macOS 12+ and iOS 15+.
The package combines a binary XCFramework target `CMathwrightFFI`, built from `mathwright-ffi` by `apple/scripts/build-xcframework.sh`, with the Swift wrapper target `Mathwright`.

- `MathwrightEngine(options:)` creates an engine; `close()` and `deinit` release the native handle.
- `registerFont(name:data:)` and `registerFont(name:url:)` copy math font bytes, `registerTextFont(name:data:)` registers a text font, and `setDefaultMathFont`/`setDefaultTextFont` select defaults.
- `parse`, `validate`, `inspect` and `measure` accept `String` or `Data` with an explicit format or nil for `auto`, and return decoded `ParseResult`, `ValidationReport`, `Inspection` and `Measurements` values; `capabilities()` returns decoded `Capabilities`.
- `ParseResult` and `Inspection` expose typed documents, diagnostics and losses, while schema-driven payloads such as expression nodes, model blocks and font metrics decode into `JSONValue`.
- `renderSvg`, `renderRgba` and `sceneToCommands` return owned Swift values, and `sceneToCommands` decodes `DrawCommands` with `strokeWidth` fields.
- `layout(_:options:)` returns an owned `MathwrightScene` with `metrics()`, `itemCount()`, `serialize(format:)`, `renderSvg`, `renderRgba` and `sceneToCommands`, `layoutInput(_:format:options:)` handles every input format, and `deserializeScene(_:)` reads postcard or JSON Scenes.
- `renderSvg`, `renderRgba` and `sceneToCommands` are convenience methods over a TeX layout.
- `limits()`, `setLimits(_:)` and `clearCache()` expose the C ABI limits snapshot and cache control.
- `setPreamble(_:)` compiles and atomically replaces or clears the active TeX preamble, and `renderMathml`, `takeWarningsJson()`, `defaultLimits()` and `resetLimits()` expose MathML, warnings and compiled defaults.
- `RgbaImage` owns straight RGBA8 bytes with explicit `RgbaPixelFormat.straightRGBA8` and `RgbaColorSpace.sRGB` metadata; `makeCGImage()` builds a straight-alpha sRGB `CGImage` through CoreGraphics without UIKit.
- Native failures throw `MathwrightError` with the shared numeric `ErrorCode`, kind, diagnosticCode, stage, optional format, offset, path, detailsJson, line, column, command, limit, glyph and context fields, and native message.

The supported slices are macOS arm64 and x86_64, iOS device arm64 and iOS Simulator arm64 and x86_64.
CI runs `swift test` on macOS arm64 and x86_64 and builds the iOS device and Simulator package targets.
The host is statically linked through the XCFramework, has no Swift-side engine or parser, and does not claim PDF or PNG output in this slice.

## Android API

The Android host lives in `android/` and builds an AAR for `arm64-v8a` and `x86_64` with JNI exports from `mathwright-ffi` feature `jni`.
The package is `org.mathwright.android` and the AAR includes classes, JNI libraries, manifest, README, licenses and version metadata.
The version is read from the workspace `Cargo.toml`.

- `new MathwrightEngine()` and `new MathwrightEngine(EngineOptions)` create an engine, and `MathwrightEngine` and `MathwrightScene` implement `AutoCloseable`.
- `registerFont(name, bytes)`, `registerFont(name, File)`, `registerFont(name, AssetManager, path)` and `setDefaultMathFont(id)` configure math fonts, while `registerTextFont` and `setDefaultTextFont` configure text fonts.
- `parse`, `validate`, `inspect` and `measure` accept input plus an `InputFormat` enum value, defaulting to `TEX`, and return JSON strings.
- `capabilities()` returns `Capabilities` with the raw `capabilities/1` JSON, host `android-jni`, outputs `svg`, `rgba`, `canvas-commands`, `scene` and `mathml`, and an empty deviations list.
- `renderBitmap(tex, LayoutOptions, RenderOptions)` renders straight to an `ARGB_8888` Android `Bitmap`.
- `layout(tex, LayoutOptions)` returns an owned `MathwrightScene` with `metrics`, `itemCount`, `serialize`, `renderSvg`, `renderRgba` and `toCommands`, while `layoutInput(InputFormat, input, LayoutOptions)` handles every input format.
- `renderSvg`, `renderRgba` and `sceneToCommands` are convenience methods over a TeX layout.
- `limits()`, `setLimits(Limits)` and `clearCache()` expose the C ABI limits snapshot and cache control.
- `setPreamble(String)` compiles and atomically replaces or clears the active TeX preamble, and `renderMathml` and `takeWarningsJson` expose MathML and layout warnings.
- `RgbaImage` carries straight RGBA with positive dimensions, `BitmapHelper.toBitmap` returns an `ARGB_8888` bitmap, and `FontLoader` reads assets, files and paths.
- Native failures throw checked `MathwrightException` with the shared numeric code, kind, diagnosticCode, nullable offset, non-null stage, optional format, path, detailsJson and message, while load failures throw `MathwrightLoadException`.

The host does not claim PDF or PNG output because the C ABI does not export those operations. MathML output is available through `renderMathml`.
Local JVM unit tests and instrumented emulator smoke tests cover the API, and CI builds and verifies the AAR.

## WebAssembly API

`MathwrightEngine` is a wasm-bindgen class with typed TypeScript declarations for its results and options.

- `new MathwrightEngine({ cacheEntries? })` creates an engine with optional cache limits.
- `registerFont(name, bytes)` returns a font id and selects it as default when none is set.
- `registerTextFont(name, bytes)` returns a text font id and selects it as default when none is set.
- `setDefaultMathFont(id)` and `setDefaultTextFont(id)` select defaults.
- `setPreamble(preamble)` compiles and atomically replaces or clears the active TeX preamble.
- `capabilities()` returns the decoded host capabilities document.
- `parse(input, format?, opts?)`, `inspect(input, format?, opts?)`, `measure(input, format?, opts?)` and `validate(input, format?)` accept `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `omml` or `auto`, defaulting to `auto` for parsing and `tex` for rendering.
- `layout(input, { display, format, color? })` returns `{ width, ascent, descent }` in `em`.
- `sceneToCommands(input, { display, format, color? }, pxPerEm)` returns `{ schemaVersion, width, height, pxPerEm, ascent, descent, items }`.
- `renderSvg(input, { display, format, color? }, pxPerEm)` returns a complete SVG string.
- `renderRgba(input, { display, format, color? }, pxPerEm)` returns `{ width, height, data }` with an `ArrayBuffer` of straight RGBA bytes.
- `renderMathMl(input, opts?)` returns MathML Core markup.
- `renderPdf(input, { display, format, color? }, ptPerEm)` returns a `Uint8Array` containing a vector PDF document.
- `renderMathMl(input, { display, format })` returns a MathML Core `<math>` string.
- `clearCache()` clears the layout cache.
Render options accept `color` as a CSS hex string and `format` with values `tex`, `typst-math`, `unicodemath`, `mathml`, `omml`, `ast-json` or `auto`, defaulting to `tex`.

The module also exports `version()` returning the crate version.
Commands items have `d`, `fill`, `stroke` and optional `strokeWidth`.

## OpenHarmony API

The ArkTS entry point `ohos/index.ets` wraps the N-API module `mathwright_ohos`.
Exports are `MathwrightEngine`, `parseMathwrightError`, `abiVersion` and a default export.

- `new MathwrightEngine({ cacheEntries? })` creates a native engine.
- `registerFont(name, bytes)` registers a font and returns its id and selects it as default when none is set.
- `registerTextFont(name, bytes)` registers a text font for `\text{}` shaping.
- `setDefaultMathFont(id)` and `setDefaultTextFont(id)` select defaults.
- `setPreamble(preamble)` compiles and atomically replaces or clears the active TeX preamble.
- `capabilities()` returns the decoded capabilities document.
- `parse(input, format?, opts)`, `inspect(input, format?, opts)`, `measure(input, format?, opts)` and `validate(input, format?)` expose the shared contract as typed objects instead of JSON strings.
- `layout(input, { display?, format?, color? })` returns `{ width, ascent, descent }`.
- `sceneToCommands(input, opts, pxPerEm)` returns pixel-space draw commands with `strokeWidth`.
- `renderSvg(input, opts, pxPerEm)` returns an SVG string.
- `renderMathMl(input, opts)` returns a MathML Core `<math>` string.
- `renderRgba(input, opts, pxPerEm)` returns `{ width, height, data: Uint8Array }`.
- `renderRgbaAsync(input, opts, pxPerEm)` runs rendering on a worker thread.
- `renderPngDataUri(input, opts, pxPerEm)` returns a base64 PNG data URI.
- `clearCache()` clears the layout cache, and `dispose()` releases the native handle without unloading the library.

`parseMathwrightError(error)` reads the structured JS error properties `{ status, kind, code, stage, message, offset?, span?, format?, path?, details? }` and keeps a fallback for legacy `MW:<code>:...` messages. `abiVersion()` returns the native ABI version.

## Node.js N-API API

The `mathwright-node` crate builds the native addon with `@napi-rs/cli` and publishes it as `@mathwright/core`.
The package ships `index.js`, `index.d.ts`, generated `binding.cjs` and a README, while the native `index.node` binaries live in the five `@mathwright/core-<platform>` packages.
The unscoped package `mathwright` re-exports the same surface.
Install with `npm install mathwright` or `npm install @mathwright/core`.
It is separate from the OpenHarmony N-API adapter and throws JS `Error` instances named `MathwrightError` with structured `status`, `kind`, `code` and `stage` properties, and exports `parseMathwrightError(error)`.

- `new MathwrightEngine({ cacheEntries? })` creates an engine.
- `registerFont(name, bytes)` and `registerTextFont(name, bytes)` accept `Buffer` or `Uint8Array`.
- `setDefaultMathFont(id)` and `setDefaultTextFont(id)` select defaults.
- `setPreamble(preamble)` compiles and atomically replaces or clears the active TeX preamble.
- `capabilities()` returns the host capabilities document.
- `parse`, `inspect`, `measure` and `validate` accept input, optional format and display options and return typed `ParseResult`, `Inspection`, `Measurements` and `ValidationReport` values.
- `layout`, `sceneToCommands`, `renderSvg`, `renderMathMl`, `renderRgba` and `renderPdf` accept `{ display, format, color }` options, defaulting to `tex` for rendering and `auto` for parsing.
- `index.d.ts` declares typed interfaces for capabilities, diagnostics, losses, Math IR, measurements, validation and draw commands.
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
