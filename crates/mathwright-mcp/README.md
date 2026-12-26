# mathwright-mcp

Thin MCP stdio host for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/limit-light.svg">
  <img src="../../website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1">
</picture>

The binary speaks JSON-RPC over stdio and exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify` as MCP tools.
Tool results use the same `agent-response/1` envelope and diagnostics as the CLI, and file arguments resolve only inside `MATHWRIGHT_MCP_ROOT` or the current working directory.
Input format defaults to `tex`; `auto` must be requested explicitly.
Formula tools use the `untrusted` limits profile by default, accept `profile` (`default` or `untrusted`) and a per-call partial `limits` override merged over that profile without persisting it on the engine.
Formula tools accept request-scoped `preamble` inline text or `preamble_file` inside the allowed root, with inline `preamble` taking precedence.
`capabilities` exposes the active limits and the named `limits_profiles`.
Latin Modern Math is embedded, so rendering needs no external font.

## Build

```sh
cargo build --release -p mathwright-mcp
realpath target/release/mathwright-mcp
```

`realpath` prints the absolute binary path to use as `command`.
A binary installed with `cargo install --path crates/mathwright-mcp` lives in Cargo's bin directory, for example `/home/you/.cargo/bin/mathwright-mcp`.
On Windows the binary is `target\release\mathwright-mcp.exe`.

## Client configuration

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

Replace both example paths with absolute paths on your machine.
`command` points at the `mathwright-mcp` executable itself, and `MATHWRIGHT_MCP_ROOT` is the directory where formula and output paths are allowed.
The built binary needs no `args` because it speaks JSON-RPC over stdio.
To launch the checkout through Cargo instead, set `"command": "cargo"` and `"args": ["run", "--release", "--quiet", "--manifest-path", "/home/you/src/mathwright/Cargo.toml", "-p", "mathwright-mcp"]`.

The host owns only JSON-RPC framing, tool schemas and path confinement.
Parsing, layout, rendering, validation and envelope construction stay in the shared Mathwright crates.

See [use Mathwright from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) and the [agent surface reference](https://lipen.github.io/mathwright/docs/reference/agent-surface/).
