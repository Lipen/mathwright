---
title: "Agent surface reference"
description: "Mathwright exposes one deterministic operation set to models, agents and automation."
---

Mathwright exposes one deterministic operation set to models, agents and automation.
The `mathwright-agent` crate owns the envelope, artifact and shared render contracts, and the thin `mathwright` facade re-exports backend-independent core helpers.
`mathwright-agent` builds without any render backend for envelope, capability, inspection and verification use, while `svg`, `pdf`, `raster` and `render` features enable artifact rendering.
Inspection filters, pixel measurement scaling and verification live in `mathwright-core` and remain available from the facade without a render backend.
The CLI, the Rust API and the MCP host share the same inputs, limits, diagnostics and JSON conventions.
The internal Scene is never part of this public JSON contract.
A machine-readable documentation index for models is published at [`llms.txt`](/mathwright/llms.txt).

## Response envelope

Every command with `--json` writes one `agent-response/1` envelope to stdout.
Successful operations set `ok` to `true` and return their payload in `result`.
Failed operations set `ok` to `false`, keep stdout as valid JSON and put structured diagnostics in `diagnostics`.
With `--json`, every CLI failure including argument parsing, usage and file I/O writes one failure envelope to stdout.
Process exit code `0` appears only with `ok: true`, exit code 1 reports engine or verification failures and exit code 2 reports CLI usage, environment or file I/O host errors.

```json
{
  "schema_version": "agent-response/1",
  "ok": true,
  "result": {},
  "diagnostics": [],
  "artifacts": [],
  "engine": {
    "version": "0.6.0",
    "build_hash": "local",
    "schemas": {
      "math_ir": "math-ir/1",
      "model": "math-model/1",
      "fonts": "fonts/1",
      "tex": "tex/1",
      "ast_json": "ast-json/1",
      "mathml": "mathml/1",
      "unicode_math": "unicodemath/1",
      "typst_math": "typst-math/1",
      "omml": "omml/1",
      "ascii_math": "asciimath/1",
      "diagnostic": "diagnostic/1",
      "measurements": "measurements/1",
      "draw_commands": "draw-commands/1",
      "parsed_input": "parsed-input/1",
      "inspection": "inspection/1",
      "validation": "validation/1",
      "speech": "speech/1",
      "inline_fragments": "inline-fragments/1"
    }
  }
}
```

`capabilities/1` lists the public contracts, while internal Scene and layout versions stay internal.
The `diagnostics` array is shared with the library and every platform adapter.
Each diagnostic uses `diagnostic/1` with `code`, `stage`, `severity`, `message`, `span`, optional `line`, `column`, `format` and `path`, and `details`.
Command, resource-limit and missing-glyph data live in the `details` object rather than as flattened fields.
An unsupported command uses `{"command": "..."}`, a resource limit uses `{"limit_name": "input_bytes", "limit": 4, "actual": 5}`, and a missing glyph uses `glyph_font`, a glyph code point, glyph id or glyph name, and `context`.
Losses are warning diagnostics with `details.loss` and top-level `path`, not a separate `losses` wire object.
Host-level usage errors use `code = "invalid_argument"` and `stage = "host"`, while file I/O errors use `code = "io"` and `stage = "host"`.
Preamble errors set `details.source = "preamble"` and include a top-level `path` for file preambles.

## Operations

| Command | Purpose | Result payload |
|---|---|---|
| `version` | Build and schema identity | Engine version, build hash and schema versions |
| `capabilities` | Host contract and limits | `capabilities/1` document, or the envelope with `--json` |
| `parse` | Input to canonical Math IR | `ParsedInput` with `schema_version`, document, source map and diagnostics |
| `validate` | Parse check without layout | `ValidationReport` with `schema_version`, validity, format and diagnostics |
| `inspect` | IR, virtual model, fonts and diagnostics | `Inspection` with `schema_version`, optionally filtered |
| `measure` | Inline layout metrics without rendering | `Measurements` in `em` with `baseline`, `ink_bounds`, `layout_fingerprint` and optional pixel payload |
| `fragments` | Breakable inline fragments for a host paragraph engine | `inline-fragments/1` with fragments, gaps and break priorities |
| `render` | Vector, raster and semantic artifacts | Metrics, diagnostics and artifact metadata |
| `hash` | Deterministic artifact fingerprint | One `Artifact` record with SHA-256 |
| `verify` | Corpus or file property check | Formula, error and determinism report |

The CLI also provides `export`, which writes deterministic TeX, UnicodeMath or OMML text for parsed input and returns `text`, `format` and `losses` in the same envelope.
The `speech` command returns basic English speech text in plain mode and `{ text, document }` with the validated `speech/1` plan in `--json` mode.

`parse`, `validate`, `inspect`, `measure`, `fragments`, `hash` and `verify` accept `--input-file` or a positional input where applicable.
All operations default to `tex`.
Input format selection uses `--format` with `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` or explicit `auto`.
`auto` runs only when selected and never overrides an explicit format.
`inspect` and `measure` work without a render backend.
Request-scoped TeX preambles enter through `--preamble <FILE>` in CLI and through `preamble` or `preamble_file` in MCP.

## Artifacts

`render` and `hash` report artifact metadata in the envelope `artifacts` array.
Each artifact contains `kind`, `format`, `size`, `sha256` and `engine_version`.
Raster artifacts also report `width` and `height`.
When an output path is supplied, the artifact record includes `path`.

| Kind | Format | Notes |
|---|---|---|
| `svg` | `svg` | Path-only vector SVG without embedded fonts, using `currentColor` when no color is supplied |
| `pdf` | `pdf` | Vector PDF with resolved colors |
| `png` | `png` | Encoded PNG |
| `rgba` | `raw-rgba` | Straight RGBA bytes plus pixel dimensions |
| `canvas-commands` | `json` | `draw-commands/1` JSON for Canvas and Path2D |
| `mathml` | `mathml` | Accessibility MathML Core document |

The SHA-256 is computed over the exact artifact bytes.
Repeated runs with the same input, font bytes, options and build produce identical hashes.

`canvas-commands` uses the public `draw-commands/1` schema with snake_case fields `schema_version`, `units`, `paint`, `width`, `height`, `ascent`, `descent` and `items` containing `d`, `fill`, `stroke` and `stroke_width`.
The agent renderer emits pixel units by default.
When `--color` is supplied, paint is resolved to explicit CSS hex values.
Without `--color`, default ink uses `currentColor` and explicit scene colors remain hex.
Other hosts can request `units: "em"` and `paint: "theme"` through their draw options so one layout is rescaled and rethemed without layout work.

## Limits

Resource limits are reported by `mathwright capabilities --json` with active limits and two named profiles in `limits_profiles`.
The profiles are `default` and `untrusted`, with exact values listed in the [errors and limits reference](../errors-and-limits/).
CLI accepts `--profile <default|untrusted>` before individual limit flags.
CLI limit flags only tighten the selected profile and never disable protection.
Rejected values above the selected profile produce a usage error.
MCP formula tools default to the `untrusted` profile and accept another profile plus a partial `limits` object for one call.

| Flag | Field |
|---|---|
| `--profile` | Named profile applied before individual limits |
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

For untrusted input the recommended flow is `validate` first with the chosen profile and preamble, then `render` or `layout` with the same policy.

## Inspection filters

`inspect` accepts section and size controls for large outputs.
`--section` selects one or more sections from `document`, `model`, `fonts` and `diagnostics`.
`--depth` limits the virtual-model tree depth.
`--limit` and `--offset` paginate lists and add a `pagination` object with `offset`, `limit`, `truncated` and optional `depth`.
The filtered result stays valid JSON and keeps the same field names for selected sections.

## Comparison rules

Artifact comparison is strict byte comparison when hashes must match.
Semantic Math IR comparison ignores source-map entries and diagnostic ordering while preserving node kinds, roles, presentation hints, styles and text.
Virtual-model comparison ignores source spans and diagnostic ordering while preserving block roles, geometry, ink bounds and child structure.
Shared operations use the same schemas and comparison rules on every host, while host-only helpers stay outside the shared artifact contract.

## Versioned schemas

Published schemas live next to the documentation in [`schemas/`](/mathwright/docs/reference/schemas/).

| Schema | File | Version |
|---|---|---|
| Agent response envelope | [`agent-response-1.json`](/mathwright/docs/reference/schemas/agent-response-1.json) | `agent-response/1` |
| AST JSON input | [`ast-json-1.json`](/mathwright/docs/reference/schemas/ast-json-1.json) | `ast-json/1` |
| Canonical Math IR | [`math-ir-1.json`](/mathwright/docs/reference/schemas/math-ir-1.json) | `math-ir/1` |
| Virtual model | [`math-model-1.json`](/mathwright/docs/reference/schemas/math-model-1.json) | `math-model/1` |
| Diagnostics | [`diagnostic-1.json`](/mathwright/docs/reference/schemas/diagnostic-1.json) | `diagnostic/1` |
| Capabilities | [`capabilities-1.json`](/mathwright/docs/reference/schemas/capabilities-1.json) | `capabilities/1` |
| Measurements | [`measurements-1.json`](/mathwright/docs/reference/schemas/measurements-1.json) | `measurements/1` |
| Fonts report | [`fonts-1.json`](/mathwright/docs/reference/schemas/fonts-1.json) | `fonts/1` |
| Draw commands | [`draw-commands-1.json`](/mathwright/docs/reference/schemas/draw-commands-1.json) | `draw-commands/1` |
| Speech plan | [`speech-1.json`](/mathwright/docs/reference/schemas/speech-1.json) | `speech/1` |
| Inline fragments | [`inline-fragments-1.json`](/mathwright/docs/reference/schemas/inline-fragments-1.json) | `inline-fragments/1` |

Schema versions are independent of the package version.
The `/N` suffix covers the shape and meaning of the fields.
Optional fields may be added within `/N`, while removing, renaming or changing the type or meaning of a field requires `/N+1`.
Closed string enums stay closed within `/1`, and extension data belongs in `details` or `extensions`.
Wire fields use snake_case.

## MCP host

`mathwright-mcp` is a thin stdio MCP host over the same operations and response envelope.
It owns only JSON-RPC framing, tool schemas and path confinement.
It exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `fragments`, `render`, `hash` and `verify`.
Each tool returns one `agent-response/1` JSON payload in MCP text content and sets MCP `isError` from `ok`.
The host keeps no persistent engine state across calls and performs no network access.
File arguments resolve only inside `MATHWRIGHT_MCP_ROOT`, or inside the current working directory when that variable is unset. Paths outside that root are rejected.
Formula tools default to `tex` and the `untrusted` limits profile.
`profile` selects `default` or `untrusted`, and `limits` is a partial object merged over that profile for one call.
`parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify` accept `preamble` inline text or `preamble_file` inside the allowed root, with inline `preamble` taking precedence when both are present.
`inspect` accepts `sections`, `depth`, `limit` and `offset`.
A failed preamble compile returns an error envelope with `ok: false`, `details.source = "preamble"` and leaves the server running.
MCP host failures use `invalid_argument` for argument or path confinement errors and `io` for file reads, while font loading and selection errors keep their engine kinds and codes.
JSON-RPC protocol errors remain JSON-RPC error objects.
CLI input commands use `--preamble <FILE>` for the same bounded TeX preamble.
CLI and MCP accept an optional display row wrapping width and line alignment through `--wrap-width <EM>`, `--wrap-align center|left` and `wrapWidth`, `wrapAlign` on layout-producing commands and tools; alignment requires a width.

See [Use Mathwright from agents](../../how-to/use-mathwright-from-agents/) for a runnable workflow and [CLI reference](../cli/) for flags.
