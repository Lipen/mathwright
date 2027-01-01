---
title: "Surfaces reference"
description: "Mathwright ships one core engine and adapters that share one canonical contract."
---

Mathwright ships one core engine and several adapters.
Every adapter lays out through `mathwright-core` and implements the same formats, limits, diagnostics and defaults.
The internal Scene is a backend seam.

## Crates

| Crate | Type | Artifact |
|---|---|---|
| `mathwright-contract` | Rust library | Shared version constants and public schema identifiers |
| `mathwright` | Thin Rust facade | Re-exports core, font, scene and optional render APIs |
| `mathwright-ir` | Rust library | Canonical Math IR, diagnostics, source map, validation and JSON |
| `mathwright-input` | Rust library | `Frontend`, `NamedFrontend` plugin contract, TeX, AST JSON, MathML, UnicodeMath, AsciiMath, Typst math and OMML adapters |
| `mathwright-model` | Rust library | Public virtual model, block geometry and fonts report |
| `mathwright-core` | Rust library | Frontend integration, layout engine, limits profiles, cache, inspection filters, measurements, verification, inline fragments, MathML and TeX/UnicodeMath/OMML text export |
| `mathwright-speech` | Rust library | Neutral `speech/1` plan from Math IR and optional basic English renderer |
| `mathwright-agent` | Rust library | Agent envelopes, artifact metadata and SHA-256, capabilities assembly and shared render operation with optional backends |
| `mathwright-font` | Rust library | Font parsing, cmap, MATH tables, text font fallback chain and HarfRust shaping |
| `mathwright-fontgen` | Tool crate | Independent JSON oracle generator |
| `mathwright-render` | Rust library | `RenderBackend` plugin contract, color modes, driver and `draw-commands/1` |
| `mathwright-pdf` | Rust library | Path-only and optional text-layer PDF backend |
| `mathwright-svg` | Rust library | Path-only SVG backend |
| `mathwright-raster` | Rust library | tiny-skia raster backend and PNG output |
| `mathwright-viewer` | Desktop binary | `eframe` viewer with SVG, PNG and PDF export |
| `mathwright-cli` | CLI and test crate | `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `fragments`, `render`, `export`, `speech`, `verify`, `hash`, `golden`, `verify-font`, `corpus`, `report` |
| `mathwright-mcp` | Stdio MCP host | Thin JSON-RPC adapter exposing the same agent operations over stdio |
| `mathwright-ffi` | C ABI and optional Android JNI | `libmathwright_ffi`, `include/mathwright.h` and JNI exports behind `--features jni` |
| `mathwright-wasm` | WebAssembly | `MathwrightEngine`, npm package `@mathwright/wasm`, the `<mathwright-formula>` element at `@mathwright/wasm/element` and the Node SSR helper at `@mathwright/wasm/ssr` |
| `mathwright-ohos` | OHOS N-API | `libmathwright_ohos.so` and HAR |
| `mathwright-node` | Node.js N-API | npm package `@mathwright/core`, five platform packages and bridge `mathwright` |

The list mixes small contract crates with concrete implementations and host adapters.
The [architecture explanation](../../explanation/architecture/) describes the contract and implementation split and the document, selection and OCR boundaries that stay in host layers.

## Shared host surface

The table below summarizes the shared surface that adapters provide through their idiomatic API.
Convenience methods use `tex` by default, and `auto` is selected only by an explicit value.
Text export and speech rows note their host coverage explicitly.
C ABI takes an explicit format string, with `mw_request_options_init` setting `"tex"`.
All hosts accept UTF-8 strings or bytes, apply the same `Limits` semantics and return warnings with the operation result.

| Operation | Semantics |
|---|---|
| `version` | Report engine version and build identity |
| `abiVersion` | Report the numeric C ABI version where the host wraps C ABI |
| `capabilities` | Return `capabilities/1` with schemas, inputs, outputs, limits, profiles, thread model and determinism |
| `registerFont` | Register a math font and return its id |
| `registerTextFont` | Register a text font for `\text{}` and return its id |
| `setDefaultMathFont` | Select the default math font id |
| `setDefaultTextFont` | Select the default text font id and remove it from the fallback chain |
| `addTextFontFallback` | Append a text font to the ordered fallback chain |
| `setTextFontFallbacks` | Replace the text fallback chain with an ordered id list |
| `clearTextFontFallbacks` | Clear the explicit text fallback chain |
| `fonts` | Return the `fonts/1` report with roles, chain positions, fingerprints, metrics and coverage |
| `setPreamble` | Compile and atomically replace or clear the engine-scoped TeX preamble |
| `requestPreamble` | Pass a request-scoped TeX preamble in request options without changing engine state or clearing the cache |
| `getLimits`, `setLimits`, `defaultLimits`, `resetLimits` | Read, replace, read defaults and reset the 16-field `Limits` snapshot |
| `limitsProfiles` | Expose the `default` and `untrusted` profiles |
| `parse` | Parse any input format to `ParsedInput` with schema version, source map and diagnostics |
| `validate` | Validate input without layout and return a deterministic diagnostic list |
| `inspect` | Return IR, virtual model, the font report and diagnostics with optional section, depth, limit and offset filter |
| `measure` | Return `measurements/1` with `em` units, `baseline`, `ink_bounds` and `layout_fingerprint` |
| `inlineFragments` | Return `inline-fragments/1` with self-contained breakable root-row fragments, gaps and break priorities |
| `layout` | Lay out input into an owned Scene and return metrics with warnings |
| `sceneMetrics`, `sceneWarnings` | Read Scene metrics in `em` and warnings attached to that Scene |
| `sceneToCommands` | Convert a Scene to `draw-commands/1` with units, paint, precision, viewport and cull options |
| `renderSvg` | Render a Scene to SVG with current-color or resolved color mode |
| `renderRgba` | Render a Scene to RGBA with full raster metadata and resolved colors |
| `renderMathMl` | Render input to MathML Core with warnings |
| `exportText` | Export any input to canonical TeX, UnicodeMath or OMML with losses and warnings; CLI uses `export` |
| `speech` | Build the neutral `speech/1` plan and basic English speech text; exposed by CLI, Node, OHOS, C ABI, C++, JVM, Android and Apple |
| `clearCache` | Clear cached layouts |
| `dispose` | Release a host handle where the runtime needs explicit disposal |
| `sceneSerialize`, `sceneDeserialize` | Internal Scene helpers with no payload portability |
| `renderPdf` | Feature-gated vector PDF output where the host compiles the PDF backend |

Host extensions such as OHOS `renderRgbaAsync` and `renderPngDataUri`, Android `BitmapHelper` and `FontLoader`, JVM and Apple path-based font registration and Node `Buffer` PDF output stay host-local.
They do not add entries to `capabilities/1`, and they do not change shared artifact bytes for the core operations.

### Host-controlled formula placeholder

A host-controlled formula placeholder composes existing operations instead of introducing a new payload schema.
Call `measure` or `sceneMetrics` for `measurements/1`, then call `sceneToCommands` with `units = em` and `paint = theme` for `draw-commands/1`.
The two payloads agree on `width`, `ascent` and `descent`, and `measurements.baseline` equals `measurements.ascent`.
Paint-time draw items contain only path data and paint fields and need no math font or MATH parser.
See the [paragraph composition guide](../../how-to/compose-formulas-in-paragraphs/).

## CLI commands

| Command | Purpose |
|---|---|
| `version` | Print engine version, build hash and schema versions |
| `capabilities` | Print host capabilities as JSON |
| `parse` | Parse input into canonical Math IR with source map and diagnostics |
| `validate` | Validate input without layout |
| `inspect` | Inspect IR, virtual model, metrics, coverage and diagnostics with filters |
| `measure` | Measure layout geometry without rendering |
| `fragments` | Return breakable inline fragments with gaps and break priorities |
| `render` | Render to SVG, PNG, PDF, RGBA, `draw-commands/1`, MathML or internal Scene serialization |
| `export` | Export parsed input to deterministic TeX, UnicodeMath or OMML text with explicit losses |
| `verify` | Verify a file or corpus for expected errors and deterministic output |
| `hash` | Hash one standard artifact with SHA-256 |
| `golden` | Assert Scene JSON and SVG snapshots with insta, or print a scene hash |
| `corpus` | Lay out all corpus formulas and print statistics |
| `verify-font` | Report font coverage and optionally compare subset fonts over the corpus |
| `report` | Generate an HTML contact sheet with inline SVG for the corpus |

Agent commands accept `--json` for the [`agent-response/1`](../agent-surface/) envelope and shared limit flags.
Input commands accept `--format` defaulting to `tex` and `--preamble <FILE>` for bounded TeX macro definitions.
`export` accepts `--from` as an alias of `--format`, `--to tex|unicodemath|omml`, `--display` and `--json` with `text`, `format` and `losses` in the result.
`speech` prints basic English speech text by default and returns `text` plus the validated `speech/1` `document` with `--json`.
`--profile default|untrusted` applies a limits profile before individual limit flags.
Useful `render` flags are `--format`, `--preamble`, `--inspect`, `--display`, `--size`, `--color`, `--svg`, `--png`, `--pdf`, `--rgba`, `--commands`, `--mathml`, `--scene`, `--json` and `--font`.
Passing no output flag and no `--json` prints SVG to stdout.
`inspect` accepts `--section`, `--depth`, `--limit` and `--offset` for the `document`, `model`, `fonts` and `diagnostics` sections.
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
The MCP host speaks JSON-RPC over stdio, exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `fragments`, `render`, `hash` and `verify`, defaults formula tools to `tex` and the `untrusted` limits profile, and confines file paths to `MATHWRIGHT_MCP_ROOT`, or to the process working directory when that variable is unset.
Published JSON schemas live in `website/assets/schemas/` and are staged to `/docs/reference/schemas/`, and are listed in the [agent surface reference](../agent-surface/).

## C ABI

The generated header `include/mathwright.h` is the source of truth and the full contract lives in the [C API reference](../c-api/).
`MW_ABI_VERSION` is `1` for the 0.6.0 baseline, and 0.5.0 prebuilt libraries used the same ABI number and SONAME as a preview.
Hosts and consumers check `mw_version_string()` or capabilities `engine_version` and `schemas` for 0.6.0 compatibility.
The C ABI exposes explicit operations with append-only option structs and init functions:
`mw_limits_init`, `mw_engine_options_init`, `mw_request_options_init`, `mw_inspection_filter_init`, `mw_render_options_init` and `mw_draw_options_init`.
Requests use `mw_request_options_t` with explicit format, optional request-scoped preamble and optional complete limits override. Layout-producing operations also read `wrap_width` and `wrap_align` for opt-in display row wrapping, while non-layout operations reject wrap settings.
There is no engine-wide warning queue, layout warnings belong to the Scene through `mw_scene_warnings_json`, and MathML warnings return through `mw_engine_render_mathml`'s optional warnings buffer.
`mw_engine_export_text_json` exports any input to `tex`, `unicodemath` or `omml` and returns `{ text, format, losses, warnings }`; C++, JVM, Android and Apple wrappers expose the same operation.
`mw_engine_source_regions_json` lays out any input and returns `{ width, ascent, descent, warnings, regions }` with UTF-8 byte spans and absolute `em` bounds; C++, JVM, Android and Apple wrappers expose the same operation.
`mw_engine_inline_fragments_json` returns `inline-fragments/1` JSON with self-contained breakable root-row fragments, gaps and break priorities; C++, JVM, Android and Apple wrappers expose `inline_fragments_json` or `inlineFragments`.
Font fallback chain operations, `mw_engine_fonts_json`, limits profiles, filtered inspect and `mw_draw_options_t` are part of the 0.6.0 surface.
`mw_scene_serialize` and `mw_scene_deserialize` remain internal helpers with no payload portability.
`mw_render_options_init` defaults to SVG `currentColor`, while raster requires resolved colors and returns full RGBA metadata.
PDF is absent from C ABI and capabilities reflects compiled outputs truthfully.

## PDF API

`mathwright-pdf` exposes `PdfOptions`, `PdfBackend` and `render_pdf(scene, fonts, options) -> Result<Vec<u8>, MathwrightError>`.
`PdfOptions` fields are `pt_per_em`, `padding_pt`, `default_color`, `background`, `page_size`, `title`, `precision_digits` and `text`.
The page wraps the formula when `page_size` is `None` and uses a fixed MediaBox otherwise.
PDF requires resolved colors and does not accept `currentColor`.
`PdfBackend` implements `RenderBackend`, so it shares glyph outline transformation and validation with SVG and raster backends.
The facade re-exports the API under the `pdf` feature, enabled by default.
`PdfTextMode::PathOnly` emits vector paths only.
`PdfTextMode::Text` adds Type3 glyph procedures and `ToUnicode` from `Scene.text_runs` for browser selection and copy.
The backend renders one formula to one page, while a document PDF writer composes pages, reading order, tags and selection across formulas and prose.

## Rust API

`Engine` owns font registration, limits, preamble, layout cache and request operations.
`Engine::layout` and `Engine::layout_request` return `LayoutOutput` with Scene, virtual model, diagnostics and warnings attached to the layout result.
`Engine::layout_partial` and `Engine::layout_partial_request` provide opt-in layout for unfinished `tex` and `typst-math` input and return `PartialLayoutOutput` with `complete` and `incomplete` markers.
`Engine::layout_inline_fragments_request` returns `InlineFragments` with self-contained breakable root-row fragments, gaps and priorities; the free function `layout_inline_fragments` works from a parsed document and `FontSet`.
The facade re-exports `PartialLayoutOutput` and `IncompletePart`.
`Engine::parse_request` and `validate_request` take `RequestOptions` with format, display, request-scoped preamble and optional limits override. `Engine::layout_request`, `inspect_request`, `measure_request` and `layout_partial_request` take `LayoutRequestOptions`, which adds `WrapOptions` with width in hundredths of an `em` and centered or left alignment.
`Engine::add_text_font_fallback`, `set_text_font_fallbacks`, `clear_text_font_fallbacks` and `fonts_report` manage text fallback and the `fonts/1` report.
`LimitsProfile` and `Limits::for_profile` provide the named profiles, and `set_limits_profile` updates engine limits and clears the cache.
`LayoutOutput` exposes warnings per result instead of an engine-wide warning queue.
`to_tex_document`, `to_unicode_math_document` and `to_omml_document` export `MathIrDocument` to deterministic `TextExport` values with `text`, `format` and explicit `losses`. The facade re-exports all three writers and the `TextExport`, `TextExportFormat`, `TextExportOptions` and `TextExportLoss` types.

## Speech API

`mathwright-speech` converts any valid `MathIrDocument` into the neutral `speech/1` tree through `to_speech_document`.
`SpeechDocument` carries `NodeId`, source spans, semantic roles and normalized binomial, set-builder, absolute-value, brace, boxed, cancelled and grid nodes.
The `speech/1` schema lives in `website/assets/schemas/speech-1.json` and `SPEECH_SCHEMA_VERSION`.
The optional `speech` feature on the `mathwright` facade re-exports the speech crate, including `to_english_text` as a basic reference renderer.
`speech/1` is a semantic plan for speech output, while audio synthesis belongs to the host.
The optional `english` feature adds a small deterministic text renderer, while TTS, locale selection and external engines such as SRE or MathCAT are host adapters.
CLI `speech`, Node `speech(input, opts)`, OHOS `speech(input, opts)`, C ABI `mw_engine_speech_json` and the C++, JVM, Android and Apple wrappers expose both the `speech/1` document and basic English text; WASM does not include speech by default.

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
- `layout` and `layoutInput` return an owned `MathwrightScene` with `metrics`, `itemCount`, `serialize`, `warningsJson`, `renderSvg`, `renderRgba` and `toCommands`.
- `renderSvg`, `renderRgba`, `renderBitmap`, `sceneToCommands` and `renderMathml` are convenience methods with shared render options.
- `exportText(target, input, options)` returns canonical TeX, UnicodeMath or OMML JSON with losses and warnings.
- `speech(input, options)` returns `{ text, document, warnings }` with the neutral `speech/1` plan and basic English text.
- `sourceRegions(input, options)` returns absolute source regions JSON with UTF-8 byte spans and `em` bounds.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `limitsForProfile` and `clearCache` expose the C ABI limits contract.
- `setPreamble` compiles and atomically replaces or clears the engine-scoped TeX preamble, and request options carry request-scoped preambles.
- Native failures throw checked `MathwrightException` with `status`, `code`, `stage`, spans, `format`, `path`, a details map, `line`, `column` and message.

The supported CI matrix is Linux x64, macOS arm64 and Windows x64.

## Apple Swift API

The Apple host lives in `apple/` and is a Swift 5.9 package for macOS 12+ and iOS 15+.
The package combines a binary XCFramework target `CMathwrightFFI`, built from `mathwright-ffi` by `apple/scripts/build-xcframework.sh`, with the Swift wrapper target `Mathwright`.
The host checks the native version and exposes `version()` and `abiVersion()`.

- `MathwrightEngine(options:)` creates an engine, while `close()` and `deinit` release the native handle.
- `registerFont` and `registerTextFont` accept `Data` or `URL`, `setDefaultMathFont` and `setDefaultTextFont` select defaults, and `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks`, `fontsJson()` and `fonts()` manage fallback and reporting.
- `parse`, `validate`, `inspect` and `measure` accept `String`, `Data`, a format string defaulting to `tex` or `RequestOptions`, and return decoded results with schema-driven payloads.
- `layout` and `layoutInput` return an owned `MathwrightScene` with `metrics`, `itemCount`, `serialize(format:)`, `warningsJson`, `warnings()`, `renderSvg`, `renderRgba` and `sceneToCommands`.
- `renderSvg`, `renderRgba` and `sceneToCommands` are convenience methods over layout, and `renderMathml` returns MathML with warnings.
- `exportText(input, target, options)` returns a decoded `TextExportResult` with canonical text, `losses` and `warnings`.
- `speech(input, options)` returns a decoded `SpeechResult` with `text`, the `speech/1` `document` and `warnings`.
- `sourceRegions(input, options)` returns a decoded `SourceRegionsResult` with `em` metrics, warnings and UTF-8 byte spans.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `clearCache` and `setPreamble` expose the shared engine state.
- `DrawCommands` decodes the snake_case `draw-commands/1` schema with `stroke_width`.
- `RgbaImage` owns straight or premultiplied RGBA8 bytes with pixel format and color space metadata, and `makeCGImage()` builds a sRGB `CGImage`.
- Native failures throw `MathwrightError` with `status`, `code`, `stage`, spans, `format`, `path`, `details` and message.

The supported slices are macOS arm64 and x86_64, iOS device arm64 and iOS Simulator arm64 and x86_64.
CI runs `swift test` on macOS arm64 and x86_64 and builds the iOS device and Simulator package targets.

## Android API

The Android host lives in `android/` and builds an AAR for `arm64-v8a` and `x86_64` with JNI exports from `mathwright-ffi` feature `jni`.
The package is `org.mathwright.android` and the AAR includes classes, JNI libraries, manifest, README, licenses and version metadata.
The version is read from the workspace `Cargo.toml`, and capabilities report host `android-jni`.

- `new MathwrightEngine()` and `new MathwrightEngine(EngineOptions)` create an engine, and `MathwrightEngine` and `MathwrightScene` implement `AutoCloseable`.
- `registerFont`, `registerTextFont`, `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` configure fonts and reporting.
- `parse`, `validate`, `inspect` and `measure` accept input, `InputFormat`, `RequestOptions` or `InspectOptions`, default to TeX, and return JSON strings.
- `capabilities()` returns a `Capabilities` object with the raw `capabilities/1` JSON, host `android-jni`, outputs, limits profiles, thread model and determinism flag.
- `renderBitmap` renders straight to an `ARGB_8888` Android `Bitmap`.
- `exportText(target, input, options)` returns canonical TeX, UnicodeMath or OMML JSON with losses and warnings.
- `speech(input, options)` returns `{ text, document, warnings }` with the neutral `speech/1` plan and basic English text.
- `sourceRegions(input, options)` returns absolute source regions JSON with UTF-8 byte spans and `em` bounds.
- `layout` and `layoutInput` return an owned `MathwrightScene` with metrics, serialization, warnings, SVG, RGBA and draw commands.
- `limits`, `setLimits`, `defaultLimits`, `resetLimits`, `setLimitsProfile`, `limitsForProfile` and `clearCache` expose the C ABI limits contract.
- `setPreamble` compiles and atomically replaces or clears the engine-scoped TeX preamble, and request options carry request-scoped preambles.
- `RgbaImage` carries RGBA with explicit metadata, `BitmapHelper.toBitmap` returns an `ARGB_8888` bitmap, and `FontLoader` reads assets, files and paths.
- Native failures throw checked `MathwrightException` with `status`, `code`, `stage`, spans, `format`, `path`, a details map, `line`, `column` and message.

The optional `mathwright-compose` AAR adds `MathBlock`, inline `MathText` and `MathEditor` over the base host and keeps Compose dependencies out of the base AAR.
Local JVM unit tests and instrumented emulator smoke tests cover the API, and CI builds and verifies the AAR.

## WebAssembly API

`MathwrightEngine` is a wasm-bindgen class with typed TypeScript declarations for its results and options.
Convenience options default `format` to `tex`, and `auto` is explicit.

- `new MathwrightEngine({ cacheEntries? })` creates an engine, while `limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose the full limits contract.
- `registerFont(name, bytes)` and `registerTextFont(name, bytes)` return font ids and select them as defaults when none is set.
- `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage font roles, fallback and reporting.
- `setPreamble(preamble)` compiles and atomically replaces or clears the engine-scoped TeX preamble, and request options accept a request-scoped `preamble` and partial `limits`.
- `capabilities()` returns the decoded `capabilities/1` document.
- `parse`, `inspect`, `measure` and `validate` accept `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` or explicit `auto`, and return typed objects with `schema_version`.
- `layout(input, opts)` returns `{ width, ascent, descent, warnings }` in `em`.
- `layoutPartial(input, opts)` and `renderSvgPartial(input, opts, pxPerEm)` provide opt-in partial layout and SVG for unfinished `tex` and `typst-math` input, with `complete` and `incomplete` markers carrying UTF-16 `span` and UTF-8 `byte_span`. `renderSvgPartial` also returns `width`, `ascent` and `descent` in `em`.
- `sourceRegions(input, opts)` returns opt-in absolute source regions with `block_id`, `ir_node`, `role`, `depth`, UTF-16 `span`, UTF-8 `byte_span` and `bounds` in scene `em`.
- `exportText(input, target, opts)` accepts `tex`, `unicodemath` or `omml` and returns `{ text, format, losses, warnings }` for any input format.
- `<mathwright-formula>` exposes `.source`, `getMathML()`, `getTeX()`, `streaming`, `selectable`, `copy`, `sourceSync`, `appendSource(chunk)`, `finishStreaming()`, `getIncomplete()`, `getSourceRegions()`, `highlightSource(span)`, `measure()`, `fit`, `wrapWidth`, `wrapAlign` and an optional `aria-label`, and renders SVG inside a shadow root. Display formulas scroll horizontally by default, `fit="scale"` shrinks them to the container width, `wrap-width` opts into greedy root row line breaking with `display`, `wrap-align` selects centered or left-aligned wrapped lines, and inline formulas remain width-fitted.
- Streaming mode renders unfinished `tex` and `typst-math` prefixes through partial layout and `finishStreaming()` performs the strict final render.
- The opt-in `selectable` layer adds an `aria-hidden` transparent span with canonical TeX after a strict render, `copy="source"` and `copy="unicodemath"` choose other layer content, and `renderFormulaHtml` can emit the same layer for SSR.
- The opt-in `source-sync` mode adds a transparent SVG overlay and emits `mathwright-source-hover` and `mathwright-source-pick` events with absolute source regions; `getSourceRegions()` exposes the region list and `highlightSource()` highlights a source span.
- SVG from source input carries the root source in `<title>` and `aria-label` when available.
- `renderFormulaSvg` from `@mathwright/wasm/ssr` returns `{ svg, mathml, tex, measurements, warnings }`.
- `sceneToCommands` returns `draw-commands/1` with `schema_version`, `units`, `paint`, `stroke_width` and optional `px_per_em`.
- `renderSvg`, `renderRgba` and `renderMathMl` return results with warnings, and SVG defaults to `currentColor` unless a resolved color is requested.
- `renderRgba` returns full metadata: `width`, `height`, `row_stride`, `pixel_format`, `color_space`, `premultiplied` and `data`.
- `renderPdf` returns a `Uint8Array` containing a vector PDF document.
- `clearCache()` clears the layout cache.

The module also exports `version()` and `abiVersion()`, and errors carry `span` and `byte_span` objects plus a `details` object.
Commands items use `d`, `fill`, `stroke` and `stroke_width`.

## OpenHarmony API

The ArkTS entry point `ohos/index.ets` wraps the N-API module `mathwright_ohos`.
Exports are `MathwrightEngine`, `parseMathwrightError`, `version`, `abiVersion` and a default export.

- `new MathwrightEngine({ cacheEntries? })` creates a native engine, while `limits()`, `setLimits(limits)`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose the full limits contract.
- `registerFont` and `registerTextFont` register fonts, `setDefaultMathFont` and `setDefaultTextFont` select defaults, and `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage fallback and reporting.
- `setPreamble` compiles and atomically replaces or clears the engine-scoped TeX preamble, and request options accept request-scoped `preamble` and partial `limits`.
- `capabilities()` returns the decoded capabilities document with inputs, outputs, limits, profiles, thread model and determinism.
- `parse`, `inspect`, `measure` and `validate` expose the shared contract as typed objects with local UTF-16 spans and `byte_span`.
- `layout` returns metrics with warnings, and `sceneToCommands` returns `draw-commands/1` with `units`, `paint` and `stroke_width`.
- `renderSvg`, `renderMathMl` and `renderRgba` return results with warnings.
- `exportText(input, target, opts)` returns `{ text, format, losses, warnings }` for canonical TeX, UnicodeMath or OMML text, and `speech(input, opts)` returns `{ text, document, warnings }` with a `speech/1` plan and basic English text.
- `renderRgbaAsync` runs rendering on a worker thread, and `renderPngDataUri` returns `{ dataUri, warnings }` with a base64 PNG data URI.
- `clearCache()` clears the layout cache, and `dispose()` clears caches while the native library stays loaded for the process.

Cancellation of `renderRgbaAsync` before it starts rejects with a host-local `MathwrightError` where `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"`.
OHOS capabilities report the same fields as other hosts.
Common status 12 remains `io`.
`parseMathwrightError(error)` reads the structured properties `{ status, kind, code, stage, message, line, column, span?, byte_span?, format?, path?, details? }`.
`abiVersion()` returns the native ABI version.

## Node.js N-API API

The `mathwright-node` crate builds the native addon with `@napi-rs/cli` and publishes it as `@mathwright/core`.
The package ships `index.js`, `index.d.ts`, generated `binding.cjs` and a README, while the native `index.node` binaries live in the five `@mathwright/core-<platform>` packages.
The unscoped package `mathwright` re-exports the same surface.
The host checks the native version against the expected engine version.
It is separate from the OpenHarmony N-API adapter and throws JS `Error` instances named `MathwrightError` with shared fields, `span` and `byte_span` objects and a `details` object.

- `new MathwrightEngine({ cacheEntries? })` creates an engine, while `limits()`, `setLimits()`, `defaultLimits()`, `resetLimits()` and `limitsProfiles()` expose limits.
- `registerFont` and `registerTextFont` accept `Buffer` or `Uint8Array`, and `setDefaultMathFont`, `setDefaultTextFont`, `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` and `fonts()` manage fonts.
- `setPreamble(preamble)` manages the engine preamble, and request options accept a request-scoped `preamble` and partial `limits`.
- `capabilities()` returns the host capabilities document.
- `parse`, `inspect`, `measure` and `validate` default to `tex` and return typed values with `schema_version`.
- `layout` returns metrics with warnings, while `sceneToCommands` emits `draw-commands/1` snake_case fields.
- `renderSvg`, `renderRgba` and `renderMathMl` return results with warnings, `renderPdf` returns PDF bytes, and SVG defaults to `currentColor`.
- `exportText(input, target, opts)` returns `{ text, format, losses, warnings }` for canonical TeX, UnicodeMath or OMML text, and `speech(input, opts)` returns `{ text, document, warnings }` with a `speech/1` plan and basic English text.
- `index.d.ts` declares typed interfaces for capabilities, diagnostics, Math IR, measurements, validation, fonts, draw commands, text exports and speech documents.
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
