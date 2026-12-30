# Contributing to Mathwright

Mathwright is a deterministic math layout and interchange runtime written in Rust.
It turns TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML and AST JSON into one canonical Math IR and produces SVG, PDF, raster output, draw commands, MathML, text exports and speech plans across web, native and server hosts.

Contributions are welcome in the core, input frontends, layout, renderers, hosts, documentation, examples and integration recipes.
The project values small, verifiable changes over broad rewrites.

## Before you start

- Search existing issues and pull requests before opening a new one.
- Open an issue first for a new input format, a new host, a public contract change or a large refactor.
- Keep formulas, fixtures and test cases small enough to understand and reproduce.
- Do not include secrets, private fonts or private project files in issues, tests or commits.
- Do not reference `.dev/`, private notes or internal planning files in tracked files.

## Project map

| Area | Crates and paths | Responsibility |
|---|---|---|
| Contracts | `crates/mathwright-contract` | Version constants, public schema identifiers and reset versions |
| Math IR | `crates/mathwright-ir` | Canonical document, diagnostics, source map and validation |
| Inputs | `crates/mathwright-input` | TeX, AST JSON, MathML, UnicodeMath, AsciiMath, Typst math and OMML adapters |
| Public model | `crates/mathwright-model` | Virtual model, block geometry and font metrics |
| Core layout | `crates/mathwright-core` | Layout, engine limits, cache, inspection, MathML and text export |
| Speech | `crates/mathwright-speech` | Neutral `speech/1` plan and optional basic English renderer |
| Fonts | `crates/mathwright-font` | OpenType `MATH` parsing, shaping, outlines and font reports |
| Scene | `crates/mathwright-scene` | Internal geometry schema and serialization |
| Renderers | `crates/mathwright-render`, `crates/mathwright-svg`, `crates/mathwright-raster`, `crates/mathwright-pdf` | Backend contract, SVG, raster and PDF output |
| Public facade | `src/` and `crates/mathwright-agent` | Stable Rust API, agent envelope and shared operations |
| Hosts | `crates/mathwright-ffi`, `crates/mathwright-wasm`, `crates/mathwright-node`, `crates/mathwright-ohos`, `crates/mathwright-cli`, `crates/mathwright-mcp` | C ABI, C++, web, Node.js, OpenHarmony, CLI and MCP |
| Platform packages | `android/`, `apple/`, `java/`, `cpp/`, `ohos/`, `packaging/` | Native host packages and wrappers |
| Website and demos | `website/`, `playground/` | Documentation site, Playground and live component demos |

The core never knows about pixels, platforms, FFI, font file formats or file paths.
The Scene is the only contract between layout and render backends.
Public and private boundaries are described in the [architecture guide](https://lipen.github.io/mathwright/docs/explanation/architecture/) and the [platform adapters guide](https://lipen.github.io/mathwright/docs/explanation/platform-adapters/).

## Local setup

Mathwright uses Rust 1.88 or newer, edition 2024 and a recent `just` release.
The website and Node.js checks also need Node.js with npm.
Building the browser package needs `wasm-pack` and the `wasm32-unknown-unknown` target.

```sh
cargo build
cargo test
just --list
```

Use the narrowest check that covers your change while developing.
Run the broader gates before opening a pull request.

| Change | Check |
|---|---|
| Parser, IR, layout, renderer or facade | `just check` |
| Website, README or documentation | `just check-docs` |
| Web component or SSR | `just check-element` |
| Node.js API or packaging | `just check-node` |
| Golden corpus or symbols | `just golden` |
| Fuzz targets | `just check-fuzz` |

The site can be previewed locally with `just docs-preview` or developed with `just docs`.
The standalone Playground runs with `just playground`.
Run `just --list` for the full recipe reference.

## Good first contributions

Small, self-contained changes are the easiest way to learn the codebase.

- Add or fix a TeX symbol or delimiter with tests, documentation and a golden example.
- Add a MathML, Typst math, UnicodeMath, AsciiMath or OMML edge case with an explicit diagnostic.
- Add a corpus formula that exercises one layout rule.
- Add a host smoke check for an error code, limit or result schema.
- Improve an English or Russian documentation page and keep both languages aligned.
- Add a browser check for the web component, Playground or demo page.
- Publish an integration recipe for Markdown, an editor, an LMS or a native UI toolkit.

Before starting a large item, describe the intended slice in an issue.
A focused pull request is easier to review than a branch that mixes a feature, a refactor and a formatting sweep.

## Common contribution paths

### Symbols and delimiters

TeX symbol bindings live in `crates/mathwright-input/src/vocabulary.rs`.
TeX delimiters and `\left`, `\right`, `\middle` and `\genfrac` resolution live in `crates/mathwright-input/src/tex/parser.rs`.
Update both the English and Russian `tex-subset.md` pages when a command becomes public.
Add or update the parser tests and golden snapshots when the new notation changes output.

### Input frontends

A frontend belongs in `crates/mathwright-input` and lowers into the canonical Math IR.
It must reuse shared diagnostics, source spans, limits and version identifiers.
Add focused parser tests, validation tests and documentation for the accepted subset.
Do not add a new input format to `auto` without a concrete consumer and a compatibility plan.

### Layout and renderers

Layout rules live in `crates/mathwright-core`, and Scene schema details live in `crates/mathwright-scene`.
Keep layout deterministic and avoid libm or HashMap iteration order.
Add golden snapshots when geometry changes, and bump `LAYOUT_VERSION` when output changes.
A renderer consumes Scene and does not parse input or redefine layout rules.

### Hosts and platform packages

A new host wraps the existing engine and reports the same schemas, error kinds, limits, capabilities and determinism rules as the other hosts.
Prefer extending C ABI, WASM or an existing adapter over adding a new runtime.
Every new host should include a smoke test, documentation and a clear maintainer for future updates.
Capabilities must honestly describe what the host supports.

### Website and documentation

English source pages live under `website/src/content/docs/docs/`.
Russian mirrors live under `website/src/content/docs/ru/docs/`.
Keep the same page set and frontmatter in both languages.
Write one sentence per line and avoid semicolons and em dashes in prose.
Public pages describe current behavior positively and do not mention private planning files.

## Pull requests

A pull request should solve one clear problem and explain its evidence.

- Use a conventional commit subject such as `fix: keep integral limits inside the slant` or `feat: add OMML export`.
- Keep the commit subject on one line with no body unless a body is essential.
- Add a regression test for a bug fix or an edge case.
- Run the narrowest relevant check and report the result.
- Update public documentation and `CHANGELOG.md` when user-visible behavior changes.
- Do not bump versions or edit release headings unless the change is an explicit release task.
- Remove throwaway scripts, generated junk and unrelated formatting changes.

A maintainer may ask for a change to be split into smaller pull requests.
That is normal for a codebase with a shared engine and several host surfaces.

## Reporting bugs and requesting features

Use the GitHub issue templates and include the smallest reproducible input.
If a template does not fit, open a plain issue and describe the problem in your own words.
For rendering bugs, include the formula, format, options, font information, host and version.
For conversion bugs, include the source input and the exported output or loss diagnostics.
For host bugs, include the platform, package version and the command or code path that failed.
For an integration idea, include the target ecosystem and the workflow you want to support.

## Where to ask

Open a GitHub issue for bugs, feature requests and integration ideas.
Use pull request discussions for questions about a specific change.
The public documentation, Playground and live demos are the fastest way to confirm expected behavior.
