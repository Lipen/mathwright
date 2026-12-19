# mathwright for Node.js

Native N-API adapter for Node.js, Electron and server-side JavaScript.
Build with `cargo build --locked -p mathwright-node` and place or copy the built library as `mathwright_node.node` beside `index.js`.
The adapter exposes layout, SVG, MathML, PDF, RGBA, Canvas commands, parsing, inspection, measurement, validation and capabilities.
Errors use the same numeric codes as every other Mathwright host and carry `MW:<code>:<message>`.
See [platform adapters](https://lipen.github.io/mathwright/explanation/platform-adapters/) for the capability matrix and conformance rules.
