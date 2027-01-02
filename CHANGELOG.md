# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog 2.0](https://keepachangelog.com/en/2.0.0/).
This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Android Reader keeps the active passage in view while selecting passages or playing the article.

### Fixed

- Android tile converter no longer renders plain clipboard prose as a formula and explains when the clipboard text is not a formula.
- Landing quick-start code tabs reserve the tallest panel height while the visible card animates between samples.

## [0.13.1] - 2027-01-02

### Fixed

- Android Compose `MathBlock` centers display formulas by default, so Reader, Gallery and formula previews align display math consistently.

## [0.13.0] - 2027-01-01

### Fixed

- TeX row fast paths preserve explicit break hints, empty rows report `break_hint_ignored`, and OMML export reports break hints as losses.
- Formula long-press detection no longer swallows quick taps, so Android Reader passage selection works on inline and display formulas.
- Android `SpeechHelper` no longer caches transient empty voice lists, guards engine voice lookups against failures and keeps a valid cache across failed refreshes.
- The Android Reader speed slider restarts speech only when the snapped rate changes, and empty voice filters offer a recovery action that shows all voices.
- Android Reader paragraphs respond to taps only while the reader sheet is open or playback is active, and closing the sheet with stopped playback returns taps and long-press text selection to normal.

### Added

- Added `fit="scale"` to `<mathwright-formula>` and `fit` to `renderFormulaHtml` and `renderFormulaSvg` so display formulas can shrink to the container width.
- Added opt-in `wrap-width` display row wrapping in core layout, WASM, `<mathwright-formula>` and SSR `wrapWidth`, with greedy breaks at top-level relations, binary operators and explicit spaces. `wrap-width` requires `display` and is rejected on inline formulas; C ABI, C++, JVM, Android, Apple, Node, OHOS, CLI and MCP expose the same display wrap width.
- Added `wrapAlign`/`wrap-align`/`wrap_align` with centered wrapped lines by default and `left` as an alternative. Layout-only wrapping now lives in `LayoutRequestOptions` in Rust, and non-layout parse, validate, export and speech operations reject wrap settings across hosts.
- Added an interactive display overflow demo at `/demos/overflow/` and `/ru/demos/overflow/` with column width presets, scroll, scale and line-breaking modes, and live width metrics.
- Added opt-in `inlineFragments` layout and the `inline-fragments/1` schema for self-contained breakable inline formula fragments with local metrics, draw-command paths, source spans, gaps and break priorities. Rust core and facade, C ABI, C++, JVM, Android, Apple, WASM, Node, OHOS, CLI and MCP expose the operation.
- Added `\nobreak` and `\allowbreak` TeX break controls with `Presentation.break_before` in Math IR. They override automatic break priorities for inline fragments and display wrapping without changing geometry.
- Added a reusable `remark-mathwright` transformer in the Markdown SSR example that replaces `remark-math` nodes with server-rendered `<mathwright-formula>` HTML.
- Added a Compose Math Reader page to the Android demo with selectable running text, inline and display formulas, tappable passage navigation and a header Listen button that opens a collapsed bottom sheet with Play or Pause whose swipe up or Settings action reveals play/pause, passage controls, a speed button that opens a slider dialog with `0.5x`, `1x`, `1.5x` and `2x` presets, spoken-text disclosure and a compact voice row that opens a searchable picker dialog for filtered Android TextToSpeech voices through `SpeechHelper.availableVoices`, `selectedVoice` and `setVoice`, with cached voice loading, a persistent System default option, default English offline filtering with search and language/network toggles, and Back handling that closes the sheet before leaving the screen.
- Export settings in the Android demo now open as a compact modal dialog shared by Playground, Quick Formula and formula actions.
- Added the interactive breakable inline fragments demo at `/demos/inline-fragments/` and `/ru/demos/inline-fragments/`.

### Changed

- Display formulas in `<mathwright-formula>` now scroll horizontally by default instead of shrinking, are centered by default and no longer follow host `text-align`, while inline formulas remain width-fitted to keep baseline alignment.
- `just release --yes` now prepares a release by bumping, checking, committing and pushing `master` without creating a tag. `just release-publish --yes` dispatches `release.yml` from `master`, and the workflow publishes crates and npm packages before creating the `vX.Y.Z` tag and GitHub Release.

## [0.12.0] - 2026-12-31

### Added

- Added the package chooser reference page comparing the Rust crates, npm packages and WASM subpaths, release archives, platform hosts, CLI and MCP install paths and font requirements.
- Added the MathML beside the render demo comparing deterministic SVG with native browser MathML and exposing copyable MathML Core.
- Added a bilingual MathML how-to guide covering no-JavaScript HTML fallbacks, presentation MathML from Mathwright, screen reader semantics, learning platform question markup and the SVG comparison.
- Added a Markdown and MDX integration guide with a self-contained Node SSR example under `examples/markdown-ssr/` that renders `$...$` and `$$...$$` formulas to hydrating `<mathwright-formula>` markup and skips fenced code, inline code, escaped dollars and frontmatter.
- Added the One formula, many formats demo exporting one TeX source to canonical TeX, UnicodeMath, OMML and MathML with loss and warning diagnostics.
- Added a root contributing guide, pull request template and issue forms for bug reports and feature requests.
- Added the `@mathwright/wasm/slim` browser and Node WASM entry with every input format and SVG, MathML, draw-command and text-export APIs without PDF or raster backends, used internally by `<mathwright-formula>` and `@mathwright/wasm/ssr`; the root `@mathwright/wasm` entry keeps the full API and separate raw and gzip size budgets are enforced in CI.
- Added `mw_engine_speech_json` to the C ABI with `speech` output in C ABI capabilities, plus C++, JVM, Android and Apple wrappers that return the neutral `speech/1` plan, basic English text and parse warnings without synthesizing audio.
- Added `mathwright-compose`, an optional Android AAR with `MathBlock`, inline `MathText` and `MathEditor` using vector draw commands without WebView, packaged with its README, licenses and version metadata and verified by `tools/check_android_compose_aar.py`.
- Added public Android integration helpers: `FormulaSpan` for selectable `TextView` formulas, `SpeechResult` and `SpeechHelper` over Android `TextToSpeech`, `FormulaActions` with conversion, clipboard, PNG/SVG export and share intent builders, and `FormulaExportOptions` with a bundled `${applicationId}.mathwright.provider` FileProvider.
- Added `selectable` support to Compose `MathText` with prose selection through `SelectionContainer`, and wired the Android demo Playground, Quick Formula sheet and formula action sheet to the public helpers including Speak actions.
- Added Android Formula Actions with long-press formula menus, TeX-first copy and share actions, `ACTION_PROCESS_TEXT` replacement, `ACTION_SEND`, a Quick Settings converter tile and a compact progressive format picker that keeps OMML out of the mobile UI, plus a preview-first converter sheet with single-button Display/Inline toggle and cycling alignment controls, icon actions, sharp press-sheet styling and an English demo UI.
- Added canonical shareable links to the web Playground with live URL synchronization, a Share link action, Web Share fallback to clipboard and restored `display` and `size` query parameters.

### Changed

- The MathML demo loads the bundled Latin Modern Math webfont through static CSS for native `<math>` rendering, with STIX Two Math as a fallback.
- Described Mathwright consistently as a deterministic math layout and interchange runtime in README metadata, site metadata and npm package descriptions.
- Redesigned the Android demo around four clear roles: Gallery, Reader, Playground and About. Removed the duplicate raster Playground, turned Gallery into static specimens, made Playground an offline workbench with display and live inline previews, TeX-first format-aware examples, and moved export settings into a dedicated sheet with white background as the default.
- Android Playground opens without focusing the editor or raising the keyboard, keeps the caret at the end for programmatic source changes, replaces an untouched example with the same concept when the input format changes, and no longer opens the separate Quick Formula sheet because its own preview, share and export actions cover the same work.
- Expanded the Android Gallery to 22 specimens grouped into Analysis, Algebra, Typesetting and Physics, including aligned systems, matrices, piecewise cases, braces, large operators, blackboard and calligraphic letters, and inline color.
- Long-pressing a Gallery specimen or tapping its Playground icon loads that formula into Playground with its TeX source and live preview, while Reader keeps its formulas selectable.
- Expanded Android Reader into a longer article with larger selectable text, more inline formulas on the shared baseline and display formulas centered in flow without cards or titles.
- Android Gallery and Reader display formulas now shrink to fit both width and a 160 dp height cap, and heavy specimens use 22–24 sp sizes instead of 26–28 sp.
- Reader display formulas are selectable through the same `FormulaSpan` path as inline math, so long-pressing one selects the whole formula, Copy copies its TeX source, Edit opens the selected formula in Playground, and formula-only selections hide the redundant Select all item.
- Android Quick Formula sheet now separates preview, input and selectable parsed output into compact rows, places inline/display and one cycling alignment button inside the preview card without overlapping the formula, consolidates copy and share actions into the Share menu, removes the duplicate bottom `Copy TeX` action, adds a translucent copy icon inside the parsed output box, and keeps only a contextual replace action for `ACTION_PROCESS_TEXT`.
- Android formula actions now use the current editor source instead of a debounced preview snapshot, keep recently exported share files readable instead of deleting the whole cache, and cap oversized error and speech fallbacks; SpeechHelper clears active utterance state after a failed TTS start, `MathEditor` supports `maxLines`, and Quick Formula reloads its Compose session when a new share or process-text intent arrives while it is open.
- Compose `MathText` anchors inline formulas to the shared text baseline without depending on measured line descent, keeping tall fractions aligned when the paragraph uses a custom line height.
- Android Quick Formula sheet keeps its input on one scrollable line and caps oversized error fallbacks, so untrusted resource-limit failures show the error message without pushing the sheet off screen.
- `MathEditor` exposes an `emptyTrailing` slot, and Android Playground and Quick Formula sheet show a translucent paste icon inside an empty formula field.
- Android Quick Formula sheet adds a compact Examples button that opens a rendered catalog across TeX, UnicodeMath, Typst math and AsciiMath and loads the selected example into the editor.
- Android `Auto` resolves plain ambiguous input by comparing canonical TeX: `a + b` and `x^2` stay TeX when TeX, Typst math and UnicodeMath agree, while linear fractions such as `(a+b)/c` and forms such as `sin(x)` choose Typst math and display `Auto → Typst`.
- `aligned` and `alignedat` environments now use TeX column spacing: no gap inside a right/left cell pair, normal relation spacing for leading atoms such as `=`, `\qquad` between pairs in `aligned` and no gap between pairs in `alignedat`. `LAYOUT_VERSION` is `9`.

### Fixed

- WASM npm packages now include the bundled font license files.
- Lowercase Greek math letters such as `\pi` now render with the mathematical italic glyph in TeX, UnicodeMath, AsciiMath and Typst math, while uppercase Greek and `\mathrm` remain upright. Bold, bold italic and sans-serif bold Greek resolve to their Unicode mathematical glyphs, and `MathVariant::SansSerifBold` maps to a distinct bold style.
- Canonical TeX export emits closing `\rvert` for absolute value bars and ASCII `<`/`>` for angle relations.
- Canonical TeX export keeps unpaired bare bars as plain `|`, preserves `\mid` as the relation command, and no longer turns alternation inside parentheses into `\lvert`. `\mid` now uses relation spacing.
- Fixed Android PNG and SVG export colors so formula ink and background use the `0xRRGGBBAA` option format instead of Android `ARGB`, default to a white background, and apply a configurable margin and resolution.
- Android demo paging now uses `ViewPager2` with standard swipe gestures, animated page transitions and nested scrolling instead of a custom swipe detector.
- Tightened Android Gallery card headers so specimen labels sit closer to the card top while the Playground icon keeps a larger touch target.
- Quick Formula now applies `untrusted` limits to its preview as well as conversion for formulas received from other applications.

## [0.11.0] - 2026-12-29

### Added

- Redesigned the Android demo with bottom navigation across a large-type Gallery, selectable Reading page, live Playground with format-aware presets and About page with external links.
- Added TeX symbol commands `\aleph`, `\bot`, `\models`, `\top`, `\triangle` and `\vdash`, with `△` treated as a binary operator while keeping `tex/1`.
- Expanded the TeX math symbol battery with 227 AMS/amssymb style single-glyph commands covered by bundled Latin Modern Math, plus text-mode commands such as `\dag`, `\S`, `\P`, `\ae`, `\copyright`, `\pounds` and `\yen` with expansion inside `\text{...}`.
- Added named TeX delimiters `\lbrack`, `\rbrack`, `\lgroup`, `\rgroup`, `\llbracket` and `\rrbracket`.
- Added `text-font-url` to `<mathwright-formula>` and `textFonts` to the SSR helper for ordered text font fallback chains separate from the math font, with `clearDefaultTextFont` in core and WASM.
- Added role-aware TeX symbol export so commands with the same glyph but different spacing roles round-trip without class wrappers.
- Extended `mathwright verify-font` with a `tex_symbols` coverage section that reports glyph coverage for the TeX math symbol battery.
- Added the C++ `Engine::placeholder` convenience helper that composes metrics with `em`/`theme` draw commands without introducing a new wire schema.
- Added opt-in absolute source regions in core through `source_regions`, `SourceRegion` and `SourceRegions`, exposed as `MathwrightEngine.sourceRegions` in WASM, and `<mathwright-formula source-sync>` with an SVG overlay, pointer and keyboard `mathwright-source-hover`/`mathwright-source-pick` events, `getSourceRegions()`, `highlightSource()` and a live `/demos/sync/` demo.
- Added `mw_engine_source_regions_json` and C++, JVM, Android and Apple wrappers for absolute source regions in em with UTF-8 byte spans.

### Changed

- Moved the native demo applications to `demos/android/` and `demos/ohos/`, keeping platform hosts at the repository root.
- Documented host-controlled formula placeholders as a composition of the existing `measurements/1` and `draw-commands/1` contracts and added cross-host composition checks.
- `measure` now reuses the layout cache, so composing measure with draw commands does not lay out a formula twice when the cache is warm.
- Reworked the Playground controls around the panels they affect: format and Partial moved to Source, font, size and display moved to output settings, and PDF text moved beside Download PDF.
- Playground rendering now runs automatically on edits, with the Render button and layout switcher removed, the Render view renamed to Preview and shorter Partial and PDF text labels.

### Fixed

- Android JNI now stores engine and scene handles as raw 64-bit pointer values, so pointers with a tagged high byte no longer fail with `native handle is out of range`.
- The Android demo now passes its ink color as `0xRRGGBBAA` and applies system bar and display cutout insets, so formulas render visibly and content clears the status bar.
- Integral side scripts use the OpenType `MATH` italic correction for superscript placement while lower limits stay aligned under the operator, and stacked limits shift by half the correction.

## [0.10.0] - 2026-12-29

### Added

- Added streaming mode to `<mathwright-formula>` with the `streaming` attribute, `appendSource()`, `finishStreaming()` and `getIncomplete()` for unfinished TeX and Typst math input, plus `complete`, `streaming` and `incomplete` fields on `mathwright-render` details, and a live streaming demo at `/demos/stream/`.
- Added the opt-in `selectable` attribute to `<mathwright-formula>` and `selectable: true` to `renderFormulaHtml`, which append an `aria-hidden` transparent layer carrying canonical TeX after a strict render so dragging over a formula copies TeX.
- Added `await formula.measure()` to `<mathwright-formula>` and `measurements` to `renderFormulaSvg`, returning deterministic `measurements/1` geometry in `em` with baseline, ink bounds and layout fingerprint.
- Added the optional `copy` attribute and `renderFormulaHtml` option for the selectable layer, choosing canonical `tex`, exact `source` or canonical `unicodemath` content without changing boolean `selectable` behavior or default SSR keys.
- Documented a build-time accessibility recipe that generates spoken English labels with `mathwright speech` and passes them to `renderFormulaHtml` or `<mathwright-formula aria-label>`.
- Added live demos for Markdown documents with inline and display math and for selectable formula text with copyable TeX and MathML plus a PDF text layer, opened in a large modal from the demo catalog, with an embedded selectable PDF preview.
- Added inline paragraph examples to the web component docs and the Android demo with a baseline-aligned `ReplacementSpan` beside a display formula.
- The scientific note demo at `/demos/article/` now pre-renders formulas at build time with declarative shadow DOM, so it shows formulas without JavaScript, hydrates without initial WASM or font requests and keeps `currentColor` in both themes.
- Added the optional `mathwright-speech` crate with the public `speech/1` schema, deterministic semantic normalization from Math IR, and a basic English reference renderer behind the facade `speech` feature.
- Added the opt-in `pdfText` option to the WASM `renderPdf` API and a `Selectable PDF text` Playground toggle that emits Type3 glyphs with `ToUnicode` for PDF text selection.
- Added `mathwright speech` and Node and OHOS `speech()` for the neutral `speech/1` plan and basic English text, plus the `speech` schema and output to capabilities.
- Added canonical `exportText` APIs for TeX, UnicodeMath and OMML across WASM, Node, OHOS, C ABI, C++, JVM, Android and Apple hosts, with `getTeX()` on the web component, `tex` in the SSR SVG helper and a `Copy TeX` Playground action.

### Fixed

- Action buttons now use direct cobalt hover fills and consistent offset shadows, with ink for primary actions and teal for secondary actions.
- The quadratic explorer now renders approximate root notes with Mathwright formulas instead of plain text.
- Canonical TeX export omits redundant `\mathord` wrappers for unary binary operators, so copied formulas use `e^{-x^2}` instead of `e^{\mathord- x^2}`.
- Inline and display formulas in the scientific note and Markdown preview demos now use the `selectable` layer, so copying prose includes the formulas as canonical TeX instead of dropping them.
- Compacted the quadratic explorer into a three-column dashboard so the controls, formulas and plot fit inside the demo modal without scrolling on desktop.
- UnicodeMath now strips grouping parentheses and brackets around `/` operands, so `(a+b)/c` renders as a plain fraction without stray fences in the numerator.
- Removed root `/ActualText` from PDF text mode because Chromium collapses the span to its first glyph, leaving only one character selectable; ToUnicode now drives selection in browsers.

## [0.9.0] - 2026-12-27

### Added

- Added opt-in partial rendering for unfinished TeX and Typst math in Rust core, facade and WASM, backed by `layout_partial` / `layoutPartial` and `render_svg_partial` / `renderSvgPartial` with strict-EOF recovery and explicit incomplete markers, plus an off-by-default `Partial preview` toggle in Playground.

### Fixed

- Partial Typst parsing now recovers unfinished `#` values and trailing option names at end of input, including `underbrace(x, #n` and `accent(x, hat, s`.
- `renderSvgPartial` now returns `width`, `ascent` and `descent` in `em`, so Playground partial preview uses one layout pass per keystroke instead of two.

## [0.8.0] - 2026-12-27

### Added

- Added deterministic OMML export from canonical Math IR through `to_omml_document`, facade re-export, explicit loss entries, single-line `m:oMath` or `m:oMathPara` output and CLI `mathwright export --to omml`.
- Added the explicit `asciimath/1` frontend for the MathJax and ASCIIMathML core subset with fractions, radicals, scripts, matrices, cases, accents, text, styles, colors, commands and an `identifier_split` warning for unknown letter words.

### Fixed

- Include math lap overhangs in Scene viewport bounds so `\mathclap`, `\mathllap` and `\mathrlap` formulas no longer clip, and bump `LAYOUT_VERSION` to 2.

## [0.7.0] - 2026-12-26

### Added

- Added deterministic TeX and UnicodeMath text export from canonical Math IR through `to_tex_document` and `to_unicode_math_document`, facade re-exports, explicit loss entries and the CLI `mathwright export` command with `--to`, `--from`, `--display` and `--json`.
- Added the declarative `<mathwright-formula>` custom element in `@mathwright/wasm/element` with shadow DOM SVG rendering, shared WASM engine and bundled Latin Modern Math font, lazy loading, normalized errors, events and a live documentation demo.
- Added public live demos under `/demos/` and `/ru/demos/`: a scientific note, a formula gallery with live notation switching and an interactive quadratic explorer.
- Added a request-scoped `preamble` attribute and property to `<mathwright-formula>` for bounded TeX macros without mutating the shared engine.
- Added the Node-only `@mathwright/wasm/ssr` subpath with `renderFormulaSvg` and `renderFormulaHtml`, shared pure formatting helpers and declarative shadow DOM hydration that skips the initial WASM and font fetch.

### Changed

- Consolidated developer recipes around `check-*` names, folded Playground staging into `just playground` and moved the standalone Playground source to `playground/`.
- Moved the site navigation slot to public demos at `/demos/` while keeping the code reference at `/docs/examples/` and preserving the legacy `/examples/` redirect.

### Fixed

- Normalized SSR option validation errors to include the complete `MathwrightError` field set, added `grad` HSL hue support and made closed declarative shadow roots report an unsupported fallback instead of staying silent.

## [0.6.0] - 2026-12-25

### Added

- Added `mathwright-contract` as the single owner of public schema versions, input identifiers and internal reset versions, plus `tools/check_versions.py` for schema consistency.
- Added named limits profiles `default` and `untrusted`, per-request limits overrides in `RequestOptions`, CLI `--profile`, and MCP profile selection with `untrusted` as the tool default.
- Added structured `Diagnostic` and `ErrorInfo` payloads with line, column, format, path and `details`, with command, resource-limit and glyph data inside `details`.
- Added text font roles and an ordered text fallback chain with per-cluster HarfRust shaping, `text_missing_glyph` warnings, the compact `fonts/1` report and font fallback support across every host.
- Added common `ColorMode`, SVG `color_mode` defaulting to `currentColor`, `draw-commands/1` snake_case output with `units: px|em`, `paint: resolved|theme`, viewport translation, opt-in culling and six-decimal deterministic numbers.
- Added raster output metadata (`row_stride`, `pixel_format`, `color_space`, `premultiplied`), explicit raster sizes, background support and `currentColor` rejection in raster and PDF backends.
- Added C ABI init functions for engine, request, limits, inspection, render and draw options, request-based parse/validate/inspect/measure/layout/MathML operations, filtered inspect, scene warnings and MathML warnings outputs.
- Added UTF-16 local spans plus `byte_span`/`byteSpan` on JS, JVM, Android and Swift errors, and OHOS host-local async cancellation with status 0, kind `host_cancelled`, code `cancelled` and stage `host`.
- Added published schemas `draw-commands-1.json`, `fonts-1.json` and `ast-json-1.json` alongside updated contract schemas.
- Added prebuilt Linux arm64 C ABI packages and clean-consumer verification on `ubuntu-24.04-arm` alongside Linux x64.
- Added Android AAR, Apple Swift XCFramework package zip and OpenHarmony HAR assets to GitHub Releases and release workflows.
- Added social preview metadata and a 1200x630 `og-cover.png` for the landing page, Playground and documentation pages.
- Added a machine-readable `llms.txt` documentation index and `SoftwareApplication` JSON-LD metadata for the website and documentation.

### Changed

- Reset the contract baseline for 0.6.0: `SCENE_FORMAT_VERSION` and `LAYOUT_VERSION` are `1`, input versions are `tex/1`, `ast-json/1`, `mathml/1`, `unicodemath/1`, `typst-math/1` and `omml/1`, and public JSON fields use snake_case.
- Scene is now documented as an internal experimental format, while `capabilities.schemas` lists only public contracts.
- Trace, hit-testing and selection geometry were intentionally not exposed as public 0.6.0 contracts.
- Simplified `capabilities/1` to host, engine version, public schemas, inputs, outputs, active limits, `default` and `untrusted` profiles, thread model and determinism, removing operations, features, internal versions, deviations and code registries.
- Removed the `editor` limits profile and the `font-metrics/1` report, merging metrics, coverage and constants into `fonts/1` and the `fonts` inspection section.
- Moved diagnostic command, resource-limit and glyph data into `details`, made `path` top-level and removed flattened error fields across schemas and hosts.
- Top-level `ParsedInput`, `Inspection`, `ValidationReport`, `Measurements`, `PixelMeasurements`, `DrawCommands`, `FontsReport` and `Capabilities` responses carry `schema_version`.
- `Measurements.baseline` now equals `ascent`, `ink_bounds` is populated from scene ink, `layout_version` is removed, and `VirtualModel` and `ModelBlock` no longer expose `baseline`.
- `Loss` is no longer a wire field: it is emitted as a warning `Diagnostic` with `details.loss` and a top-level `path`, and Inspect no longer reports a separate losses section.
- `ErrorKind` and `mw_status` no longer include `Cancelled`, and `Io` is status `12`. CLI and MCP default input format is `tex`, with `auto` selected explicitly.
- Warnings are returned with results and scenes instead of engine-global warning state, and `mw_engine_take_warnings_json` is removed.
- C ABI 0.6.0 replaces format/display/layout-option arguments with request options, replaces draw options with `mw_draw_options_t`, extends render options, and uses explicit init functions for every option struct.
- The 0.5.0 prebuilt C ABI archives are marked as a preview. They shared `MW_ABI_VERSION = 1` and the same `.so.1` and `@rpath/libmathwright_ffi.dylib` names, so consumers must rebuild for 0.6.0 and verify `mw_version_string()` or capabilities.
- Math IR `NodeKind` holds semantics while fraction, grid, strike, delimiter, accent and text presentation details move into `Presentation`, and fractional binomials compose `Fenced(Fraction)`.
- Automatic input detection order is `ast-json`, `mathml`, `omml`, `tex`, `typst-math`, `unicodemath` with deterministic probes and attempt details on failure.
- Rebuilt the landing and documentation around a warm paper-and-ink press-sheet direction: numbered editorial sections, a ruled capability ledger, square platform catalogue with cobalt hover states, a dark specimen proof sheet, a three-checkpoint artifact trace, copyable code tabs and a compact mobile header.
- Added a `Ctrl/Cmd+Enter` shortcut to the landing live preview.
- Updated installation and archive examples to the current release line and added documentation-version, `llms.txt` link, facade feature-matrix and strict rustdoc gates to local and CI checks.
- Added `just docs` as the documentation server recipe; it stops an existing background Astro dev server before starting a fresh one.

### Fixed

- Virtual-model blocks now report real scene-space ink bounds for nested layout constructs.
- Source-map validation now enforces an entry for every spanned node, and every built-in frontend populates complete source maps.
- Math-only font sets now produce valid `fonts/1` reports without treating the implicit math fallback as a text fallback.
- Canvas draw commands use `stroke_width` and snake_case metadata across all hosts, and browser, Node, WASM, OHOS, JVM, Android, Swift and C++ hosts use the same status codes, limits semantics and font report.
- Aligned the Android demo and Android documentation examples with the 0.6.0 render API and `RgbaOptions`.

## [0.5.0] - 2026-12-24

### Added

- Added prebuilt shared C ABI archives for Linux x64, Windows x64, macOS x64/arm64 and OpenHarmony arm64/x64, including headers, CMake package, `mathwright.pc`, bundled Latin Modern fonts, licenses, `SHA256SUMS` and platform-correct SONAME/install_name. Linux x64 ships `libmathwright_ffi.so.1` with a `libmathwright_ffi.so` symlink, macOS uses `@rpath/libmathwright_ffi.dylib`, and OHOS uses unversioned `libmathwright_ffi.so`.
- Added `tools/package_c_abi.py` and `tools/check_c_abi_package.py` to stage archives and verify CMake and Meson consumers from an unpacked prefix without Rust.
- Installed CMake config and `pkg-config` metadata now resolve headers, shared libraries, Windows import libraries and bundled fonts from the archive prefix, while the C++ smoke Meson project uses `pkg-config` or an install prefix instead of hardcoded Cargo target directories.
- Added the C ABI API wave for prebuilt native hosts: `mw_engine_create(opts, out)` returns a status, `mw_engine_layout_input` accepts all input formats, `mw_engine_render_mathml` emits MathML through `mw_buffer_t`, `mw_engine_take_warnings_json` exposes layout warnings, and `mw_engine_register_text_font`, `mw_engine_set_default_text_font`, `mw_engine_default_limits` and `mw_engine_reset_limits` extend engine control.
- Added `mw_buffer_t` and `mw_image_t` output structures, pixel viewport fields on `mw_render_options_t`, draw-command metadata (`schemaVersion`, `pxPerEm`, `ascent`, `descent`) and bundled Latin Modern Roman 10 text font provenance.
- Extended `mw_error_info_t` with direct line, column, command, limit, glyph and context fields while preserving `details_json`; removed legacy `mw_last_error`.
- Added canonical `ErrorKind` and `ErrorInfo` in `mathwright-ir` with `MathwrightError::info()`, `InputError::info()`, `ErrorInfo::to_diagnostic()` and one status mapping across core and hosts: 1 invalid_argument, 2 parse, 3 unsupported, 4 missing_glyph, 5 font, 6 resource_limit, 7 scene, 8 render, 9 internal, 10 ir, 11 frontend, 12 cancelled and 13 io.
- Added C ABI `mw_error_info_t` and `mw_last_error_info()` with structured status, code, kind, stage, message, format, path, details JSON and byte span; C++, JVM, Android and Swift read these fields directly without parsing messages, and `MW_ERR_CANCELLED` and `MW_ERR_IO` join `mw_status`.
- Unified agent error behavior: CLI `--json` emits one failure envelope for every usage, I/O and engine failure with exit 0, 1 or 2; host-only `invalid_argument` and `io` diagnostics use stage `host`; MCP preserves engine error kinds and preamble diagnostics carry `details.source = "preamble"`.
- Added `parseMathwrightError` to the Node npm package alongside OHOS and documented structured JS error properties `status`, `kind`, `code`, `stage`, `message`, `offset`, `span`, `format`, `path` and `details`.

- Added `ModelSceneBinding`, `ModelSceneGroupBinding` and `BindingOrigin` to `VirtualModel` with deterministic layout-written `scene_bindings` and `scene_group_bindings` covering Scene items and groups, plus `SourceIndex` and `SourceLocation` in `mathwright-ir` for one-based UTF-8 line and column lookup.
- Extended source-map population across all input frontends and improved TeX parser spans for atoms, arguments, groups and rows; `VirtualModel.validate` checks binding ranges, ordering, group uniqueness and block references while legacy `math-model/1` JSON without bindings still loads.
- Added opt-in PDF text mode (`PdfTextMode::Text`, `PdfOptions::text` and CLI `--pdf-text`) that emits Type3 fonts, ToUnicode from `Scene.text_runs`, font reverse-map fallback and root TeX ActualText while keeping path-only PDF bytes unchanged by default.
- Added Scene v3 `text_runs` with layout-authored Unicode text for symbols, styled variants, stretchy delimiters, radicals, accents and shaped `\text{}` clusters, plus `Scene::validate` range and ordering checks.
- Added `FontSet::unicode_for_glyph` reverse cmap and deterministic glyph-name fallback for PDF text extraction.

- Added static compile-time plugin contracts: `FrontendId`, `NamedFrontend`, `Engine::register_frontend`, `parse_with_frontend`, `layout_with_frontend` and custom frontend capability reporting without changing `InputFormat`, plus a `RenderBackend` conformance test.
- Added bounded TeX preamble macros through `Engine::compile_preamble`, `Engine::set_preamble` and explicit preamble variants of `parse`, `layout`, `inspect` and `measure`, supporting `\newcommand`, `\renewcommand`, `\providecommand`, sequential `\def` parameters and `\DeclareMathOperator`/`\DeclareMathOperator*` with expansion limits and source-span mapping.
- Added `--preamble <FILE>` to the CLI input commands, loading and compiling the preamble at the host boundary while the core never reads files.
- Added engine-scoped TeX preamble setters across C ABI, C++, WASM, Node.js N-API, OpenHarmony N-API, JVM, Android, Apple and MCP, with atomic compile-and-replace semantics, empty-string clearing, cache-preserving no-op equal installs and MCP inline/file precedence.
- Added `mw_engine_set_preamble` to the C ABI and both identical C++ header copies, including `NULL` with `len == 0` clearing and host-boundary UTF-8 and NUL validation.
- Added a header-only C++ RAII wrapper at `cpp/include/mathwright.hpp`, a `Mathwright::mathwright` CMake package config in `cpp/cmake/`, and working CMake and Meson C++ smoke projects in `cpp/tests/`.
- Added built-in bindings for `≔`, `≕` and `∷` relation symbols in UnicodeMath and Typst math alongside TeX commands, bumped UnicodeMath to `unicodemath-subset/2` and Typst math to `typst-math-subset/3`, and documented cross-frontend symbol bindings and inline presets.
- Added a concept guide for extensions with a layered flow diagram, terminology cards, worked examples, default and strict profiles, and an inline WASM playground that renders extension presets directly in the documentation.
- Added syntax highlighting for all six input formats to the Playground source editor through a synchronized overlay and extended token colors to every format in the Examples dialog.

### Changed

- Scene schema version 3 is a deliberate 0.x breaking change: `Scene` now carries `text_runs`, `LAYOUT_VERSION` is 7, and v1/v2 Scene payloads are rejected without converters; paint geometry and path-only backend output remain unchanged.
- `ShapedGlyph.cluster` is now consistently a UTF-8 byte offset, including fallback shaping.

- Refactored every host binding toward native platform APIs: Node.js, WASM and OpenHarmony return typed result objects and accept `{ display, format, color }` render options, with TypeScript declarations for capabilities, diagnostics, Math IR, measurements, validation and draw commands.
- Refactored the Swift package to decode JSON results into `Capabilities`, `ParseResult`, `Inspection`, `Measurements`, `ValidationReport` and `DrawCommands` values while keeping schema-driven payloads in `JSONValue`.
- Refactored the JVM and Android hosts to use an `InputFormat` enum, input-first method ordering, typed format selection, `Path` font registration on the JVM and direct `renderBitmap` on Android.
- Refactored the C++ wrapper with typed `mathwright::Limits` snapshots and one-call `render_svg`, `render_rgba` and `to_commands` helpers.
- Serialized Canvas draw command stroke widths as `strokeWidth` across all hosts to match the existing JavaScript and documentation contract.
- Refined the comparison documentation with fair MathJax DOM-adapter wording, corrected JVM, C ABI, WASM and Scene facts, an embedding-surface table, and current Math IR and source-map details.
- Repositioned public package and site metadata from a TeX-centric tagline to deterministic math typesetting across TeX, Typst math, MathML, UnicodeMath, OMML and AST JSON.
- Redesigned README EN/RU with custom light and dark hero and pipeline illustrations, a quick-start render preview and Rust SVG example, a rendered formula gallery with inline TeX sources and Playground links, inline Playground showcase, custom pastel SVG host surface badges, product-focused feature cards, an input format table, a compact comparison table, clear scope and documentation sections, and aligned Playground documentation cards with all six input formats.
- README and crate README images now use repository-relative paths for local previews and GitHub, while crate and npm publication steps rewrite them to absolute site URLs before packaging.
- Redesigned the Playground around a unified workbench shell with a source format chip, fill-height editor, drafting-grid preview stage, structured metric readouts and refreshed light and dark palettes aligned with the site.
- Renamed the Playground and documentation format label from TeX subset to TeX while the reference page continues to document the supported subset.
- Split the header-only C++ wrapper guide out of the C ABI how-to into its own C++ page with sidebar, README badge, index and examples links.

### Fixed

- `InputFormat` JSON serialization now uses the stable contract identifiers such as `unicodemath` and `mathml` while keeping legacy aliases readable.
- Grid environments such as `cases`, matrices, arrays, aligned and gathered blocks now center on the font math axis, aligning `f(x) =` and other surrounding expressions with the brace or delimiter.

## [0.4.0] - 2026-12-21

### Added

- Added `ModelSceneBinding`, `ModelSceneGroupBinding` and `BindingOrigin` to `VirtualModel` with deterministic layout-written `scene_bindings` and `scene_group_bindings` covering Scene items and groups, plus `SourceIndex` and `SourceLocation` in `mathwright-ir` for one-based UTF-8 line and column lookup.
- Extended source-map population across all input frontends and improved TeX parser spans for atoms, arguments, groups and rows; `VirtualModel.validate` checks binding ranges, ordering, group uniqueness and block references while legacy `math-model/1` JSON without bindings still loads.
- The default TeX profile now includes selected `amsmath` and `mathtools` extensions: relation symbols `\coloneqq`, `\eqqcolon`, `\dblcolon` and `\vcentcolon`, zero-width laps `\mathclap`, `\mathllap` and `\mathrlap`, and annotated stretchy arrows `\xrightarrow`, `\xleftarrow` and `\xleftrightarrow`.
- Added `TexExtensions` profiles with `DEFAULT`, `STRICT` and `ALL`, extension-aware `TexFrontend::parse_text_with_extensions`, IR, MathML and AST JSON support for lap and stretchy arrow nodes, and bumped the TeX subset version to `tex-math-subset/2`.
- Added a comparison guide covering MathJax, KaTeX, Typst, LaTeX, MathML Core and MathLive, with a compact comparison table in README EN/RU.

### Changed

- Scene schema version 3 is a deliberate 0.x breaking change: `Scene` now carries `text_runs`, `LAYOUT_VERSION` is 7, and v1/v2 Scene payloads are rejected without converters; paint geometry and path-only backend output remain unchanged.
- `ShapedGlyph.cluster` is now consistently a UTF-8 byte offset, including fallback shaping.

- Landing pipeline detail diagrams now show the full process at once without looping internal animations, and the quick-start code block no longer shows a blinking cursor.
- Landing page `Runs everywhere` now uses a balanced four-column icon card grid with icon-led names, category subtitles, a group legend and per-group accent tones instead of uneven platform columns.
- Landing examples now stay static without automatic spotlight cycling or progress bars, while hover and focus states remain.
- TeX source in landing specimens and Playground examples is now syntax highlighted with Shiki tokens on the site and lightweight TeX token colors in the Playground dialog.
- Root README host sections now include runnable JavaScript, browser WASM, Java, C ABI, Swift, Android and ArkTS examples instead of install-only snippets.
- Landing live preview input now highlights TeX and Typst syntax dynamically with a synchronized overlay that keeps the caret, selection and scrolling aligned.
- Desktop viewer now has System/Light/Dark theme switching with contrast-aware preview math, TeX preset buttons, metric cards, warning details, PNG background presets and independent PNG/PDF ink while SVG stays `currentColor`.
- README now states that MathML Core is serialized from canonical Math IR while SVG, PDF, PNG and Canvas render Scene, and notes that line breaking remains host-side.
- Desktop viewer TeX editor now highlights commands, numbers, braces, operators and comments, and the documentation shows the viewer, Playground, cropped viewer components and native Android, Apple and OpenHarmony phone mockups.
- Integration guides now include Kotlin examples for JVM and Android, Gradle setup for the JVM JAR and Android AAR, Xcode/SwiftPM and SwiftUI setup for Apple, a minimal OpenHarmony ArkTS page with ohpm flow, CMake setup for the C ABI, and install/setup steps for Rust, CLI, browser WASM and Node.js.
- Nightly CI now runs the quick mutation baseline instead of the full audit, and the Android emulator smoke moved to a weekly/manual workflow; the full mutation audit is a separate manual workflow with an uploaded report.

### Fixed

- Scene format documentation now matches the implementation: the y axis points up with the baseline at `y = 0`, and a layout regression test pins positive superscript and radical rule coordinates.
- TeX delimiter parsing now accepts only delimiter characters and delimiter commands, rejecting symbols such as `\neg` after `\left`, `\right`, `\middle` and `\genfrac`, while the docs explicitly state that direct Unicode math input is unsupported outside `\text{}`.

## [0.3.0] - 2026-12-21

### Added

- Added `ModelSceneBinding`, `ModelSceneGroupBinding` and `BindingOrigin` to `VirtualModel` with deterministic layout-written `scene_bindings` and `scene_group_bindings` covering Scene items and groups, plus `SourceIndex` and `SourceLocation` in `mathwright-ir` for one-based UTF-8 line and column lookup.
- Extended source-map population across all input frontends and improved TeX parser spans for atoms, arguments, groups and rows; `VirtualModel.validate` checks binding ranges, ordering, group uniqueness and block references while legacy `math-model/1` JSON without bindings still loads.
- `OmmlFrontend` with format id `omml` and subset version `omml-subset/1`, covering standalone `oMath` and `oMathPara` XML fragments, namespace normalization, runs, fractions, scripts, radicals, delimiters, n-ary operators, functions, limits, accents, bars, boxes, phantoms, matrices, equation arrays, source spans, explicit `omml_*` diagnostics and `dropped_visual_property`, `approximated_style` and `dropped_document_hint` losses.
- `InputFormat::Omml` with aliases `omml`, `omml-xml` and `ooxml-math`, unambiguous root and namespace auto-detection, capabilities reporting and integration across CLI, WASM, Node.js, FFI, JVM, OpenHarmony, agent and MCP hosts.
- OMML conformance, error, loss, source-map, limit and property tests, the `fuzz_parse_omml` fuzz target, the OMML map-or-reject and loss matrix documentation in English and Russian and OMML samples in the browser Playground.
- TeX subset expansion with `\fbox`, `\colorbox`, `\bcancel`, `\xcancel`, `\middle`, `\boldsymbol`, `\cfrac[l|c|r]`, `\genfrac` with thickness and style arguments, and stretchable `\lang` and `\rang` angle delimiters.
- Math IR append-only extensions for frame backgrounds and padding, strike patterns and fenced middle delimiters, with matching AST JSON, MathML and layout support.
- Bold italic mathematical style `MathStyle::BoldItalic`, plane-1 mappings, `\boldsymbol` layout and font fallback diagnostics.
- New TeX parser, layout, MathML, canvas, PDF, raster, source-map and limits tests plus golden Scene and SVG snapshots, raster pixel goldens, a `fuzz_parse_tex` fuzz target and EN/RU subset documentation with Playground examples.
- `TypstMathFrontend` with format id `typst-math` and subset version `typst-math-subset/2`, covering fractions, roots, scripts, primes, delimiters, matrices, vectors, cases, binomials, accents, braces, styles, sizes, text runs, aligned equations and explicit `typst_*` diagnostics.
- `InputFormat::TypstMath` with aliases `typst-math`, `typst_math` and `typst`, conservative auto-detection, capabilities reporting and integration across CLI, WASM, Node.js, FFI, OpenHarmony, agent and MCP hosts.
- Typst math subset version 2 in `TypstMathFrontend` with `typst-math-subset/2`, adding bracket, parenthesis and shell accents, general `accent()`, corner `attach()`, `stretch()`, `mid()`, extended `cancel()` options, `scr()` and `cal()` style separation, closed `#text(fill: ...)` colors, `cramped`, relative delimiter and accent sizes, matrix `align`/`augment`/`gap`/`delim` options, and `cases` delimiter direction via `reverse`.
- Append-only Math IR fields and new `Attach` and `Middle` nodes, relative delimiter sizes, horizontal stretch delimiters and `Calligraphic` variants, with `LAYOUT_VERSION` 5 and presentation size and cramped consumption in layout.
- Typst math conformance and error tests, limits tests, property coverage, the `fuzz_parse_typst_math` fuzz target, the `website/src/content/docs/docs/reference/typst-math-subset.md` reference, SVG, PDF, raster and Canvas goldens for extended Typst formulas, and Typst math samples in the browser Playground.
- Astro 7 and Starlight documentation site in `website/` with a custom tool-first landing, Unbounded and Golos Text typography, Cobalt accent, shared language and theme controls, live hero editor and custom docs cards and pagination.
- Full English and Russian documentation with 36 mirrored pages, translated sidebar navigation, language micro-tabs, system-aware persisted theme and Playground routes at `/playground/` and `/ru/playground/`.
- Standalone Playground header with Home, Docs, Examples and Playground navigation, language tabs, theme toggle, GitHub link, shared theme storage and Russian UI localization.
- Playwright browser checks for landing, docs, Playground, Russian routes, mobile layouts, theme persistence and external request hygiene, plus link, fragment, README URL and bilingual parity gates.
- Java 22+ JVM host in `java/` using the Foreign Function and Memory API over the C ABI, with a Gradle wrapper, packaged platform native library, `MathwrightEngine`/`MathwrightScene`, limits and cache control, dependency-free smoke tests and Linux/macOS/Windows CI.
- Additive C ABI support for `mw_engine_clear_cache`, `mw_limits_t`, `mw_engine_get_limits` and `mw_engine_set_limits`, plus the C-ABI/JVM surface checker.
- JVM host guide in English and Russian, updated host matrix, README entries and JVM CI checks.
- Apple host in `apple/` with a Swift 5.9 package, binary `CMathwrightFFI` XCFramework target, `MathwrightEngine`/`MathwrightScene`, `MathwrightError` and shared `ErrorCode` values, limits and cache control, straight RGBA image handling with a CoreGraphics `CGImage` helper, XCFramework build and packaging scripts and an XCTest smoke suite.
- macOS x86_64 and arm64 Swift test jobs, iOS device and Simulator package builds, the Swift surface checker and the Apple host guide in English and Russian.
- Android JNI host in `android/` with Kotlin/Java API `org.mathwright.android`, `MathwrightEngine`/`MathwrightScene`, `Capabilities`, limits and cache control, AssetManager/bytes/file font helpers, straight-RGBA `RgbaImage` and an `ARGB_8888` `BitmapHelper` with channel-order tests.
- Android Gradle/NDK build producing an AAR for `arm64-v8a` and `x86_64` with native libraries, manifest, README, licenses and version metadata, plus the minimal `android-demo/` application consuming the AAR.
- `jni` feature in `mathwright-ffi` with panic-safe JNI exports, truthful per-host capabilities and no C header changes, covered by `tools/check_android_surface.py` and `tools/check_android_aar.py`.
- Android host guide in English and Russian, host matrix, surfaces reference, README entries, local JVM unit tests, instrumented emulator smoke setup and Android CI job.
- Landing page `Runs everywhere` platform showcase with Native, Web & Node and Tools & agents groups, artifact names, platform guide links, contract-focused core cards and an agent guide link, covered by browser assertions.
- Animated landing pipeline with three concrete stages, per-stage diagrams, a six-example specimen spotlight, auto-cycling code tabs with line reveal and cursor motion, scroll-reveal cards and `prefers-reduced-motion` fallbacks.
- Semantic oracle fixtures, combinatorial frontend/limits matrices, property-based input and roundtrip tests, cross-backend agreement tests, new AST JSON layout and MathML roundtrip fuzz targets with committed seeds, `cargo-mutants` configuration and runner scripts, Stateright lifecycle/cache model checking, Kani bounded proofs, Miri contract checks, static layout determinism and unsafe-boundary guards, and a scheduled nightly verification workflow.

### Changed

- Scene schema version 3 is a deliberate 0.x breaking change: `Scene` now carries `text_runs`, `LAYOUT_VERSION` is 7, and v1/v2 Scene payloads are rejected without converters; paint geometry and path-only backend output remain unchanged.
- `ShapedGlyph.cluster` is now consistently a UTF-8 byte offset, including fallback shaping.

- C ABI capabilities now report host `c-abi` with truthful outputs `svg`, `rgba`, `canvas-commands` and `scene` plus font, layout, scene and cache operations, while the Android JNI host reports host `android-jni` with the same schema and an empty deviations list.
- Layout version 5 adds frame backgrounds, middle delimiters, fraction alignment, bold italic style and stroke-safe cancel bounds, and TeX `\fbox`, `\colorbox`, `\bcancel`, `\xcancel`, `\middle`, `\boldsymbol`, `\cfrac`, `\genfrac`, `\lang` and `\rang` are now supported.
- Capabilities schema versions now include `typst_math` and `omml`, and the documented format lists include `typst-math` and `omml`.
- Documentation sources, formula assets, schemas and the asset manifest moved from `docs/` to `website/`, and CI, GitHub Pages deployment and Just recipes now build and check the Astro site instead of Zensical.
- Documentation guides now describe the Astro staging, build, link checking and publishing workflow, and remove the legacy Zensical pipeline and Python tooling dependencies.
- Landing sections now use the approved Russian copy adaptation, clickable feature and formula cards, larger readable light-theme typography and a three-block architecture flow.
- C ABI capabilities now report `thread_model.serialized_access = true` for one engine handle, and Scene operations honor snapshotted output and raster limits.
- The WASM gzip size gate is now 900 KiB in CI, `Justfile`, README and EN/RU guides after adding OMML, TeX and Typst features.
- `just check` now also runs layout determinism and unsafe-boundary guards, compiles every fuzz target, and exposes focused `static-guards`, `fuzz-check`, `model-check`, `mutation-quick`, `mutation-full`, `miri` and `kani` recipes documented in EN/RU.
- Fast push and pull-request CI split from the scheduled and manual heavy suite in `.github/workflows/nightly.yml`, with shared Rust caching through `.github/actions/rust-cache` using `Swatinem/rust-cache@v2`, `cache-on-failure: true`, master-only saves and sccache for native jobs.
- The nightly mutation baseline reports surviving mutants as informational while build and toolchain failures remain fatal.

### Fixed

- OMML parsing now rejects overflowing matrix column counts before allocation, handles phantom `show` defaults and axis flags correctly, maps explicit `m:limLoc` to forced or suppressed limits, accepts trailing `m:ctrlPr`, rejects misplaced argument containers, validates XML characters, and classifies box alignment hints as document hints.
- MathML export preserves centered top and bottom attachments alongside corner scripts, emits standard `menclose` diagonal notation in the correct direction, and round-trips `displaystyle` on fractions; `mmultiscripts`, combined menclose notations, fraction alignment pairs and interior fenced delimiters are handled consistently.
- Math IR validation rejects conflicting strike fields, invalid fenced delimiter sizes and out-of-range grid augmentation boundaries.
- Cancel layout uses unified bounds and margins for all option combinations, keeps inverted crossing angles perpendicular, and replaces libm trig and square-root calls with deterministic polynomial and normalized Newton arithmetic.
- Typst math accepts numeric-only hex colors in color options, keeps `#text` wrapper spans and identifier boundaries accurate, and maps `macron` and `diaer` to their combining accents.
- C ABI JSON, Scene, SVG and RGBA outputs enforce `max_output_bytes`, `mw_render_rgba` enforces raster limits, and limits structs use Rust field offsets instead of hard-coded offsets.
- Android native libraries are linked for 16 KB pages, the AAR carries consumer ProGuard rules and header-derived ABI metadata, and the AAR checker verifies ELF alignment; Apple XCFramework builds verify every expected slice; Java and Swift hosts reject embedded NUL strings before native calls.
- Surface checkers strip comments and string literals, verify limits fields against `mw_limits_t`, and the Android emulator CI runs in software TCG mode on API 30 `default` images with fixed demo script paths.
- FFI limit field probing uses overflow-checked offset bounds.
- Pre-migration documentation URLs under `/how-to`, `/reference`, `/explanation`, `/tutorials` and `/examples` now redirect to their `/docs/` pages, and JSON schemas remain available under the old `/reference/schemas/` paths.
- Crate, npm bridge, demo and root READMEs now link to the migrated `/docs/` routes, and the link checker validates every README publication URL and schema `$id` target while rejecting legacy redirect links.
- Landing, documentation and standalone Playground now share one `SiteHeader` component with identical brand, `Home / Docs / Examples / Playground` navigation, language tabs, theme toggle, GitHub link, width and palette.
  Documentation keeps its search button and compact mobile sidebar button.
- Both READMEs now lead with a capability table, quick start, pipeline diagram, rendered formula gallery, host and workspace maps and honest syntax limits.
- The landing pipeline now supports hover, focus, keyboard selection and autoplay with substantive stage summaries, input badges, guarantee lists and IR/geometry/output contracts inside a fixed-height panel.
  Quick-start tabs cover CLI, Rust and Browser with Shiki highlighting, and landing links use a shared arrow-tile action pattern.
- The landing page links to the docs Examples page and platform adapter guide again, its cards point to the OpenType MATH layout, determinism and rendering target guides, quickstart names supported host integrations, the docs overview exposes common tasks, and the Playground and verification guides describe the current UI and CI checks.
- The publish-site guide documents the link checker and bilingual checks.

## [0.2.0] - 2026-12-20

### Added

- Added `ModelSceneBinding`, `ModelSceneGroupBinding` and `BindingOrigin` to `VirtualModel` with deterministic layout-written `scene_bindings` and `scene_group_bindings` covering Scene items and groups, plus `SourceIndex` and `SourceLocation` in `mathwright-ir` for one-based UTF-8 line and column lookup.
- Extended source-map population across all input frontends and improved TeX parser spans for atoms, arguments, groups and rows; `VirtualModel.validate` checks binding ranges, ordering, group uniqueness and block references while legacy `math-model/1` JSON without bindings still loads.
- `Capabilities` and `ValidationReport` contract with versioned schemas, input capabilities, outputs, operations, active limits, thread model and explicit platform deviations.
- Agent-first CLI commands `version`, `parse`, `validate`, `inspect`, `measure`, `verify` and `hash`, plus JSON envelopes, artifact SHA-256 metadata, filtered inspection and shared limit flags.
- `mathwright-agent` crate with `agent-response/1` envelopes, artifacts, engine identity and shared render operations, independent of render backends for non-render use.
- Backend-independent `InspectionFilter`, `filter_inspection`, `PixelMeasurements`, `scale_measurements`, `VerifyReport` and `verify_bytes` live in `mathwright-core` and are re-exported by the thin `mathwright` facade.
- `mathwright-agent` render features `svg`, `pdf`, `raster` and `render` select the required backends without pulling them for envelope-only use.
- Thin stdio MCP host `mathwright-mcp` exposing the same agent operations through JSON-RPC tools with confined file paths.
- Published JSON schemas for the response envelope, Math IR, virtual model, font metrics, measurements, diagnostics and capabilities.
- Structured diagnostic details for resource limits with `limit_name`, `limit` and `actual`, and for missing glyphs with font, glyph, context and required capability.
- Public documentation for agent workflows plus automated CLI, MCP and documentation example checks.
- CLI `capabilities` command and FFI `mw_engine_capabilities_json`, `mw_engine_parse_json`, `mw_engine_inspect_json`, `mw_engine_measure_json` and `mw_engine_validate_json` entry points.
- WASM `capabilities`, `parse`, `inspect`, `measure` and `validate` methods plus Node.js WASM smoke test.
- WASM render options accept any supported input format through the optional `format` field and an optional `color` hex string as the default color for items without an explicit color.
- Live browser Playground on the documentation site with TeX, UnicodeMath, MathML and AST JSON inputs, reactive live rendering, Render and Inspect data modes, render tabs, Parse, Inspect, Measure, Validate, Capabilities, Fonts and Exports tabs.
- Playground toolbar with input, font, size, display, live and Right/Below layout controls plus a persisted layout preference.
- Playground keeps the last valid render visible with a corner error badge and structured diagnostics when the current input fails.
- Playground Examples dialog under the editor with live SVG previews grouped by format, format badges and TeX marked as primary, covering TeX functions, matrices, cases, aligned equations, colors, delimiters, braces and text, UnicodeMath sums and roots, MathML formulas and AST JSON envelopes, nested nodes and presentation hints.
- Playground Canvas pan and zoom controls with reset shortcuts and Theme, Black, White and Custom ink colors.
- Playground PNG background presets and custom color picker with contrast-aware default ink.
- Playground partial text selection, Select all and selection-aware Copy for MathML and JSON output plus on-demand PDF download in the action row.
- Compact Playground redesign with a lower profile toolbar, focused labels and lightweight panel chrome.
- Documentation back-to-top button dims after a short pause and fades out until the next upward scroll.
- Full-width Playground documentation page with collapsed desktop navigation and hidden outline.
- Collapsible desktop documentation navigation and a clickable Mathwright header title.
- Binary persisted documentation theme toggle and GitHub source widget with repository stars in the header.
- Theme-aware landing formula stages with light and dark presentation, capability lists, an input formats table and direct documentation links.
- Examples page covering the CLI, Rust facade, C ABI, browser WASM, Node.js adapters, OpenHarmony, metrics, debugging and agent workflows.
- Documentation staging for the playground through the `wasm-pkg` CI artifact and `tools/stage_playground.sh`.
- OHOS `capabilitiesJson`, `parseJson`, `inspectJson`, `measureJson` and `validateJson` methods.
- `mathwright-node` crate with a `napi-rs` Node.js N-API adapter, package metadata, TypeScript declarations and Node smoke test.
- npm packages `@mathwright/core`, five `@mathwright/core-<platform>` binaries, `@mathwright/wasm` and the unscoped `mathwright` bridge with exact version pins.
- `@napi-rs/cli` build pipeline, generated loader/declaration checks, npm staging scripts, `npm pack` gates and Node/WASM consumer verification.
- Trusted-publishing release jobs with platform/core/wasm/bridge publishing, `next` verification and `latest` promotion.
- `just node-check` and `just npm-check` recipes and npm version updates in `just bump`.
- npm publishing guide and updated platform, surfaces, web and examples documentation.
- Host capability and validation tests plus platform adapter documentation with the host matrix and plugin boundaries.
- `mathwright-input` crate with the `Frontend` contract, `ParsedInput`, capabilities, loss classes, format registry and explicit auto-detection.
- AST JSON, MathML Core and UnicodeMath input frontends in addition to the reference TeX frontend.
- Shared conformance corpus across formats, error corpus, limits tests and property tests plus fuzz targets for every parser.
- Public `Engine::parse_input`, `layout_input`, `inspect_input` and `measure_input` APIs with format selection and loss reporting.
- CLI `--format` and `--inspect` flags plus loss and diagnostic details in JSON output.
- Input format support tables, loss matrix and error contract documentation in `docs/reference/input-formats.md`.
- `mathwright-ir` crate with versioned canonical Math IR, neutral nodes and roles, presentation hints, source map, diagnostics, validation and JSON roundtrip.
- `mathwright-model` crate with the public virtual model, block geometry, font metrics report and glyph coverage.
- `Engine::parse`, `layout_ir`, `inspect`, `measure`, `font_metrics`, JSON IR entrypoints and canonical MathML document conversion.
- Structured diagnostic contract with stable codes, stages, severity and source spans plus expanded resource limits for IR, grids, fonts and output.
- Automatic dependency-boundary tests for core contracts and canonical IR layers.

### Changed

- Scene schema version 3 is a deliberate 0.x breaking change: `Scene` now carries `text_runs`, `LAYOUT_VERSION` is 7, and v1/v2 Scene payloads are rejected without converters; paint geometry and path-only backend output remain unchanged.
- `ShapedGlyph.cluster` is now consistently a UTF-8 byte offset, including fallback shaping.

- Refreshed direct Rust dependencies to `napi 3.17.0`, `napi-derive 3.8.0`, `napi-build 2.7.0`, `sha2 0.11.3` and `smallvec 1.16.7` within the Rust 1.88 MSRV.
- Scene format version 2 makes `Stroke.color` optional so stroked paths inherit the host default or `currentColor` instead of hardcoding black.
- Layout version 2 reflects the Scene stroke color change, and v1 postcard payloads are upgraded on decode.
- Layout version 3 aligns radical overbars with the actual top of the selected radical glyph so tall variants never protrude above the vinculum.
- Layout version 4 sets radical degree indices in scriptscript style, raises them using `RadicalDegreeBottomRaisePercent` and balances excess radical sign height around the formula.
- The facade re-exports the leaf `Color` value type for constructing `RenderOptions` without exposing Scene types.
- `FontMetricsEntry.fingerprint` is now a lowercase hex string so metrics stay JSON and JavaScript safe.
- TeX parsing now lives in `mathwright-input` and produces canonical Math IR before layout, and the TeX-oriented expression tree remains internal to the TeX frontend.
- MathML accents and braces now emit standard base-first operator order so exported MathML parses back into equivalent layout.
- `MathwrightError` adds the `Frontend` variant with stable code, path and format fields, mapped to adapter code 11.
- Frontend input limits and diagnostics are shared through `InputLimits`, `InputError` and structured `Diagnostic` warnings.
- `LayoutOutput` now includes the public virtual model and structured diagnostics, and layout lowering validates canonical IR before building Scene.
- FFI status codes add `MW_ERR_IR` for canonical IR validation and conversion errors.
- The release workflow obtains short-lived crates.io tokens through Trusted Publishing and no longer requires a repository `CARGO_REGISTRY_TOKEN` secret.

### Fixed

- The TeX subset reference now lists only verified commands, documenting `\substack{...}` as a command rather than an environment, adding `\operatorname{name}` and removing claims for `\fbox`, `\colorbox`, `\bcancel`, `\xcancel`, `\middle`, `\boldsymbol`, `\cfrac`, `\genfrac`, `\lang` and `\rang`.
- Radical degree indices now render in scriptscript size raised near the upper-left of the radical sign instead of looking like a full-size coefficient.
- Radical signs now meet the underside of the radical overbar instead of leaving a protruding glyph tip above the bar.

## [0.1.0] - 2026-12-19

### Added

- Added `ModelSceneBinding`, `ModelSceneGroupBinding` and `BindingOrigin` to `VirtualModel` with deterministic layout-written `scene_bindings` and `scene_group_bindings` covering Scene items and groups, plus `SourceIndex` and `SourceLocation` in `mathwright-ir` for one-based UTF-8 line and column lookup.
- Extended source-map population across all input frontends and improved TeX parser spans for atoms, arguments, groups and rows; `VirtualModel.validate` checks binding ranges, ordering, group uniqueness and block references while legacy `math-model/1` JSON without bindings still loads.
- Cargo workspace skeleton with thirteen crates: core, font, scene, render, pdf, svg, raster, ffi, ohos, wasm, cli, fontgen, viewer and the `mathwright` facade.
- Workspace-wide dependency pins for read-fonts, skrifa, harfrust, postcard, tiny-skia and cbindgen.
- Workspace MSRV 1.88, edition 2024 and clippy lints denying `unwrap_used` and `expect_used` in libraries.
- `mathwright-scene` Scene v1 schema with glyph, rule and path items in `em`, semantic groups and hex colors.
- Versioned postcard wire format with `MWSC` magic and JSON serialization for golden tests.
- Scene invariant validation and property roundtrip tests.
- `mathwright-font` runtime `MATH` reader with `MATH` constants, cmap plus plane-1 style mapping, glyph metrics, italics corrections, variants and assemblies.
- Skrifa outline extraction into typed `PathCmd` lists in `em`.
- HarfRust text shaping for `\text{}`.
- `FontSet` registry with math and text fonts, default selection and SHA-256 based cache fingerprint.
- Bundled Latin Modern Math 1.959 and STIX Two Math fonts with provenance and licenses.
- Independent fontgen JSON oracles for both bundled fonts plus oracle comparison tests.
- Recursive descent TeX parser producing `Expr` IR with byte offsets, resource limits and `Unsupported` errors.
- Parser support for literals, Greek, operators, scripts, primes, fractions, radicals, delimiters, accents, environments, text, font styles, spacing, colors and style switches.
- Layout engine in `em` with y-up boxes, runtime `MATH` metrics, variants and assemblies, ink centering and TeX spacing.
- `Engine` facade with font registration, resource limits, LRU layout cache, deterministic Scene output and diagnostics.
- `mathwright-render` driver with `RenderBackend`, `RenderOptions`, viewport and glyph outline transform.
- Self-contained path-only SVG backend with `<title>`, `role="img"`, `aria-label`, currentColor support and deterministic number formatting.
- `mathwright` facade re-exporting the public API, Scene types and SVG backend.
- `mathwright` CLI with `render`, `golden`, `verify-font` and `corpus` subcommands and structured JSON errors.
- Golden corpus of 60 formulas with insta snapshots for Scene JSON and SVG, plus 32 expected-error cases.
- `golden --hash` aggregate SHA-256 over postcard scenes for cross-platform determinism checks.
- GitHub Actions CI with lint, cross-platform test matrix, golden and scene-hash jobs.
- Criterion benchmarks for layout, cached fraction hits, font registration, Scene serialization and SVG rendering.
- Fuzz targets for parse, layout, font registration and Scene decoding with a scheduled fuzz workflow.
- Golden corpus expanded to 218 formulas covering the full TeX subset plus 32 expected-error cases.
- Glyph assembly unit tests for extender repetition and MathML Core overlap compression rules.
- tiny-skia raster backend with straight and premultiplied RGBA output, optional PNG encoding and raster resource limits.
- Raster pixel golden tests and a raster performance benchmark.
- `mathwright render --png` output flag in the CLI.
- C ABI in `mathwright-ffi` with opaque engine and scene handles, struct-size versioned options, thread-local errors and panic capture.
- cbindgen generated `include/mathwright.h` plus C smoke test covering layout, SVG, RGBA, commands, serialization and error statuses.
- Scene to draw commands conversion in `mathwright-render` for canvas and Path2D hosts.
- `mathwright-wasm` adapter class with font registration, layout, draw commands, SVG and RGBA output plus browser tests and size gate.
- Static browser demo in `web-demo/` with SVG preview and error display.
- `align`, `align*`, `gather`, `gather*` and `split` environments covered by the corpus and colors covered by parser tests.
- WASI build of the CLI producing the same scene hash as native builds.
- `mathwright-ohos` N-API module with `MathWrightEngine`, font registration, layout, draw commands, SVG, RGBA, async RGBA with generation cancellation, PNG data URI and `dispose`.
- OHOS HAR staging script building `arm64-v8a` and `x86_64` libraries plus `index.ets` and `index.d.ts`.
- `ohos-demo/` ArkTS application with rawfile font loading, PixelMap display formula and inline ImageSpan plus integration guide.
- OHOS cross-build, symbol verification and HAR artifact job in CI.
- MathML Core accessibility serializer exposed as `to_math_ml` and `to_math_ml_with_display`, plus `render --mathml`.
- `verify-font --corpus` and `--reference` for byte-identical Scene comparison of subset fonts against a reference font.
- `deny.toml` license, ban and source policy checked with cargo deny.
- Radical signs now use OpenType MATH glyph variants and assemblies from the registered font, fixing shape and color inheritance in SVG and raster output.
- Path-only vector PDF backend `mathwright-pdf` with fixed page sizes, background color, metadata and alpha ExtGState support.
- `render --pdf`, the WASM `renderPdf` method and the facade `pdf` feature.
- `renderMathMl` WASM method for MathML Core output.
- Interactive `web-demo/` playground with SVG, Canvas, PNG, PDF and MathML tabs, font switching and downloads.
- Desktop `mathwright-viewer` application on eframe with live raster preview and SVG, PNG and PDF export.
- CLI `report` command generating a self-contained HTML corpus contact sheet.
- Diátaxis documentation tree under `docs/` covering tutorials, how-to guides, reference and explanation.
- MIT and Apache-2.0 license files linked from both READMEs.
- Publish metadata, bundled CLI font assets, packaged FFI header and `just publish-dry-run` for crates.io readiness.
- Tag-triggered crates.io release workflow validating the version tag and publishing the workspace with `CARGO_REGISTRY_TOKEN`, a resumable dependency-ordered publish script, plus the `just bump` and `just release --yes` recipes.

### Changed

- Scene schema version 3 is a deliberate 0.x breaking change: `Scene` now carries `text_runs`, `LAYOUT_VERSION` is 7, and v1/v2 Scene payloads are rejected without converters; paint geometry and path-only backend output remain unchanged.
- `ShapedGlyph.cluster` is now consistently a UTF-8 byte offset, including fallback shaping.

- CI runs on master pushes, pull requests and manual dispatches with per-ref concurrency, while Pages deploys only from the master ref.
- Exported JavaScript and ArkTS identifiers now use the canonical Mathwright capitalization: `MathwrightEngine`, `MathwrightError` and `parseMathwrightError`.
