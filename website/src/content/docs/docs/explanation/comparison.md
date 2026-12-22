---
title: "How does Mathwright compare?"
description: "Compare Mathwright with MathJax, KaTeX, Typst, LaTeX, MathML Core and MathLive."
---

Mathwright is a formula-focused engine for deterministic layout and multi-target rendering.
It lowers several math inputs into one canonical Math IR, lays out formulas with OpenType `MATH` data and produces a Scene for SVG, PDF, PNG and Canvas plus MathML Core for semantics.
It is not a drop-in replacement for a full browser math renderer, a visual formula editor or a document typesetting system.

## At a glance

| Project | Primary role | Strengths | Tradeoffs and fit with Mathwright |
|---|---|---|---|
| MathJax | Browser and Node.js math typesetting with DOM-oriented output | Broad TeX/MathML/AsciiMath coverage, CHTML and SVG output, mature web ecosystem, Speech Rule Engine and Explorer accessibility tools | Rendering and metrics are browser and DOM-adapter based, deterministic device-independent geometry is not an engine contract, and the JavaScript runtime and ecosystem are much larger. Mathwright is intentionally narrower and does not replace MathJax in rich browser pages. |
| KaTeX | Fast synchronous JavaScript TeX renderer | Very fast browser rendering, small API, HTML+CSS and MathML output, wide adoption in web documentation | Layout depends on browser CSS and fonts, TeX coverage is a subset, and there are no native hosts or Scene, PDF and PNG pipeline. Choose KaTeX for lightweight DOM math in web pages. |
| Typst | Rust document compiler with a modern math syntax | Integrated document typesetting, PDF and SVG output, modern math syntax, strong Rust tooling | Typst is a document compiler rather than a multi-input formula IR and Scene library. It does not consume TeX, MathML, OMML or AST JSON as one shared formula contract. Choose Typst when authoring whole Typst documents. |
| LaTeX and TeX | Full document typesetting and macro ecosystem | Broadest package and macro coverage, decades of typographic knowledge, high fidelity for papers and books | A full document toolchain and macro system rather than a lightweight embeddable formula kernel. Mathwright implements a math-mode subset, including selected `amsmath` and `mathtools` commands by default and bounded TeX preamble macros, but not LaTeX classes, packages, unrestricted macros or document counters. |
| MathML Core | Web standard for semantic math markup and browser rendering | Standard semantics, accessibility hooks, native browser styling, copy and paste | Layout and font metrics depend on the browser, and MathML alone is not a deterministic cross-platform Scene, PDF or PNG API. Mathwright consumes a MathML Core subset and emits MathML Core, while its backends paint a Scene. |
| MathLive | Interactive web math editor | Visual formula editing, virtual keyboard, LaTeX and MathML editing workflows | An editor UI, not a layout or rendering backend. It can complement a formula renderer, while Mathwright focuses on embedding, layout and deterministic outputs. |

## Where is Mathwright different?

Conceptually Scene is closer to a formula-scoped device-independent display list than to a DOM tree, but it is not a page layout format like DVI.
Scene is in `em` with the baseline at `y = 0` and the y axis pointing up, and its current schema version is `3`.
SVG, PDF, PNG and Canvas consume Scene, while MathML Core is serialized from canonical Math IR rather than painted from Scene.
Equal input, options, font bytes and layout version produce byte-identical Scene and PDF output across supported hosts.
Mathwright registers OpenType MATH fonts explicitly and never falls back to system fonts for math glyphs.
Unsupported syntax returns a structured error with a code and byte offset, and host adapters share the same limits and error codes.

## DOM-oriented engines and MathJax

MathJax can run in browsers and in Node.js through DOM adapters such as liteDOM, and its CHTML, SVG, Speech Rule Engine and Explorer ecosystem makes it a strong choice for rich browser pages.
The difference is not that MathJax requires headless Chrome or jsdom in every environment.
MathJax rendering and metrics are built around a DOM adapter and browser or web-font metrics, so deterministic device-independent geometry is not an engine contract.
MathJax still exposes its own MathML and TeX trees and APIs, but Mathwright makes the normalized semantic graph a direct public artifact for tools and hosts.

## Embedding surfaces

Mathwright exposes several integration levels instead of one browser-oriented API.

| Surface | Role |
|---|---|
| Rust facade (`mathwright` and workspace crates) | Direct access to `Engine`, layout, Math IR, Scene and renderers without FFI overhead. |
| C ABI (`include/mathwright.h`) | Opaque handles for C, C++, embedded and FFI hosts. Hosts link a compiled native library and do not need a Rust toolchain or Rust sources. |
| JVM host (`java/`) | Java 22+ Foreign Function and Memory API over the C ABI for Java and Kotlin, without JNI or JNA. |
| Node.js N-API (`@mathwright/core`) | Native addon for Node.js, Electron and worker threads. |
| Browser and Node WASM (`@mathwright/wasm`) | wasm-bindgen package for browser and Node.js WASM hosts. The CI size gate is 2.5 MiB raw and 900 KiB gzip, and arbitrary edge WASM runtimes are not claimed without runtime-specific testing. |
| OpenHarmony N-API (`mathwright-ohos`) | ArkTS N-API module and HAR that do not require a WebView or browser runtime. |
| Math IR and AST JSON | Semantic representation for inspection, validation, CAS integration and alternative views. `MathIrDocument.source_map`, diagnostic spans and `Inspect` source spans are available today. |
| Scene | Versioned deterministic display list in `em` used by SVG, PDF, PNG and Canvas and exposed through Rust and C ABI scene handles for cached geometry. It is Mathwright's versioned geometry contract, not a universal interchange standard. |

## Semantic access and source metadata

The public semantic representation is `MathIrDocument` (`math-ir/1`) and `ast-json/1`, while layout uses an internal expression representation after normalization.
MathML Core is serialized from canonical Math IR rather than reconstructed from Scene.
Source metadata is attached to IR nodes, diagnostics and inspection results, while `VirtualModel.scene_bindings` maps Scene items to blocks and their source spans without changing the Scene schema.

## Honest boundaries

Mathwright lays out one formula at a time.
Line breaking, paragraph composition, equation numbering and document references belong to the host.
The TeX profile is a practical math-mode subset, not full LaTeX; it accepts bounded `\newcommand`, `\def` and `\DeclareMathOperator` only in a separate preamble and does not execute package files or arbitrary TeX.
The PDF backend is path-only and deterministic by default, with an opt-in Type3 text layer for ToUnicode and ActualText, without embedded font programs or tagged PDF structure.
Mathwright has no CHTML renderer, visual formula editor or speech rule engine.

## When to choose another project?

Choose MathJax when a browser page needs rich DOM integration, broad LaTeX macro coverage, CHTML output and its speech or Explorer ecosystem.
Choose KaTeX when a web page needs fast, lightweight DOM math with CSS styling.
Choose MathLive when users need an interactive visual formula editor.
Choose Typst when the task is authoring and compiling complete Typst documents.
Choose LaTeX or TeX when complete document fidelity and package compatibility are the priority.
Choose native MathML when semantic browser math is enough and cross-platform geometry or backend files are not required.

## When does Mathwright fit?

Choose Mathwright when a host needs a compiled formula engine with no DOM or browser runtime dependency.
Typical fits are native mobile and desktop applications, Rust and C services, PDF and report pipelines, agent tools, server-side rendering, deterministic Scene caching and applications that need SVG, PDF, PNG and Canvas from one layout.
The engine exposes Rust, C ABI, browser WASM, Node.js, JVM, Swift, Android and OpenHarmony hosts, plus a CLI and MCP surface.

See [Architecture](../architecture/), [Rendering targets](../rendering-targets/) and [Platform adapters](../platform-adapters/) for the contract details.
