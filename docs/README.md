# Mathwright documentation

This directory follows the Diátaxis documentation system.
Pick the section that matches your goal.

| Section | Use it when |
|---|---|
| [Tutorials](tutorials/first-formula.md) | You want a guided first result |
| [How-to guides](how-to/embed-in-rust.md) | You know the goal and need steps for a specific job |
| [Reference](reference/scene-format.md) | You need exact types, limits, errors or supported TeX |
| [Explanation](explanation/architecture.md) | You want to understand why the system is shaped this way |

## Start here

- New to Mathwright: follow [your first formula](tutorials/first-formula.md).
- Embedding in Rust: read [embed in Rust](how-to/embed-in-rust.md).
- Shipping a library or app: pick [C ABI](how-to/embed-via-c-abi.md), [WebAssembly](how-to/render-on-the-web.md) or [OpenHarmony](how-to/embed-on-openharmony.md).
- Producing a PDF: follow [export a formula as PDF](how-to/export-pdf.md).
- Trying the desktop app: follow [use the desktop viewer](how-to/use-desktop-viewer.md).
- Reducing a font payload: follow [verify a subset font](how-to/verify-font-subsets.md).
- Checking behavior guarantees: read [determinism and performance](explanation/determinism-and-performance.md).

## Documentation rules for contributors

Every sentence goes on its own Markdown line.
Avoid semicolons and em dashes in prose.
Keep commands copy-pasteable from the repository root.
Link to code paths with relative paths so docs stay valid offline.
