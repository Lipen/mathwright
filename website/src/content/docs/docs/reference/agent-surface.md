---
title: "Agent surface reference"
description: "Mathwright exposes one deterministic operation set to models, agents and automation."
---

Mathwright exposes one deterministic operation set to models, agents and automation.
The `mathwright-agent` crate owns the envelope, artifact and shared render contracts, and the thin `mathwright` facade re-exports backend-independent core helpers. `mathwright-agent` builds without any render backend for envelope, capability, inspection and verification use, while `svg`, `pdf`, `raster` and `render` features enable artifact rendering.
Inspection filters, pixel measurement scaling and verification live in `mathwright-core` and remain available from the facade without a render backend.
The CLI, the Rust API and the MCP host share the same inputs, limits, diagnostics and JSON conventions.
The internal Scene is never part of this public JSON contract.
A machine-readable documentation index for models is published at [`llms.txt`](/mathwright/llms.txt).

## Response envelope

Every command with `--json` writes one `agent-response/1` envelope to stdout.
Successful operations set `ok` to `true` and return their payload in `result`.
Failed operations set `ok` to `false`, keep stdout as valid JSON and put structured diagnostics in `diagnostics`.
With `--json`, every CLI failure including argument parsing, usage and file I/O writes one failure envelope to stdout.
Process exit code `0` appears only with `ok: true`; exit code 1 reports engine or verification failures and exit code 2 reports CLI usage, environment or file I/O host errors.

```json
{
  "schema_version": "agent-response/1",
  "ok": true,
  "result": {},
  "diagnostics": [],
  "artifacts": [],
  "engine": {
    "version": "0.5.0",
    "build_hash": "local",
    "schemas": {
      "math_ir": "math-ir/1",
      "model": "math-model/1",
      "font_metrics": "font-metrics/1",
      "tex": "tex-math-subset/2",
      "ast_json": "ast-json/1",
      "mathml": "mathml-core-subset/1",
      "unicode_math": "unicodemath-subset/2",
      "typst_math": "typst-math-subset/3",
      "omml": "omml-subset/1",
      "scene_internal": 3,
      "layout": 7,
      "diagnostic": "diagnostic/1",
      "measurements": "measurements/1"
    }
  }
}
```

The `diagnostics` array is shared with the library and every platform adapter.
Each diagnostic contains `code`, `stage`, `severity`, `message`, `span`, `input_format` and `details`.
Resource-limit details include `limit_name`, `limit` and `actual`.
Missing-glyph details include the requested font, glyph identity, context and required capability.
Structured frontend paths live in `details.path`.
Host-level usage errors use `code = "invalid_argument"` and `stage = "host"`, while file I/O errors use `code = "io"` and `stage = "host"`.
Preamble errors set `details.source = "preamble"` and include `details.path` for file preambles.

## Operations

| Command | Purpose | Result payload |
|---|---|---|
| `version` | Build and schema identity | Engine version, build hash and schema versions |
| `capabilities` | Host contract and limits | `capabilities/1` document, or the envelope with `--json` |
| `parse` | Input to canonical Math IR | `ParsedInput` with document, source map, diagnostics and losses |
| `validate` | Parse check without layout | `ValidationReport` |
| `inspect` | IR, virtual model, metrics and coverage | `Inspection`, optionally filtered |
| `measure` | Inline layout metrics without rendering | `Measurements` in `em`, with optional pixel scaling |
| `render` | Vector, raster and semantic artifacts | Metrics, losses, diagnostics and artifact metadata |
| `hash` | Deterministic artifact fingerprint | One `Artifact` record with SHA-256 |
| `verify` | Corpus or file property check | Formula, error and determinism report |

`parse`, `validate`, `inspect`, `measure`, `hash` and `verify` accept `--input-file` or a positional input where applicable.
All operations accept input format selection through `--format` with `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `omml` or `auto`. `inspect` and `measure` work without a render backend.

## Artifacts

`render` and `hash` report artifact metadata in the envelope `artifacts` array.
Each artifact contains `kind`, `format`, `size`, `sha256` and `engine_version`.
Raster artifacts also report `width` and `height`.
When an output path is supplied, the artifact record includes `path`.

| Kind | Format | Notes |
|---|---|---|
| `svg` | `svg` | Path-only vector SVG without embedded fonts |
| `pdf` | `pdf` | Vector PDF |
| `png` | `png` | Encoded PNG |
| `rgba` | `raw-rgba` | Straight RGBA bytes plus pixel dimensions |
| `canvas-commands` | `json` | Canvas and Path2D draw commands in pixels |
| `mathml` | `mathml` | Accessibility MathML Core document |

The SHA-256 is computed over the exact artifact bytes.
Repeated runs with the same input, font bytes, options and build produce identical hashes.

## Limits

Resource limits are reported by `mathwright capabilities --json` and exposed through `Limits` in the Rust API.
CLI limit flags only tighten defaults and never disable protection.
Rejected values above the default produce a usage error.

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

## Inspection filters

`inspect` accepts section and size controls for large outputs. `--section` selects one or more sections from `document`, `model`, `font_metrics`, `diagnostics` and `losses`. `--depth` limits the virtual-model tree depth. `--limit` and `--offset` paginate lists and add a `pagination` object with `offset`, `limit`, `truncated` and optional `depth`.
The filtered result stays valid JSON and keeps the same field names for selected sections.

## Comparison rules

Artifact comparison is strict byte comparison when hashes must match.
Semantic Math IR comparison ignores source-map entries and diagnostic ordering while preserving node kinds, roles, styles and text.
Virtual-model comparison ignores source spans and diagnostic ordering while preserving block roles, geometry, baselines and child structure.
Platform deviations are explicit in `capabilities.deviations` and must never be hidden behind a generic hash claim.

## Versioned schemas

Published schemas live next to the documentation in [`schemas/`](/mathwright/docs/reference/schemas/).

| Schema | File | Version |
|---|---|---|
| Agent response envelope | [`agent-response-1.json`](/mathwright/docs/reference/schemas/agent-response-1.json) | `agent-response/1` |
| Canonical Math IR | [`math-ir-1.json`](/mathwright/docs/reference/schemas/math-ir-1.json) | `math-ir/1` |
| Virtual model | [`math-model-1.json`](/mathwright/docs/reference/schemas/math-model-1.json) | `math-model/1` |
| Font metrics | [`font-metrics-1.json`](/mathwright/docs/reference/schemas/font-metrics-1.json) | `font-metrics/1` |
| Measurements | [`measurements-1.json`](/mathwright/docs/reference/schemas/measurements-1.json) | `measurements/1` |
| Diagnostics | [`diagnostic-1.json`](/mathwright/docs/reference/schemas/diagnostic-1.json) | `diagnostic/1` |
| Capabilities | [`capabilities-1.json`](/mathwright/docs/reference/schemas/capabilities-1.json) | `capabilities/1` |

Schema versions are independent and change with incompatible JSON changes.

## MCP host

`mathwright-mcp` is a thin stdio MCP host over the same operations and response envelope.
It owns only JSON-RPC framing, tool schemas and path confinement.
It exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify`.
Each tool returns one `agent-response/1` JSON payload in MCP text content and sets MCP `isError` from `ok`.
The host keeps no engine state and performs no network access.
Relative file arguments resolve inside the current working directory or `MATHWRIGHT_MCP_ROOT`, and other paths are rejected.
`parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify` accept `preamble` inline text or `preamble_file` inside the allowed root, with inline `preamble` taking precedence when both are present.
A failed preamble compile returns an error envelope with `ok: false`, `details.source = "preamble"` and leaves the server running.
MCP host failures use `invalid_argument` for argument or path confinement errors and `io` for file reads, while font loading and selection errors keep their engine kinds and codes.
JSON-RPC protocol errors remain JSON-RPC error objects.
CLI input commands use `--preamble <FILE>` for the same bounded TeX preamble.

See [Use Mathwright from agents](../../how-to/use-mathwright-from-agents/) for a runnable workflow and [CLI reference](../cli/) for flags.
