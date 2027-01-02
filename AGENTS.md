# AGENTS.md

This file is the living engineering notebook for agents and contributors.
Update it when a durable convention, pitfall or workflow is discovered.
Keep it current and concise.

## Project

Mathwright is a deterministic cross-platform math formula rendering engine written in Rust.
The pipeline is TeX, AST JSON, MathML, UnicodeMath, AsciiMath, OMML or Typst math -> `mathwright-input` -> canonical `MathIrDocument` -> `mathwright-core` layout -> `Scene` -> `mathwright-render` -> SVG, PDF, raster or draw commands.
`Scene` stores glyph ids, rules and paths in `em` units.

Workspace crates are listed in `Cargo.toml`.
Every crate directory has a `README.md`, and every manifest sets `readme = "README.md"`.

| Path | Role |
|---|---|
| `src/` (`mathwright`) | public facade re-exporting the stable API |
| `crates/mathwright-contract` | contract versions, input identifiers and public schema registry |
| `crates/mathwright-ir` | canonical Math IR, diagnostics, source map and validation |
| `crates/mathwright-input` | frontends and loss reporting for TeX, AST JSON, MathML, UnicodeMath, AsciiMath, OMML and Typst math |
| `crates/mathwright-model` | virtual model, block geometry and font metrics |
| `crates/mathwright-core` | layout, `Engine`, limits, cache, inspection and exports |
| `crates/mathwright-speech` | neutral `speech/1` plan and optional basic English renderer |
| `crates/mathwright-font` | `FontSet`, `MathFontProvider`, read-fonts, skrifa and HarfRust integration |
| `crates/mathwright-scene` | Scene schema, postcard and JSON serialization |
| `crates/mathwright-render` | `RenderBackend` contract, `render_scene` and draw commands |
| `crates/mathwright-svg`, `-pdf`, `-raster` | output backends |
| `crates/mathwright-agent`, `-cli`, `-mcp` | `agent-response/1`, CLI commands and stdio MCP host |
| `crates/mathwright-ffi` | C ABI (`mw_*`), generated headers, C++ wrapper source and optional JNI feature |
| `crates/mathwright-node`, `-wasm`, `-ohos` | JavaScript and OpenHarmony adapters |
| `crates/mathwright-viewer` | optional desktop viewer, excluded from default workspace members |
| `crates/mathwright-fontgen` | static table generator and test oracle |
| `android/`, `java/`, `apple/`, `ohos/`, `cpp/` | native host bindings and packaging |
| `demos/android/`, `demos/ohos/` | native demo applications |
| `website/` | Astro and Starlight documentation site and landing page |
| `playground/` | standalone browser Playground source |
| `tests/corpus/` | formula corpus for golden, determinism and verification checks |

## Hard rules

1. Core parsing and layout never knows about pixels, platforms, FFI, font binary formats or file paths.
2. Scene is the only contract between layout and output backends.
3. Scene glyph items carry glyph ids, not characters, while semantic text lives in `Scene.text_runs`.
4. All Scene coordinates are in `em` of the base size, baseline at `y = 0`, with y pointing up.
5. No system font fallback for math glyphs, and a missing math glyph is `MissingGlyph`.
6. A missing stretched variant falls back to a scaled base glyph of the same font plus a warning.
7. Layout determinism uses only `+ - * /` on f64 and single-threaded execution, never HashMap iteration order.
8. Same input must produce a bit-identical Scene across platforms.
9. Serialization schemas are append-only.
10. Incompatible Scene changes bump `SCENE_FORMAT_VERSION`, and during 0.x older Scene payloads are rejected without converters.
11. `unsafe` lives only in `mathwright-ffi`, `mathwright-ohos` and `mathwright-wasm`.
12. Clippy denies `unwrap_used` and `expect_used` in library code, while tests may allow them.
13. Public items have rustdoc, and `missing_docs` is warned workspace-wide.
14. MSRV is 1.88 and edition is 2024.
15. Dependency pins live in `[workspace.dependencies]`.
16. Bump `LAYOUT_VERSION` whenever default layout output changes.
17. Never bump the release version or edit released changelog headings without explicit user approval.
18. Do not add a third-party notices document, and keep the project independent.

## Style rules

- Commit messages are a single line with a conventional lowercase imperative subject and no body.
- Comments and Markdown use one sentence per line.
- Do not word wrap prose.
- Avoid em dashes and semicolons in prose.
- Public artifacts describe current behavior positively.
- Remove throwaway scripts and stale files before committing.
- Keep the tree clean and do not commit private planning notes.

## Commands

```sh
just check            # fmt, clippy, tests, static guards, docs and fuzz compile
just check-docs       # docs build, links, i18n, browser checks
just check-element    # WASM build and <mathwright-formula>/SSR browser contract
just check-node       # Node binding build, types and smoke tests
cargo run -p mathwright-cli -- golden
just docs             # Astro dev server
just docs-build       # staged site build
just docs-preview     # preview built site
just release --yes [VERSION]
just release-publish --yes [VERSION]
```

For feature work, prefer a separate worktree and land through fast-forward only.
Use `git rebase` for integration and avoid merge commits.

## Core contracts

- Contract identifiers and internal versions live only in `crates/mathwright-contract/src/lib.rs`, and `tools/check_versions.py` checks schema and version consistency.
- `RequestOptions` covers format, display, request-scoped preamble, limits and inspection filter.
- Layout-only wrapping lives in `LayoutRequestOptions { request, wrap }`.
- `WrapOptions` stores width in hundredths of an `em` plus `WrapAlign` with `Center` default and `Left` alternative.
- `Engine` cache keys include input, format, display, wrap width and alignment, preamble fingerprint, effective limits, layout version and font fingerprint.
- `set_limits`, `set_limits_profile`, `reset_limits` and preamble changes clear the cache.
- Layout math stays on deterministic f64 arithmetic, and trig and sqrt helpers live in `layout/misc.rs` instead of libm.
- Layout boxes use `em` at current scale, and `BuildCtx::scale` is `1.0` at root, `script_scale(level)` in scripts and `0.82` in text-style fractions.
- `GlyphItem.size` stores operand scale while glyph outlines stay in font `em`.
- Fractions, scripts, radicals and delimiters read `MATH` constants through `MathFontProvider::constant`, and percentage constants are not divided by units per em.
- `Scene.text_runs` contains sorted non-overlapping ranges over glyph items, and `ShapedGlyph.cluster` is a UTF-8 byte offset.
- PDF text mode maps only the primary glyph of a multi-glyph run through ToUnicode and emits no root `ActualText` span.
- `MathFontProvider::outline` returns `Option<Arc<[PathCmd]>>`, and `mathwright-font` owns `MathwrightError` because it is the lowest crate that needs it.
- `FontSet::register_text_font` does not select defaults, so the engine and C ABI require explicit default selection, while JavaScript wrappers auto-select the first registered text font.

## Frontends, diagnostics and exports

- Frontends live under `mathwright-input`, and `auto` never selects AsciiMath.
- TeX delimiter commands must be updated in `vocabulary.rs`, `delimiter_glyph`, `delimiter_source`, `is_delimiter_prefix`, EN/RU `tex-subset.md` and delimiter tests.
- Built-in TeX extensions resolve through `crates/mathwright-input/src/extension.rs::builtin_registry`, and adding extension commands requires tests, docs and golden checks.
- Bounded TeX preambles support `\newcommand`, `\renewcommand`, `\providecommand`, sequential `\def` parameters and `\DeclareMathOperator`, and the core never reads files.
- Typst math accepts option literals with `#` prefix and rejects arbitrary code expressions.
- `Diagnostic` and `ErrorInfo` share `code`, `stage`, `message`, `span`, `line`, `column`, `format`, `path` and `details`, and offsets are UTF-8 bytes.
- `Loss` is represented as a warning diagnostic carrying `details.loss`.
- Canonical TeX, UnicodeMath, OMML and MathML exports live in `mathwright-core`, and CLI `export` and host `exportText` use them.
- TeX exports round-trip every corpus formula with zero losses and identical Scenes.
- `speech/1` lives in `mathwright-speech`, and hosts expose plans and reference English text without synthesizing audio.
- TeX `\nobreak` and `\allowbreak` attach `Presentation.break_before` hints to the following atom, override automatic gap priorities in inline fragments and display wrapping, and leave normal layout geometry unchanged.
- `examples/markdown-ssr/remark-mathwright.mjs` is the reusable remark transformer for server-rendered `<mathwright-formula>` HTML and accepts an injectable renderer for tests.

## Hosts and bindings

- C ABI option structs use `struct_size` probing and explicit `mw_*_init` helpers, and `include/mathwright.h` and `crates/mathwright-ffi/include/mathwright.h` must stay identical.
- Keep `cpp/include/mathwright.hpp` and `crates/mathwright-ffi/include/mathwright.hpp` identical.
- `mw_request_options_t` is append-only, and `wrap_width` and `wrap_align` are honored only by layout-producing operations, while parse, validate, render MathML, export and speech reject wrap settings.
- FFI entry points catch panics and report `MW_ERR_INTERNAL`, and error snapshots in thread-local `mw_last_error_info()` contain structured fields, including optional spans and `details_json`.
- Every host reports `capabilities/1` with the same inputs, outputs, limits, profiles, schemas and error kinds.
- JavaScript hosts use `RequestOptions` for parse and export operations and `LayoutOptions extends RequestOptions` for layout and rendering options.
- `<mathwright-formula>` lives in `crates/mathwright-wasm/element.js`, shared pure helpers live in `element-shared.js`, and `ssr.js` must never enter browser branches.
- Display formulas scroll horizontally by default, `fit="scale"` shrinks them to the container width, `wrap-width` enables opt-in root display row wrapping, and `wrap-align` selects centered or left alignment.
- Inline formulas remain width-fitted for baseline alignment, and inline `wrap-width` is rejected.
- `mathwright-core` exposes `layout_inline_fragments` and `Engine::layout_inline_fragments_request` for the public `inline-fragments/1` schema. Only the root `Row` splits into self-contained draw-command fragments with gaps and break priorities, nested constructs stay atomic, and hosts own paragraph line breaking.
- Inline fragments are exposed as `inlineFragments` in WASM, Node and OHOS, `mw_engine_inline_fragments_json` in C ABI and C++, `inlineFragments` in JVM, Android and Apple, and `mathwright fragments` in CLI and MCP. Wrap options are rejected for this operation.
- The SSR subpath renders declarative shadow DOM and skips initial WASM/font loading only when the SSR key matches, while any mutation or explicit `render()` uses the client path.
- Android AARs include base and Compose flavors, and Compose `MathBlock`/`MathText`/`MathEditor` draw from `draw-commands/1`.
- The Android demo Reader is a Compose page with `MathText`/`MathBlock`, `SpeechHelper` playback controls and formula actions, and `SpeechHelper.setSpeechRate` applies the configured rate to queued and active utterances. Paragraph taps select a reader passage only while the reader sheet is open or playback is active; once the sheet is closed and playback is stopped, taps do nothing and Compose text selection works as usual.
- JVM host lives in `java/` on Java 22+ using Foreign Function and Memory API, Apple host lives in `apple/`, and OHOS N-API module must match the `.so` name.
- OHOS never unloads its Rust library because emulated TLS makes `dlclose` crash.
- Android and Swift hosts reject embedded NUL bytes before native calls.
- Release archives, npm staging, Android AARs and Swift XCFramework checks are scripted under `tools/` and `.github/workflows/`.

## Documentation and site

- Documentation uses Diátaxis under `website/src/content/docs/docs/` with Russian mirrors under `website/src/content/docs/ru/docs/`.
- Every prose sentence stays on one line, without semicolons or em dashes.
- Update both `README.md` and `README.ru.md` when public capabilities change.
- Update `CHANGELOG.md` under `[Unreleased]` for user-visible changes.
- `website/assets/formulas.tsv` drives committed formula assets, so use `just docs-render-assets` and `just check-docs-assets`.
- The README hero uses compact composed banners `website/assets/readme/hero-light.png` and `hero-dark.png` rendered with embedded site fonts and real Mathwright formula output, and the Playground section uses `website/assets/readme/playground.png`.
- Landing and Playground are standalone Astro routes, so update `website/scripts/check-browser.mjs` when UI behavior changes.
- Landing quick-start code tabs animate `.mw-code__frame` to the active panel height, keep the active note pinned to the animated bottom edge, reserve the tallest panel height on `.mw-code` above 820px, and fit the active panel without reserved blank space on narrow screens.
- `<mathwright-formula>` and SSR browser contracts live in `website/scripts/check-element-browser.mjs`.
- Published schemas live in `website/assets/schemas/`, and `tools/check_site_links.py`, `tools/check_i18n.py`, `tools/check_docs_versions.py` and `tools/check_llms.py` guard the site.

## Verification and release

- `just check` is the fast repository gate, so run it before committing.
- Corpus golden snapshots are checked by `cargo run -p mathwright-cli -- golden`, not by `cargo test`.
- Formal verification uses Stateright for lifecycle models, Kani for pure predicates and Miri for selected contract tests under `verification/`.
- Nightly workflows cover heavy platform and mutation checks, while mutation, fuzz, Miri, Kani and cross-build jobs set `sccache: false`.
- `just release --yes [VERSION]` bumps, checks, commits and pushes `master`, then waits for CI without creating a tag.
- `just release-publish --yes [VERSION]` dispatches `release.yml` from `master`, and the workflow publishes crates and npm packages before creating the tag and GitHub Release.
- `just release-publish` without `--yes` is a preflight, and `--dry-run` prints the plan.
- `tools/bump.sh` updates workspace versions, internal pins, lockfiles and packaged host versions.
