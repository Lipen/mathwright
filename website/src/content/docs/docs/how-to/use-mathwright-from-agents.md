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

## Parse and validate first

`parse` returns canonical Math IR with source map and diagnostics. `validate` checks input without layout or rendering.

```sh
mathwright parse '\frac{a+b}{c}' --json
mathwright validate '\frac{a+b}{c}' --json
mathwright parse '\frac{' --json
```

A failed parse sets `ok: false` and keeps the process stdout as JSON.
The diagnostic contains `code`, `stage`, `span` and `message`.
OMML input uses one standalone `oMath` or `oMathPara` XML fragment with `--format omml`.

```sh
mathwright parse '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>' --format omml --json
```

## Inspect and measure without rendering

Use `inspect` to read the IR, virtual model, font metrics and coverage.
Use `measure` for inline layout decisions and pass `--size` to add pixel values.

```sh
mathwright inspect '\frac{a+b}{c}' --json --section model,diagnostics --depth 2 --limit 20
mathwright measure '\frac{a+b}{c}' --json --size 24
```

## Render deterministic artifacts

`render` can write several artifacts from one layout pass and report every hash.
The envelope carries artifact kind, format, size, SHA-256 and engine version.

```sh
mkdir -p target/agent-demo
mathwright render '\frac{a+b}{c}' --display --size 32 --json --svg target/agent-demo/formula.svg --png target/agent-demo/formula.png
mathwright hash '\frac{a+b}{c}' --display --size 32 --artifact svg --json
```

Use `--pdf`, `--rgba` and `--commands` for vector PDF, raw straight RGBA bytes and Canvas draw commands.
The optional `--mathml` flag writes accessibility MathML Core.

## Verify the result

`verify` checks a single file or the full corpus for valid layout, expected errors and deterministic output.

```sh
mathwright verify --file tests/corpus/002_fraction_sqrt.tex --json
mathwright verify --corpus --json
```

A mismatch exits with code `1` and returns `ok: false` with diagnostics.

## Tighten limits

Pass a limit flag when an agent processes untrusted input.
Flags only tighten the defaults from `capabilities`.

```sh
mathwright parse 'x+y+z' --json --max-input-bytes 4
```

The rejected call returns `resource_limit` with `limit_name`, `limit` and `actual` in diagnostic details.

## Connect an MCP client

Build and launch the thin stdio host.

```sh
cargo build -p mathwright-mcp
```

Use this server configuration in an MCP client.

```json
{
  "mcpServers": {
    "mathwright": {
      "command": "/absolute/path/to/mathwright-mcp",
      "env": {
        "MATHWRIGHT_MCP_ROOT": "/absolute/path/to/workdir"
      }
    }
  }
}
```

The host exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify`.
Tool results contain the same envelope and diagnostics as the CLI.
File arguments resolve only inside `MATHWRIGHT_MCP_ROOT` or the current working directory.
Formula tools accept `preamble` inline text or `preamble_file` inside the allowed root, and inline `preamble` wins when both are present.
An invalid preamble returns an error envelope with `details.source = "preamble"` without stopping the MCP server, while the CLI loads the same bounded macros through `--preamble <FILE>` and reports compile errors with exit code 1.

## Check the documented examples

Run the same examples locally before committing documentation changes.

```sh
just check-agent-examples
```

CI runs the same check in the golden job.

See the [agent surface reference](../../reference/agent-surface/) for every field and [errors and limits](../../reference/errors-and-limits/) for diagnostic codes.
