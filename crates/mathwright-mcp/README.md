# mathwright-mcp

Thin MCP stdio host for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/limit-light.svg">
  <img src="../../website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1">
</picture>

The binary speaks JSON-RPC over stdio and exposes `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify` as MCP tools.
Tool results use the same `agent-response/1` envelope and diagnostics as the CLI.
File arguments resolve only inside `MATHWRIGHT_MCP_ROOT`, or inside the process working directory when that variable is unset.

## Install

The MCP host is distributed from the Mathwright repository.
Install it from a clone:

```sh
cargo build --release -p mathwright-mcp
cargo install --path crates/mathwright-mcp --locked
```

Install directly from GitHub without cloning:

```sh
cargo install --git https://github.com/Lipen/mathwright --tag v0.12.0 --locked mathwright-mcp
```

Cargo installs the binary into its bin directory: `/home/you/.cargo/bin/mathwright-mcp` on Linux, `/Users/you/.cargo/bin/mathwright-mcp` on macOS and `C:\Users\you\.cargo\bin\mathwright-mcp.exe` on Windows.
Use an absolute path in client configuration because some MCP clients do not expand `~`.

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

| Platform | `command` |
|---|---|
| Linux | `/home/you/.cargo/bin/mathwright-mcp` |
| macOS | `/Users/you/.cargo/bin/mathwright-mcp` |
| Windows | `C:\\Users\\you\\.cargo\\bin\\mathwright-mcp.exe` |

- Replace both example paths with absolute paths on your machine.
- The installed binary needs no `args` because it speaks JSON-RPC over stdio.
- `MATHWRIGHT_MCP_ROOT` is the confinement root for formulas, preambles, fonts, artifacts and output paths.
- When it is unset, the working directory is used, so point it at a dedicated folder such as `/home/you/formulas`.
- To launch a checkout through Cargo, set `"command": "cargo"` and `"args": ["run", "--release", "--quiet", "--manifest-path", "/home/you/src/mathwright/Cargo.toml", "-p", "mathwright-mcp"]`.

## Options and safety

- Formula tools default to `tex` and use the `untrusted` limits profile.
- Pass `profile` as `default` or `untrusted`, or a per-call partial `limits` override that does not persist on the engine.
- Request-scoped `preamble` text or `preamble_file` stays inside the allowed root, with inline `preamble` taking precedence.
- Layout tools accept `wrapWidth` in `em` and `wrapAlign` (`center` or `left`) for opt-in root display row wrapping when `display` is true; `wrapAlign` requires `wrapWidth`.
- `auto` format detection is explicit.
- `capabilities` exposes active limits and named profiles, and bundled Latin Modern Math needs no external font.

The host owns JSON-RPC framing, tool schemas and path confinement while parsing, layout, rendering, validation and envelopes stay in shared Mathwright crates.

See [use Mathwright from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/) and [agent surface](https://lipen.github.io/mathwright/docs/reference/agent-surface/).
