---
title: "Use Mathwright from agents"
description: "This guide shows the deterministic agent loop from formula input to verified output."
---

This guide shows the deterministic agent loop from formula input to verified output.
Every command returns the same [`agent-response/1`](../../reference/agent-surface/) JSON envelope when `--json` is passed.

## Build the CLI

```sh
cargo build -p mathwright-cli
alias mathwright="$PWD/target/debug/mathwright"
```

## Check the engine

Inspect the exact engine and schema versions before using a machine pipeline.

```sh
mathwright version --json
mathwright capabilities --json
```

`capabilities --json` reports the public schema versions, the input format profiles, the two limits profiles and the active limits.

## Parse and validate first

`parse` returns canonical Math IR with source map and diagnostics. `validate` checks input without layout or rendering.
Both default to `tex`, and `--format` selects `ast-json`, `mathml`, `unicodemath`, `typst-math`, `omml` or an explicit `auto`.

```sh
mathwright parse '\frac{a+b}{c}' --json
mathwright validate '\frac{a+b}{c}' --json
mathwright parse '\frac{' --json
```

A failed parse sets `ok: false` and keeps the process stdout as JSON.
The diagnostic contains `code`, `stage`, `severity`, `span`, `message`, optional `line`, `column`, `format` and `path`, and a `details` object with command or limit data when relevant.
OMML input uses one standalone `oMath` or `oMathPara` XML fragment with `--format omml`.

```sh
mathwright parse \
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>' \
  --format omml --json
```

## Inspect and measure without rendering

Use `inspect` to read the IR, virtual model, font report and coverage.
Use `measure` for inline layout decisions and pass `--size` to add pixel values.

```sh
mathwright inspect '\frac{a+b}{c}' --json --section model,diagnostics --depth 2 --limit 20
mathwright measure '\frac{a+b}{c}' --json --size 24
```

`measure` returns `measurements/1` with `baseline` equal to `ascent`, populated `ink_bounds` and a `layout_fingerprint`.
The optional pixel payload reports explicit `units: "px"`.

## Render deterministic artifacts

`render` can write several artifacts from one layout pass and report every hash.
The envelope carries artifact kind, format, size, SHA-256 and engine version.
Canvas commands use `draw-commands/1` with snake_case fields, including `stroke_width`, and `canvas-commands` artifacts stay in pixels.

```sh
mkdir -p target/agent-demo
mathwright render '\frac{a+b}{c}' \
  --display --size 32 --json --svg target/agent-demo/formula.svg \
  --png target/agent-demo/formula.png
mathwright hash '\frac{a+b}{c}' --display --size 32 --artifact svg --json
```

Use `--pdf`, `--rgba` and `--commands` for vector PDF, raw straight RGBA bytes and `draw-commands/1` JSON.
The optional `--mathml` flag writes accessibility MathML Core.
SVG uses `currentColor` unless `--color` supplies an explicit resolved color.

## Verify the result

`verify` checks a single file or the full corpus for valid layout, expected errors and deterministic output.

```sh
mathwright verify --file tests/corpus/002_fraction_sqrt.tex --json
mathwright verify --corpus --json
```

A mismatch exits with code `1` and returns `ok: false` with diagnostics.

## Apply limits and preambles

Use `--profile untrusted` for input from models or external documents, then tighten individual limits as needed.
A profile is applied first and individual flags cannot loosen it.
Request-scoped TeX macros enter with `--preamble <FILE>` for `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify`.

```sh
mathwright parse 'x+y+z' --json --profile untrusted --max-input-bytes 4
```

The rejected call returns `resource_limit` with `details.limit_name`, `details.limit` and `details.actual`.
A failed preamble compile returns exit code 1 with `details.source = "preamble"` and a top-level `path` for file preambles.
For untrusted input, run `validate` with the chosen profile and preamble first, then render or lay out with the same policy.

## Connect an MCP client

Build the thin stdio host and resolve the absolute path to its binary.

```sh
cargo build --release -p mathwright-mcp
realpath target/release/mathwright-mcp
```

`realpath` prints the exact path to paste into `command`, for example `/home/you/src/mathwright/target/release/mathwright-mcp`.
A binary installed with `cargo install --path crates/mathwright-mcp` lives in Cargo's bin directory, for example `/home/you/.cargo/bin/mathwright-mcp`.
On Windows the binary is `target\release\mathwright-mcp.exe`, `(Resolve-Path target\release\mathwright-mcp.exe).Path` prints its absolute path, and JSON strings take doubled backslashes or forward slashes.

Use this server configuration in an MCP client, replacing the two example paths with your own absolute paths.

```json
{
  "mcpServers": {
    "mathwright": {
      "command": "/home/you/src/mathwright/target/release/mathwright-mcp",
      "env": {
        "MATHWRIGHT_MCP_ROOT": "/home/you/projects/formulas"
      }
    }
  }
}
```

- `command` is the absolute path to the `mathwright-mcp` executable itself. `mathwright-cli` is a separate binary.
- `MATHWRIGHT_MCP_ROOT` is the directory where formula and output paths are allowed. Point it at the agent's project directory, otherwise the process working directory is used.
- `args` is not needed for the built binary because it already speaks JSON-RPC over stdio.
- To launch the checkout through Cargo instead, use `"command": "cargo"` and `"args": ["run", "--release", "--quiet", "--manifest-path", "/home/you/src/mathwright/Cargo.toml", "-p", "mathwright-mcp"]` in the same entry.

The host exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify`.
Tool results contain the same envelope and diagnostics as the CLI.
Formula tools default to `tex` and the `untrusted` limits profile.
The `profile` argument selects `default` or `untrusted`, and `limits` accepts a partial object merged over that profile for one call.
`inspect` accepts `sections`, `depth`, `limit` and `offset`.
File arguments resolve only inside `MATHWRIGHT_MCP_ROOT` or the current working directory.
Formula tools accept `preamble` inline text or `preamble_file` inside the allowed root, and inline `preamble` wins when both are present.
An invalid preamble returns an error envelope with `details.source = "preamble"` without stopping the MCP server, while the CLI loads the same bounded macros through `--preamble <FILE>` and reports compile errors with exit code 1.

## Check the documented examples

Run the same examples locally before committing documentation changes.

```sh
just check-agent-examples
```

CI runs the same check in the golden job.

See the [agent surface reference](../../reference/agent-surface/) for every field and [errors and limits](../../reference/errors-and-limits/) for diagnostic codes and profile values.
