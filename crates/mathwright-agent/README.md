# mathwright-agent

Agent-first response envelopes, artifacts, hashing and shared operations for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/limit-light.svg">
  <img src="../../website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1">
</picture>

`ResponseEnvelope` implements the stable `agent-response/1` JSON contract with `ok`, diagnostics, artifact metadata and engine identity.
Artifact metadata records kind, format, byte size and SHA-256, so callers can verify outputs deterministically.

## Usage

```sh
cargo add mathwright-agent
```

```rust
use mathwright_agent::{Artifact, ResponseEnvelope};

let artifact = Artifact::from_bytes("svg", "svg", svg_bytes);
let envelope = ResponseEnvelope::success(result, diagnostics, vec![artifact]);
let json = envelope.to_json_pretty()?;
```

- Enable the `render` feature for `render_artifacts`, which shares one layout pass across SVG, PDF, PNG, RGBA, Canvas commands and MathML outputs.
- `svg`, `pdf` and `raster` enable only the backends each host needs.
- `AgentRenderOptions` defaults to `tex` and accepts request-scoped preamble and limits overrides.
- Without an explicit color, SVG uses `currentColor` and Canvas commands use `paint: "theme"`; an explicit color resolves both.
- The crate builds without any render backend, and the CLI and MCP hosts emit the same envelope.

See the [agent surface reference](https://lipen.github.io/mathwright/docs/reference/agent-surface/) and [use Mathwright from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/).
