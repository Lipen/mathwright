# Mathwright documentation

This directory follows the Diátaxis documentation system.
Open the [visual landing page](index.md) for capabilities, rendered examples and quick links.

## Start here

| Goal | Start with |
|---|---|
| Render your first formula | [Tutorial: your first Mathwright formula](tutorials/first-formula.md) |
| Use the command line | [How to use the CLI](how-to/use-the-cli.md) |
| Embed in Rust | [How to embed in a Rust application](how-to/embed-in-rust.md) |
| Produce a PDF | [How to export a formula as vector PDF](how-to/export-pdf.md) |
| Try the live playground | [Playground](playground.md) |
| Copy examples for every surface | [Examples](examples.md) |
| Read how to render on the web | [How to render on the web](how-to/render-on-the-web.md) |
| Try the desktop app | [How to use the desktop viewer](how-to/use-desktop-viewer.md) |
| Verify a change | [How to verify rendering](how-to/verify-rendering.md) |
| Publish docs to GitHub Pages | [How to publish the site](how-to/publish-the-site.md) |

## The four quadrants

### Tutorials

Tutorials take you by the hand through a first result.

- [Your first Mathwright formula](tutorials/first-formula.md)

### How-to guides

How-to guides solve a specific task with copy-pasteable steps.

- [Use the CLI](how-to/use-the-cli.md)
- [Embed in a Rust application](how-to/embed-in-rust.md)
- [Embed through the C ABI](how-to/embed-via-c-abi.md)
- [Render on the web](how-to/render-on-the-web.md)
- [Embed on OpenHarmony](how-to/embed-on-openharmony.md)
- [Export a formula as vector PDF](how-to/export-pdf.md)
- [Use the desktop viewer](how-to/use-desktop-viewer.md)
- [Verify a subset font](how-to/verify-font-subsets.md)
- [Verify rendering](how-to/verify-rendering.md)
- [Publish the documentation site](how-to/publish-the-site.md)

### Reference

Reference pages describe exact interfaces, formats and limits.

- [Input formats](reference/input-formats.md)
- [Supported TeX subset](reference/tex-subset.md)
- [Supported Typst math subset](reference/typst-math-subset.md)
- [CLI reference](reference/cli.md)
- [Just recipes reference](reference/just-recipes.md)
- [Scene format](reference/scene-format.md)
- [Errors and limits](reference/errors-and-limits.md)
- [Surfaces and API adapters](reference/surfaces.md)
- [C API reference](reference/c-api.md)

### Explanation

Explanation pages describe why the system is shaped this way.

- [Architecture](explanation/architecture.md)
- [How math fonts drive layout](explanation/math-fonts-and-layout.md)
- [Choosing a rendering target](explanation/rendering-targets.md)
- [Platform adapters](explanation/platform-adapters.md)
- [Determinism and performance](explanation/determinism-and-performance.md)

## Documentation rules for contributors

Every sentence goes on its own Markdown line.
Avoid semicolons and em dashes in prose.
Keep commands copy-pasteable from the repository root.
Link to code paths with relative paths so docs stay valid offline.
Confirm that every relative link resolves before committing.
