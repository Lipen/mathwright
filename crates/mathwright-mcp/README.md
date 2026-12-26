# mathwright-mcp

Thin MCP stdio host for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/limit-light.svg">
  <img src="../../website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1">
</picture>

The binary speaks JSON-RPC over stdio and exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify` as MCP tools.
Tool results use the same `agent-response/1` envelope and diagnostics as the CLI. File arguments resolve only inside `MATHWRIGHT_MCP_ROOT`, or inside the current working directory when that variable is unset.
Input format defaults to `tex`; `auto` must be requested explicitly.
Formula tools use the `untrusted` limits profile by default, accept `profile` (`default` or `untrusted`) and a per-call partial `limits` override merged over that profile without persisting it on the engine.
Formula tools accept request-scoped `preamble` inline text or `preamble_file` inside the allowed root, with inline `preamble` taking precedence.
`capabilities` exposes the active limits and the named `limits_profiles`.
Latin Modern Math is embedded, so rendering needs no external font.

## Build and install

The MCP host is distributed from the Mathwright repository rather than crates.io.
From a clone, build the binary or install it into Cargo's bin directory.

```sh
cargo build --release -p mathwright-mcp
cargo install --path crates/mathwright-mcp --locked
```

Install directly from GitHub without cloning.

```sh
cargo install --git https://github.com/Lipen/mathwright --tag v0.7.0 --locked mathwright-mcp
```

A clone build writes `target/release/mathwright-mcp`, for example `/home/you/src/mathwright/target/release/mathwright-mcp`.
Cargo installs the binary into its bin directory, using `/home/you/.cargo/bin/mathwright-mcp` on Linux, `/Users/you/.cargo/bin/mathwright-mcp` on macOS and `C:\Users\you\.cargo\bin\mathwright-mcp.exe` on Windows.
Some MCP clients do not expand `~`, so use an absolute path.

## Client configuration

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

Replace both example paths with absolute paths on your machine.
`command` points at the `mathwright-mcp` executable itself, and `MATHWRIGHT_MCP_ROOT` is the configured confinement root where formula, preamble, font, artifact and output paths may resolve.
When `MATHWRIGHT_MCP_ROOT` is unset, the process working directory is used, which is often unpredictable. Point it at a dedicated project folder such as `/home/you/formulas`.
The installed binary needs no `args` because it speaks JSON-RPC over stdio.
To launch the checkout through Cargo instead, set `"command": "cargo"` and `"args": ["run", "--release", "--quiet", "--manifest-path", "/home/you/src/mathwright/Cargo.toml", "-p", "mathwright-mcp"]`.

The host owns only JSON-RPC framing, tool schemas and path confinement.
Parsing, layout, rendering, validation and envelope construction stay in the shared Mathwright crates.

See [use Mathwright from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) and the [agent surface reference](https://lipen.github.io/mathwright/docs/reference/agent-surface/).
