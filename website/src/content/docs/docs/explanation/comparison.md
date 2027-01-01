---
title: "How does Mathwright compare?"
description: "Compare Mathwright with MathJax, KaTeX, Typst, LaTeX, MathML Core and MathLive."
---

Mathwright is a formula engine for deterministic layout and multi-target rendering. It parses seven math formats into one canonical Math IR, lays formulas out with OpenType `MATH` data and renders SVG, PDF, PNG, RGBA and Canvas commands, with MathML Core for semantics.

It is not a browser math renderer, a visual formula editor or a document typesetting system.

## At a glance

| Project | Role | Strengths | Trade-offs |
|---|---|---|---|
| MathJax | Browser and Node math typesetting over DOM adapters | Broad TeX, MathML and AsciiMath coverage, CHTML and SVG output, speech and accessibility tooling | Metrics depend on a DOM adapter and browser fonts, and deterministic device-independent geometry is not the engine contract. |
| KaTeX | Fast synchronous JavaScript TeX renderer | Quick browser rendering, small API, HTML and CSS output | Layout depends on browser CSS and fonts, TeX coverage is a subset, and there is no native host or shared geometry pipeline. |
| Typst | Rust document compiler with modern math syntax | Integrated documents, PDF and SVG output, strong Rust tooling | It is a document compiler, not a multi-input formula library with one shared IR and render pipeline. |
| LaTeX and TeX | Full document typesetting and macro ecosystem | Widest package coverage, decades of typographic knowledge, high fidelity for papers and books | It is a full document toolchain rather than an embeddable formula kernel. Mathwright supports math-mode TeX, selected `amsmath` and `mathtools` commands and a bounded preamble, not LaTeX classes or packages. |
| MathML Core | Web standard for semantic math markup | Standard semantics, accessibility hooks, native browser styling, copy and paste | Browser layout and font metrics vary by platform, and MathML alone does not produce deterministic SVG, PDF or PNG files. |
| MathLive | Interactive web math editor | Visual editing, virtual keyboard, LaTeX and MathML workflows | It is an editor UI rather than a layout or rendering backend. |

## How does Mathwright differ?

Mathwright makes three guarantees that the projects above do not set as their primary contract. The same input, options, font bytes and layout version produce byte-identical geometry on every supported host. Math glyphs come only from registered OpenType `MATH` fonts, so output never depends on system fonts. Unsupported syntax returns a structured error with a stable code and byte offset, and every host shares the same limits and error codes.

The canonical Math IR and MathML export are direct outputs of the engine. A host can inspect or transform a formula tree without running layout, and semantic MathML does not depend on rendering. Geometry stays in one internal Scene in `em`, separate from painting and from the semantic tree.

## Embedding surfaces

Mathwright ships one core behind several small surfaces. Rust applications use the facade directly. C and C++ hosts link the C ABI and use the generated header or header-only wrapper. JVM, Android and Apple hosts wrap the same C ABI with native types, while WebAssembly and Node.js expose the engine to JavaScript. See [Platform adapters](../platform-adapters/) for the full host matrix and [API and adapters](../../reference/surfaces/) for the shared operation list.

## Honest boundaries

Mathwright lays out one formula at a time. An opt-in `wrap-width` and `wrap-align` can break a root display row at top-level operators with centered or left-aligned lines, while paragraph composition, equation numbering and document references belong to the host. The TeX frontend parses a practical math-mode subset and a bounded preamble, not arbitrary TeX programming. PDF output is path-only and deterministic by default, with an opt-in text layer for search and copy. Mathwright has no CSS or HTML renderer, visual formula editor or speech rule engine.

## Which tool fits your task?

- **MathJax** for rich browser pages with broad macro coverage and accessibility tooling.
- **KaTeX** for lightweight DOM math where browser CSS is fine.
- **MathLive** for interactive formula editing.
- **Typst** for authoring complete Typst documents.
- **LaTeX or TeX** for full document fidelity and package compatibility.
- **Mathwright** for compiled hosts, services, agents and pipelines that need deterministic geometry, no DOM runtime and SVG, PDF, PNG, Canvas and MathML from one layout.

See [Architecture](../architecture/) and [Rendering targets](../rendering-targets/) for the engine contract.
