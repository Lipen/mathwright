---
title: "CLI reference"
description: "The mathwright-cli crate builds the mathwright binary."
---

The `mathwright-cli` crate builds the `mathwright` binary.
It provides deterministic rendering, agent operations, golden snapshots, corpus statistics, font inspection and HTML reporting.

The embedded Latin Modern Math font is used when `--font` is omitted and the `bundled-lm-math` feature is enabled.
The feature is enabled by default for CLI builds.

## Global options

| Option | Meaning |
|---|---|
| `-h`, `--help` | Print help for the binary or a subcommand |
| `-V`, `--version` | Print the package version |

All JSON commands accept `--json` for the `agent-response/1` envelope.
See the [agent surface reference](../agent-surface/) for envelope fields, artifacts, diagnostics, limits and schemas.
`--profile` selects a limits profile before individual limit flags, and limit flags only tighten that profile.

## Common options

| Option | Default | Meaning |
|---|---|---|
| `--profile <PROFILE>` | `default` | Limits profile: `default` or `untrusted`, applied before individual limit flags |
| `--format <FORMAT>` | `tex` | Input format: `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` or `auto` |
| `--font <FONT>` | embedded Latin Modern Math | Path to an OpenType math font |
| `--display` | off | Use display style at the root |
| `--wrap-width <EM>` | none | Optional root display row wrapping width; inspect, measure, hash, render and verify |
| `--wrap-align <MODE>` | `center` | Wrapped display line alignment: `center` or `left`; requires `--wrap-width` |
| `--input-file <FILE>` | none | Read input bytes from a file instead of the positional argument |
| `--json` | off | Emit one `agent-response/1` envelope |

Input commands accept either a positional input or `--input-file`, not both.
The input is read as bytes, so non-UTF-8 input fails with a structured diagnostic.

## Preamble

`parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify` accept `--preamble <FILE>`.
The file is read as TeX on the host boundary, compiled with `Engine::compile_preamble`, and installed with `Engine::set_preamble`. The core never reads files.
The preamble supports `\newcommand`, `\renewcommand`, `\providecommand`, sequential `\def` parameters and `\DeclareMathOperator`/`\DeclareMathOperator*`.
Macro expansion is bounded by the active input limits and maps diagnostics back to the original formula spans.
Invalid preamble definitions and unsupported TeX programming exit with code 1 and structured engine diagnostics, while a missing or unreadable file exits with code 2 as an `io` host error.

## Limit flags

| Flag | Field |
|---|---|
| `--max-input-bytes` | `max_input_bytes` |
| `--max-scene-items` | `max_scene_items` |
| `--max-recursion-depth` | `max_recursion_depth` |
| `--max-depth` | `max_depth` |
| `--max-nodes` | `max_nodes` |
| `--max-source-map-entries` | `max_source_map_entries` |
| `--max-fonts` | `max_fonts` |
| `--max-font-bytes` | `max_font_bytes` |
| `--max-grid-rows` | `max_grid_rows` |
| `--max-grid-columns` | `max_grid_columns` |
| `--max-output-bytes` | `max_output_bytes` |
| `--max-assembly-extenders` | `max_assembly_extenders` |
| `--max-dimension-px` | `max_dimension_px` |
| `--max-pixels` | `max_pixels` |
| `--max-font-size-px` | `max_font_size_px` |
| `--max-cache-entries` | `max_cache_entries` |

A value above the selected profile limit is rejected instead of loosening protection.

## `version`

```text
mathwright version [--json]
```

Prints `mathwright` version, build hash, schema versions and the response schema version.
With `--json` the payload is the same `engine` object used in every response envelope.

## `capabilities`

```text
mathwright capabilities [--json]
```

Without `--json` the command prints the raw `capabilities/1` host document as pretty JSON.
With `--json` the document is wrapped in the common envelope.
It lists schema versions, supported input formats, outputs, active limits, limits profiles, thread model and the determinism flag.

## `parse`

```text
mathwright parse [OPTIONS] [INPUT]
```

Parses input into canonical Math IR with source map and diagnostics.
The result is `ParsedInput` with `schema_version`, the `MathIrDocument`, selected format, source map and diagnostics, where losses appear as warning diagnostics with `details.loss`.
The `--format auto` option uses deterministic detection and fails with `auto_format_ambiguous` when detection is ambiguous.
Parse failures return `ok: false` and diagnostics with `code`, `stage`, `severity`, `message`, `span`, optional `line`, `column`, `format` and `path`, and `details` holding command or limit data.

## `validate`

```text
mathwright validate [OPTIONS] [INPUT]
```

Validates input without layout or rendering.
The result is `ValidationReport` with `valid`, `format` and `diagnostics`.
An invalid input returns `ok: false`, keeps the report in `result` and exits with code 1.

## `inspect`

```text
mathwright inspect [OPTIONS] [INPUT]
```

Inspects canonical IR, virtual model, the font report and diagnostics without a render backend.

| Option | Default | Meaning |
|---|---|---|
| `--section <SECTION>` | all | Restrict output to one or more of `document`, `model`, `fonts`, `diagnostics` |
| `--depth <DEPTH>` | unlimited | Limit the virtual-model block tree depth |
| `--limit <LIMIT>` | unlimited | Slice known lists and add pagination metadata |
| `--offset <OFFSET>` | `0` | Start offset for list pagination |
| `--font <FONT>` | embedded Latin Modern Math | Font used for metrics and coverage |

`--section` accepts repeated values or a comma-separated list.
The `model` section includes `scene_bindings`, `scene_group_bindings`, block geometry and source spans.
Pagination metadata contains `offset`, `limit`, `truncated` and optional `depth`.

## `measure`

```text
mathwright measure [OPTIONS] [INPUT]
```

Measures inline layout geometry without rendering.
The result contains `schema_version`, explicit `units: "em"`, width, ascent, descent, height, `baseline`, `ink_bounds` and `layout_fingerprint`.
With `--size <SIZE>` the result also contains `pixels` with `units: "px"`, `px_per_em` and scaled geometry.

## `fragments`

```text
mathwright fragments [OPTIONS] [INPUT]
```

Returns `inline-fragments/1` JSON with self-contained breakable fragments of the root row, their local metrics and paths, inter-fragment gaps and break priorities.
The operation rejects display wrap flags because fragments are independent of display wrapping.
The same result is available in Rust, C ABI, C++, JVM, Android, Apple, WASM, Node and OHOS.

## `export`

```text
mathwright export [OPTIONS] [INPUT]
```

Exports input into deterministic single-line TeX, UnicodeMath or OMML text with the same input formats as `parse`.
`--from` is an alias of `--format`, and `--to` accepts `tex`, `unicodemath` or `omml` and defaults to `tex`.
`--display` passes the display style hint for input parsing and selects the `m:oMathPara` wrapper for OMML, while `--preamble <FILE>` applies the same bounded TeX preamble to TeX input.

| Option | Default | Meaning |
|---|---|---|
| `--from`, `--format <FORMAT>` | `tex` | Input format: `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` or `auto` |
| `--to <FORMAT>` | `tex` | Target text format: `tex`, `unicodemath` or `omml` |
| `--display` | off | Use display style for input parsing |
| `--input-file <FILE>` | none | Read input bytes from a file instead of the positional argument |
| `--json` | off | Emit the agent response envelope |

Without `--json` the command prints the exported formula text to stdout.
With `--json` the envelope result contains `text`, `format` and `losses`.
Each loss contains a stable `code`, the originating `node_id` and a `message`. Loss codes are listed in the [input formats reference](../input-formats/).
Input errors return the same numeric status codes and byte offsets as `parse`.

## `speech`

```text
mathwright speech [OPTIONS] [INPUT]
```

Builds the neutral `speech/1` plan from any supported input format and renders basic English speech text.
Without `--json` the command prints the English text to stdout.
With `--json` the envelope result contains `text` and the validated `speech/1` `document` with `NodeId` and source spans.

| Option | Default | Meaning |
|---|---|---|
| `--from`, `--format <FORMAT>` | `tex` | Input format: `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` or `auto` |
| `--display` | off | Use display style for input parsing |
| `--input-file <FILE>` | none | Read input bytes from a file instead of the positional argument |
| `--json` | off | Emit the agent response envelope |

The built-in English renderer is a basic deterministic reference and fallback, not a replacement for SRE, MathCAT or another speech-rule engine.

## `render`

```text
mathwright render [OPTIONS] <INPUT>
```

`<INPUT>` is a formula in the format selected by `--format`.
When `--format` is omitted, TeX input has no `$` delimiters.
`--wrap-width <EM>` enables opt-in root display row wrapping in `em` and requires `--display`. `--wrap-align left` or `center` selects line alignment and requires `--wrap-width`.
Shell quoting protects backslashes and primes.

| Option | Default | Meaning |
|---|---|---|
| `--inspect` | off | Legacy inspection output without rendering |
| `--size <SIZE>` | `24` | Font size in pixels per `em`, or points per `em` for PDF |
| `--color <COLOR>` | host default | Named color or `#RGB`, `#RRGGBB`, `#RRGGBBAA` |
| `--svg <SVG>` | none | Write a self-contained SVG file |
| `--png <PNG>` | none | Write an RGBA PNG file through tiny-skia |
| `--pdf <PDF>` | none | Write a vector PDF document (path-only by default) |
| `--pdf-text` | off | Add a Type3 text layer with ToUnicode to PDF output. Requires `--pdf` |
| `--rgba <RGBA>` | none | Write raw straight RGBA bytes |
| `--commands <COMMANDS>` | none | Write Canvas and Path2D draw commands as JSON |
| `--mathml <MATHML>` | none | Write a MathML Core element |
| `--scene <SCENE>` | none | Write Scene data as `.json` or postcard bytes |
| `--json` | off | Emit the agent response envelope |

Named colors accepted by `--color` are `black`, `white`, `red`, `green` and `blue`.
Hex colors accept three, four, six or eight digits, with or without a leading `#`.
When `--color` is omitted, SVG output uses `currentColor` so it inherits the host text color.
When `--color` is given, SVG output embeds the explicit color. `--size` must be finite and in `(0, 512]`.

Multiple output flags can be combined in one invocation and share a single layout pass.
The envelope `artifacts` array contains kind, format, size, SHA-256 and engine version for every rendered artifact.
Raster artifacts also contain `width` and `height`.
When an output path is given, the artifact record includes `path`.

When no file output flag and no `--json` flag is given, the SVG string is printed to stdout. `--inspect` without `--json` prints the `Inspection` payload, while `--inspect --json` wraps it in the envelope.
Loss entries carry a class such as `approximated_hint` or `dropped_attribute`, a stable code, a message and an optional source span or path.

The `.json` extension selects pretty JSON for `--scene`.
Other extensions write the deterministic postcard wire format with the `MWSC` magic prefix.
`--scene` writes the internal Scene format for diagnostics, golden comparisons and tests. Agent render artifacts are SVG, PDF, PNG, RGBA, Canvas commands and MathML.

## `hash`

```text
mathwright hash [OPTIONS] [INPUT]
```

Hashes one deterministic artifact for an input.
The default artifact is `svg` and `--artifact` accepts `svg`, `pdf`, `png`, `rgba`, `canvas-commands` and `mathml`.
With `--json` the result is one `Artifact` record and the same record appears in `artifacts`.
Without `--json` the command prints only the lowercase SHA-256 hex digest.

## `verify`

```text
mathwright verify [OPTIONS]
```

Verifies a single file or the corpus for valid layout, expected errors and deterministic output.

| Option | Default | Meaning |
|---|---|---|
| `--file <FILE>` | none | Verify one input file instead of the corpus |
| `--corpus [DIR]` | `tests/corpus` | Verify the corpus directory, alias `--dir` |
| `--format <FORMAT>` | `tex` | Input format for `--file` |
| `--display` | off | Use display style for `--file` |
| `--expect-error` | off | Require `--file` to fail parsing or layout |
| `--font <FONT>` | embedded Latin Modern Math | Font used for verification |

File verification reports `file`, `format`, `expect_error`, `valid`, `matched` and `deterministic`.
Corpus verification reports `corpus`, `formulas`, `expected_errors`, `failed` and `deterministic`.
A mismatch exits with code 1 and returns `ok: false` with diagnostics.

## `golden`

```text
mathwright golden [OPTIONS]
```

| Option | Meaning |
|---|---|
| `--update` | Rewrite insta snapshots in place |
| `--hash` | Print the aggregate SHA-256 of postcard Scene serializations |
| `--font <FONT>` | Font used for every formula |
| `--dir <DIR>` | Corpus directory, defaults to `tests/corpus` |

The command checks Scene JSON and SVG snapshots for every top-level `.tex` file in the corpus directory. `--update` re-executes the CLI with `INSTA_UPDATE=force` to rewrite snapshots. `--hash` does not inspect snapshots and is used by the cross-platform determinism job.

## `verify-font`

```text
mathwright verify-font [OPTIONS] <FONT>
```

| Option | Meaning |
|---|---|
| `--json` | Emit the report as JSON |
| `--corpus <CORPUS>` | Compare candidate Scenes against a reference font over a corpus directory |
| `--reference <REFERENCE>` | Reference font for `--corpus`, defaults to the embedded Latin Modern Math |

The text report lists glyph count, Unicode code point count, TeX symbol coverage, plane-1 style coverage, `MATH` constants and vertical and horizontal stretchy constructions.
With `--corpus`, every top-level formula is laid out with both fonts and compared as postcard bytes.
Any mismatch is printed to stderr and the command exits with code 1.

## `corpus`

```text
mathwright corpus [OPTIONS]
```

| Option | Meaning |
|---|---|
| `--font <FONT>` | Font used for every formula |
| `--dir <DIR>` | Corpus directory, defaults to `tests/corpus` |
| `--parallel` | Lay out formulas in parallel with rayon |

The command lays out top-level formulas and expected-error cases under `<dir>/errors`.
It prints a JSON summary with `formulas`, `expected_errors`, `failed`, `glyph_items`, `rule_items` and `path_items`.
A failed formula or an error case that unexpectedly succeeds causes exit code 1.

## `report`

```text
mathwright report [OPTIONS]
```

| Option | Default | Meaning |
|---|---|---|
| `--font <FONT>` | embedded Latin Modern Math | Font used for every formula |
| `--dir <DIR>` | `tests/corpus` | Corpus directory |
| `--out <OUT>` | `mathwright-report.html` | Output HTML path |
| `--size <SIZE>` | `28` | Scale in pixels per `em` for inline SVG previews |
| `--limit <LIMIT>` | none | Maximum number of formulas included |

The report is a self-contained HTML contact sheet with formula source, inline SVG and metrics.
Failed formulas are shown as error cards and cause exit code 1.

## Corpus file format

Top-level files are `*.tex` files sorted by path.
A file may start with `% inline` or `% display` on its own line to override the default display style.
Leading and trailing whitespace in the TeX source is trimmed.
Error cases live in `<dir>/errors` and are expected to fail layout.

## Error output

With `--json`, every failure including argument parsing, usage, file I/O, parse, layout, rendering, limit and serialization errors keeps stdout as one `agent-response/1` envelope with `ok: false` and structured diagnostics, while stderr stays free of JSON error payloads.
Diagnostics carry `code`, `stage`, `severity`, `message`, `span`, optional `line`, `column`, `format` and `path`, and `details`.
Host usage errors use `invalid_argument` with stage `host`, and file I/O errors use `io` with stage `host`.
Preamble diagnostics set `details.source = "preamble"` and include a top-level `path` for file preambles.
Without `--json`, engine errors print structured `Diagnostic` JSON to stderr and host or usage errors print a plain `mathwright: ...` line.

Resource-limit diagnostics carry `details.limit_name`, `details.limit` and `details.actual`.
Missing-glyph diagnostics carry `details.glyph_font`, `details.glyph_code_point` or `details.glyph_id` or `details.glyph_name`, and `details.context`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success with `ok: true` in JSON mode |
| 1 | Engine error, preamble compile error, failed validation or verification mismatch |
| 2 | CLI usage, environment, font path or file I/O host error |
