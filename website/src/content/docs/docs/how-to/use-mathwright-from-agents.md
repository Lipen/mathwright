---
title: "Use Mathwright from agents"
description: "This guide shows the deterministic agent loop from formula input to verified output."
---

This guide shows the deterministic agent loop from formula input to verified output.
The `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `export`, `hash` and `verify` commands return the same [`agent-response/1`](../../reference/agent-surface/) JSON envelope when `--json` is passed.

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
Both default to `tex`, and `--format` selects `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` or an explicit `auto`.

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

## Export editable text and Office equations

Use `export` to convert parsed input into deterministic TeX, UnicodeMath or OMML text for editing, diffs, model prompts and Word or Office equations.
`--from` is an alias of `--format`, and the `--json` envelope returns `text`, `format` and `losses`.

```sh
mathwright export '\frac{a+b}{c}' --to tex --json
mathwright export '(x+y)' --to unicodemath --json
mathwright export '\frac{a+b}{c}' --to omml --display --json
```

TeX export covers the default `tex/1` subset, UnicodeMath export reports every approximation in `losses` with a `code`, `node_id` and `message`, and OMML export emits a standalone single-line Office Math XML fragment with `m:oMathPara` for display output.
OMML output also maps Word run colors through `w:rPr` and lists every approximated construct in `losses`.

## Produce speech text

Use `speech` to build the neutral `speech/1` plan and basic English text for screen readers, accessible previews and speech adapters.

```sh
mathwright speech '\frac{a+b}{c}' --json
```

The envelope result contains `text` and the validated `speech/1` `document`.
The built-in English renderer is a basic reference and fallback; localized or screen-reader-tuned playback belongs to the host or an external speech engine.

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
Request-scoped TeX macros are supplied with `--preamble <FILE>` for `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify`.

```sh
mathwright parse 'x+y+z' --json --profile untrusted --max-input-bytes 4
```

The rejected call returns `resource_limit` with `details.limit_name`, `details.limit` and `details.actual`.
A failed preamble compile returns exit code 1 with `details.source = "preamble"` and a top-level `path` for file preambles.
For untrusted input, run `validate` with the chosen profile and preamble first, then render or lay out with the same policy.

## Connect an MCP client

The MCP host `mathwright-mcp` is distributed from the Mathwright repository rather than crates.io.
From a clone, build the binary or install it into Cargo's bin directory.

```sh
cargo build --release -p mathwright-mcp
cargo install --path crates/mathwright-mcp --locked
```

Install directly from GitHub without cloning.

```sh
cargo install --git https://github.com/Lipen/mathwright --tag v0.13.0 --locked mathwright-mcp
```

A clone build writes `target/release/mathwright-mcp` inside the repository, for example `/home/you/src/mathwright/target/release/mathwright-mcp`.
Cargo installs the binary into its bin directory, using `/home/you/.cargo/bin/mathwright-mcp` on Linux, `/Users/you/.cargo/bin/mathwright-mcp` on macOS and `C:\Users\you\.cargo\bin\mathwright-mcp.exe` on Windows.
Some MCP clients do not expand `~`, so use an absolute path.

Use this server configuration in an MCP client, replacing the two example paths with your own absolute paths.

```json
{
  "mcpServers": {
    "mathwright": {
      "command": "/home/you/.cargo/bin/mathwright-mcp",
      "env": {
        "MATHWRIGHT_MCP_ROOT": "/home/you/formulas"
      }
    }
  }
}
```

The `command` value for each platform is below, with Windows escaped for JSON.

| Platform | `command` |
|---|---|
| Linux | `/home/you/.cargo/bin/mathwright-mcp` |
| macOS | `/Users/you/.cargo/bin/mathwright-mcp` |
| Windows | `C:\\Users\\you\\.cargo\\bin\\mathwright-mcp.exe` |

- `command` is the absolute path to the `mathwright-mcp` executable. `mathwright-cli` is a separate binary.
- `MATHWRIGHT_MCP_ROOT` is the configured confinement root where formula, preamble, font, artifact and output paths may resolve. Point it at a dedicated project folder such as `/home/you/formulas`. When it is unset, the process working directory is used, which is often unpredictable in MCP clients.
- `args` is not needed for the built binary because it already speaks JSON-RPC over stdio.
- To launch the checkout through Cargo instead, use `"command": "cargo"` and `"args": ["run", "--release", "--quiet", "--manifest-path", "/home/you/src/mathwright/Cargo.toml", "-p", "mathwright-mcp"]` in the same entry.

The host exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify`.
Tool results contain the same envelope and diagnostics as the CLI.
Formula tools default to `tex` and the `untrusted` limits profile.
The `profile` argument selects `default` or `untrusted`, and `limits` accepts a partial object merged over that profile for one call.
`inspect` accepts `sections`, `depth`, `limit` and `offset`.
File arguments resolve only inside `MATHWRIGHT_MCP_ROOT`, or inside the current working directory when that variable is unset. Paths outside that root are rejected.
Formula tools accept `preamble` inline text or `preamble_file` inside the allowed root, and inline `preamble` wins when both are present.
Inspect, measure, render, hash and verify accept `wrapWidth` in `em` and `wrapAlign` (`center` or `left`, default `center`) to opt into root display row wrapping when `display` is true; `wrapAlign` requires `wrapWidth`.
An invalid preamble returns an error envelope with `details.source = "preamble"` without stopping the MCP server, while the CLI loads the same bounded macros through `--preamble <FILE>` and reports compile errors with exit code 1.

## Check the documented examples

Run the core agent examples locally before committing documentation changes.

```sh
just check-agent-examples
```

CI runs the same check in the golden job.

See the [agent surface reference](../../reference/agent-surface/) for every field and [errors and limits](../../reference/errors-and-limits/) for diagnostic codes and profile values.
