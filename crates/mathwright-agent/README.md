# mathwright-agent

Agent-first response envelopes, artifacts, hashing and shared operations for Mathwright.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../website/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="../../website/assets/readme/limit-light.svg">
  <img src="../../website/assets/readme/limit-light.svg" alt="Rendered formula: limit as x approaches 0 of sin x over x equals 1">
</picture>

`ResponseEnvelope` implements the stable `agent-response/1` JSON contract with `ok`, diagnostics, artifact metadata and engine identity.
Artifact metadata records kind, format, byte size and exact SHA-256, so callers can verify outputs deterministically. `render_artifacts` shares one layout pass and renders every requested artifact from that same Scene.
`AgentRenderOptions` defaults to `tex` and accepts request-scoped preamble and limits overrides. Without an explicit color, SVG uses `currentColor` and Canvas commands use `paint: "theme"` with `draw-commands/1`; an explicit color resolves both.
The crate builds without any render backend, and the `svg`, `pdf`, `raster` and `render` features enable only the needed backends.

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

Enable `render` to use `render_artifacts` with SVG, PDF, PNG, RGBA, Canvas commands and MathML outputs.
The CLI and MCP hosts call the same operations and emit the same envelope.

See the [agent surface reference](https://lipen.github.io/mathwright/docs/reference/agent-surface/) and [use Mathwright from agents](https://lipen.github.io/mathwright/docs/how-to/use-mathwright-from-agents/).
