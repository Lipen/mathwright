# mathwright-mcp

Thin MCP stdio host for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1">
</picture>

The binary speaks JSON-RPC over stdio and exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify` as MCP tools.
Tool results use the same `agent-response/1` envelope and diagnostics as the CLI, and file arguments resolve only inside `MATHWRIGHT_MCP_ROOT` or the current working directory.
Latin Modern Math is embedded, so rendering needs no external font.

## Build

```sh
cargo build --release -p mathwright-mcp
```

## Client configuration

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

The host owns only JSON-RPC framing, tool schemas and path confinement.
Parsing, layout, rendering, validation and envelope construction stay in the shared Mathwright crates.

See [use Mathwright from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) and the [agent surface reference](https://lipen.github.io/mathwright/docs/reference/agent-surface/).
