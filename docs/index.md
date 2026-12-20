---
title: TeX math rendering in Rust
description: Deterministic TeX math rendering in Rust with OpenType MATH layout, SVG, PNG, PDF, WebAssembly, C ABI and MathML.
hide:
  - navigation
  - toc
  - path
  - footer
---

<div class="mw-landing">
<nav class="mw-topbar" aria-label="Landing sections">
<a href="#features">Features</a>
<a href="#inputs">Inputs</a>
<a href="#examples">Examples</a>
<a href="#pipeline">Pipeline</a>
<a href="#quickstart">Quick start</a>
<a href="how-to/use-the-cli/">CLI</a>
<a href="reference/input-formats/">Input formats</a>
<a href="reference/tex-subset/">TeX subset</a>
</nav>
<section class="mw-hero">
<div>
<p class="mw-eyebrow">Rust · 5 inputs · OpenType MATH</p>
<h1>Typeset math once.<br><span>Paint it anywhere.</span></h1>
<p class="mw-lead">Mathwright parses TeX, AST JSON, MathML, UnicodeMath and Typst math into canonical Math IR, builds a deterministic virtual model and Scene in <code>em</code> units, and renders SVG, PNG, vector PDF, Canvas commands and MathML across Rust, C, WASM, Node.js and OpenHarmony hosts.</p>
<div class="mw-actions">
<a class="mw-button mw-primary" href="playground/">Open playground</a>
<a class="mw-button" href="#quickstart">Quick start</a>
<a class="mw-button" href="tutorials/first-formula/">Tutorial</a>
<a class="mw-button" href="examples/">Examples</a>
</div>
</div>
<div class="mw-hero-stage" aria-label="Rendered formula example">
<div class="mw-stage-formula"><img class="mw-render-img" src="assets/examples/quadratic-v2.svg" alt="Rendered formula: the fraction a plus b over c equals the square root of x squared plus y squared"></div>
<div class="mw-stage-caption"><code>\frac{a+b}{c} = \sqrt{x^2 + y^2}</code><a href="playground/">Open in Playground</a></div>
</div>
</section>
<section class="mw-stats" aria-label="Project facts">
<div class="mw-stat"><strong>218</strong><span>corpus formulas with golden snapshots</span></div>
<div class="mw-stat"><strong>32</strong><span>expected error cases with offset checks</span></div>
<div class="mw-stat"><strong>5</strong><span>input formats sharing one Math IR</span></div>
<div class="mw-stat"><strong>19</strong><span>workspace crates sharing one core</span></div>
</section>
<section id="features" class="mw-section">
<div class="mw-section-head"><p class="mw-eyebrow">Capabilities</p><h2>Math typesetting with verifiable guarantees.</h2><p class="mw-lead">Every promise maps to a code path and a check, from font metrics to PDF structure.</p></div>
<div class="mw-card-grid">
<article class="mw-feature"><div class="mw-feature-top"><span class="mw-feature-index">01</span><h3>Canonical Math IR and Scene</h3></div><p>One model between every frontend and every backend.</p><ul class="mw-feature-list"><li>Five frontends lower to versioned Math IR</li><li>Layout emits glyph ids, rules and em-based paths</li><li>Postcard Scene is deterministic for identical inputs</li></ul><a class="mw-feature-link" href="reference/input-formats/">Input formats reference</a></article>
<article class="mw-feature"><div class="mw-feature-top"><span class="mw-feature-index">02</span><h3>OpenType MATH at runtime</h3></div><p>Typography comes from the font, not from a lookup table.</p><ul class="mw-feature-list"><li>Axis height, rule thickness and script scaling</li><li>Size variants and glyph assemblies for tall delimiters</li><li>Bundled Latin Modern Math and STIX Two Math</li></ul><a class="mw-feature-link" href="explanation/math-fonts-and-layout/">How MATH drives layout</a></article>
<article class="mw-feature"><div class="mw-feature-top"><span class="mw-feature-index">03</span><h3>Vector targets</h3></div><p>Clean paths for visual output without viewer surprises.</p><ul class="mw-feature-list"><li>Self-contained path-only SVG</li><li>Vector PDF built from the same Scene</li><li>No embedded fonts or font substitution drift</li></ul><a class="mw-feature-link" href="explanation/rendering-targets/">Choose a rendering target</a></article>
<article class="mw-feature"><div class="mw-feature-top"><span class="mw-feature-index">04</span><h3>Pixels and Canvas</h3></div><p>One Scene feeds raster and immediate-mode hosts alike.</p><ul class="mw-feature-list"><li>Straight RGBA and PNG from tiny-skia</li><li>Pixel-space Path2D draw commands</li><li>Shared layout across vector and raster outputs</li></ul><a class="mw-feature-link" href="how-to/render-on-the-web/">Render on the web</a></article>
<article class="mw-feature"><div class="mw-feature-top"><span class="mw-feature-index">05</span><h3>WebAssembly and the browser</h3></div><p>The full engine runs locally in a browser tab.</p><ul class="mw-feature-list"><li>Render, parse, inspect, measure and validate in WASM</li><li>Playground ships with bundled fonts and no server</li><li>Same layout bytes as native hosts</li></ul><a class="mw-feature-link" href="playground/">Open live Playground</a></article>
<article class="mw-feature"><div class="mw-feature-top"><span class="mw-feature-index">06</span><h3>Native and platform hosts</h3></div><p>Embed the engine where the document already lives.</p><ul class="mw-feature-list"><li>Rust facade and opaque C ABI handles</li><li>Node.js npm packages, MCP host and OpenHarmony N-API</li><li>Desktop viewer built with eframe</li></ul><a class="mw-feature-link" href="explanation/platform-adapters/">Platform adapters</a></article>
<article class="mw-feature"><div class="mw-feature-top"><span class="mw-feature-index">07</span><h3>Metrics and accessibility</h3></div><p>Understand the formula before drawing a single pixel.</p><ul class="mw-feature-list"><li>Virtual model with blocks, baselines and ink bounds</li><li>Font coverage and metrics without rendering</li><li>MathML Core and ARIA labels from canonical IR</li></ul><a class="mw-feature-link" href="reference/surfaces/">Surfaces reference</a></article>
<article class="mw-feature"><div class="mw-feature-top"><span class="mw-feature-index">08</span><h3>Verifiable corpus</h3></div><p>Every visual promise has a snapshot behind it.</p><ul class="mw-feature-list"><li>218 golden formulas with Scene and SVG snapshots</li><li>32 error cases with diagnostic offsets</li><li>Pixel goldens, PDF checks and subset font comparison</li></ul><a class="mw-feature-link" href="how-to/verify-rendering/">Verify rendering</a></article>
</div>
</section>
<section id="inputs" class="mw-section">
<div class="mw-section-head"><p class="mw-eyebrow">Inputs and boundaries</p><h2>Bring the format you already have.</h2><p class="mw-lead">Mathwright lowers five inputs into one Math IR and reports loss classes instead of guessing.</p></div>
<div class="mw-table-card">
<table class="mw-compare-table">
<thead><tr><th>Input</th><th>What it is</th><th>Status</th><th>Reference</th></tr></thead>
<tbody>
<tr><td><strong>TeX subset</strong></td><td>Familiar formula syntax with fractions, radicals, scripts, matrices and operator limits.</td><td><span class="mw-pill mw-pill--ready">Supported</span></td><td><a href="reference/tex-subset/">TeX subset</a></td></tr>
<tr><td><strong>AST JSON</strong></td><td>Versioned programmatic input for tools, pipelines and agents.</td><td><span class="mw-pill mw-pill--ready">Supported</span></td><td><a href="reference/input-formats/#ast-json">AST JSON</a></td></tr>
<tr><td><strong>MathML Core</strong></td><td>Presentation MathML subset for web content and accessible math.</td><td><span class="mw-pill mw-pill--ready">Supported</span></td><td><a href="reference/input-formats/#mathml-core-subset">MathML Core</a></td></tr>
<tr><td><strong>UnicodeMath</strong></td><td>Compact plain-text math with Unicode operators and matrices.</td><td><span class="mw-pill mw-pill--ready">Supported</span></td><td><a href="reference/input-formats/#unicodemath-subset">UnicodeMath</a></td></tr>
<tr><td><strong>Typst math</strong></td><td>Practical subset of Typst math mode with fractions, roots, matrices and styles.</td><td><span class="mw-pill mw-pill--ready">Supported</span></td><td><a href="reference/typst-math-subset/">Typst math</a></td></tr>
<tr><td><strong>OMML</strong></td><td>Office Math Markup exchange on demand.</td><td><span class="mw-pill mw-pill--planned">On demand</span></td><td><a href="reference/input-formats/">Input formats</a></td></tr>
</tbody>
</table>
</div>
<p class="mw-table-note">Full TeX with macros and packages is out of scope. Unsupported input fails with stable diagnostics and source offsets instead of silently degrading.</p>
</section>
<section id="examples" class="mw-section">
<div class="mw-section-head"><p class="mw-eyebrow">Examples</p><h2>Real formula output.</h2><p class="mw-lead">Every example is a path-only SVG generated by Mathwright from the bundled Latin Modern Math font.</p></div>
<div class="mw-examples-grid">
<figure class="mw-example-card"><div class="mw-example-stage"><img src="assets/examples/quadratic-v2.svg" alt="Fraction a plus b over c equals square root of x squared plus y squared"></div><figcaption><h3>Fractions and radicals</h3><code>\frac{a+b}{c} = \sqrt{x^2 + y^2}</code><a class="mw-example-open" href="playground/">Try in Playground</a></figcaption></figure>
<figure class="mw-example-card"><div class="mw-example-stage"><img src="assets/examples/sum-v2.svg" alt="Sum of i squared from i equals 1 to n equals n times n plus 1 times 2n plus 1 over 6"></div><figcaption><h3>Display limits</h3><code>\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}</code><a class="mw-example-open" href="playground/">Try in Playground</a></figcaption></figure>
<figure class="mw-example-card"><div class="mw-example-stage"><img src="assets/examples/matrix-v2.svg" alt="Two by two matrix with entries a, b, c, d in parentheses"></div><figcaption><h3>Environments</h3><code>\begin{pmatrix} a &amp; b \\ c &amp; d \end{pmatrix}</code><a class="mw-example-open" href="playground/">Try in Playground</a></figcaption></figure>
<figure class="mw-example-card"><div class="mw-example-stage"><img src="assets/examples/integral-v2.svg" alt="Integral from 0 to infinity of e to the minus x squared dx equals square root of pi over 2"></div><figcaption><h3>Integrals and spacing</h3><code>\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}</code><a class="mw-example-open" href="playground/">Try in Playground</a></figcaption></figure>
<figure class="mw-example-card"><div class="mw-example-stage"><img src="assets/examples/limit-v2.svg" alt="Limit as x approaches 0 of sin x over x equals 1"></div><figcaption><h3>Operator limits</h3><code>\lim_{x \to 0} \frac{\sin x}{x} = 1</code><a class="mw-example-open" href="playground/">Try in Playground</a></figcaption></figure>
<figure class="mw-example-card"><div class="mw-example-stage"><img src="assets/examples/styles-v2.svg" alt="R to the n maps to C and f hat equals vector v"></div><figcaption><h3>Plane-1 styles and accents</h3><code>\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}</code><a class="mw-example-open" href="playground/">Try in Playground</a></figcaption></figure>
</div>
</section>
<section id="pipeline" class="mw-section">
<div class="mw-section-head"><p class="mw-eyebrow">Pipeline</p><h2>One Math IR, every target.</h2><p class="mw-lead">Frontends produce canonical Math IR, layout reads font MATH data and builds the model and Scene, and renderers share that layout.</p></div>
<div class="mw-pipeline-box">
<svg class="mw-pipeline" viewBox="0 0 990 260" role="img" aria-labelledby="mw-pipe-title mw-pipe-desc" xmlns="http://www.w3.org/2000/svg"><title id="mw-pipe-title">Mathwright rendering pipeline</title><desc id="mw-pipe-desc">TeX, AST JSON, MathML, UnicodeMath and Typst math flow through Frontends to Math IR, through Layout with MATH constants to the virtual model and Scene, then fan out to SVG, PDF, PNG, Canvas commands and MathML.</desc><defs><marker id="mw-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="var(--mw-accent)"></path></marker></defs><rect class="mw-pipe-card" x="20" y="104" width="140" height="92" rx="14"></rect><text class="mw-pipe-title" x="36" y="140">Inputs</text><text class="mw-pipe-detail" x="36" y="161">5 formats</text><text class="mw-pipe-detail" x="36" y="177">diagnostics + losses</text><rect class="mw-pipe-card" x="196" y="104" width="150" height="92" rx="14"></rect><text class="mw-pipe-title" x="212" y="140">Frontends</text><text class="mw-pipe-detail" x="212" y="161">Math IR</text><text class="mw-pipe-detail" x="212" y="177">schema + source map</text><rect class="mw-pipe-card" x="382" y="104" width="174" height="92" rx="14"></rect><text class="mw-pipe-title" x="398" y="140">Layout</text><text class="mw-pipe-detail" x="398" y="161">MATH constants</text><text class="mw-pipe-detail" x="398" y="177">variants + assemblies</text><rect class="mw-pipe-card-accent" x="592" y="104" width="154" height="92" rx="14"></rect><text class="mw-pipe-title" x="608" y="140">Scene</text><text class="mw-pipe-detail" x="608" y="161">glyphs, rules, paths</text><text class="mw-pipe-detail" x="608" y="177">em coordinates</text><rect class="mw-pipe-out" x="820" y="16" width="150" height="42" rx="11"></rect><text class="mw-pipe-out-text" x="836" y="37" dominant-baseline="central">SVG</text><rect class="mw-pipe-out" x="820" y="78" width="150" height="42" rx="11"></rect><text class="mw-pipe-out-text" x="836" y="99" dominant-baseline="central">PDF</text><rect class="mw-pipe-out" x="820" y="140" width="150" height="42" rx="11"></rect><text class="mw-pipe-out-text" x="836" y="161" dominant-baseline="central">PNG</text><rect class="mw-pipe-out" x="820" y="202" width="150" height="42" rx="11"></rect><text class="mw-pipe-out-text" x="836" y="223" dominant-baseline="central">Canvas commands</text><path class="mw-pipe-arrow" d="M160 150 H196"></path><path class="mw-pipe-arrow" d="M346 150 H382"></path><path class="mw-pipe-arrow" d="M556 150 H592"></path><path class="mw-pipe-arrow" d="M746 150 C780 150 786 37 820 37"></path><path class="mw-pipe-arrow" d="M746 150 C780 150 786 99 820 99"></path><path class="mw-pipe-arrow" d="M746 150 C780 150 786 161 820 161"></path><path class="mw-pipe-arrow" d="M746 150 C780 150 786 223 820 223"></path></svg>
<div class="mw-pipeline-notes">
<div class="mw-note"><strong>One source of truth</strong><span>Scene items stay in <code>em</code>, so scale and color change only render options.</span></div>
<div class="mw-note"><strong>MathML from Math IR</strong><span>Accessibility MathML mirrors canonical Math IR independently of Scene geometry.</span></div>
<div class="mw-note"><strong>Measure without rendering</strong><span>Inspect and measure expose blocks, font metrics, coverage and baseline without loading a renderer.</span></div>
</div>
</div>
</section>
<section id="quickstart" class="mw-section">
<div class="mw-section-head"><p class="mw-eyebrow">Quick start</p><h2>From repository to output in a few commands.</h2><p class="mw-lead">The Justfile wraps checks, rendering, corpus reports and demo builds.</p></div>
<div class="mw-quick-grid">
<div class="mw-terminal"><div class="mw-terminal-head"><span>terminal</span></div><pre><span class="mw-prompt">$</span> cargo build --locked
<span class="mw-prompt">$</span> just render '\frac{a+b}{c}' out.svg --display
<span class="mw-prompt">$</span> just render '\sum_{i=1}^{n} i^2' out.pdf --display
<span class="mw-prompt">$</span> just report
<span class="mw-prompt">$</span> just check-all
<span class="mw-prompt">$</span> just web-demo</pre></div>
<div>
<div class="mw-docs-card"><h3>Try and get started</h3><ul><li><a href="playground/">Live playground</a> and <a href="examples/">examples for every surface</a></li><li><a href="tutorials/first-formula/">Your first Mathwright formula</a></li><li><a href="how-to/use-the-cli/">Use the CLI</a> and <a href="how-to/embed-in-rust/">embed in Rust</a></li><li><a href="how-to/export-pdf/">Export vector PDF</a> and <a href="how-to/render-on-the-web/">render on the web</a></li><li><a href="how-to/use-desktop-viewer/">Use the desktop viewer</a> and <a href="how-to/embed-on-openharmony/">embed on OpenHarmony</a></li><li><a href="how-to/verify-rendering/">Verify rendering</a> and <a href="how-to/verify-font-subsets/">verify font subsets</a></li></ul></div>
<div class="mw-docs-card"><h3>Reference and explanation</h3><ul><li><a href="reference/input-formats/">Input formats</a>, <a href="reference/tex-subset/">TeX subset</a> and <a href="reference/errors-and-limits/">errors and limits</a></li><li><a href="reference/cli/">CLI</a>, <a href="reference/surfaces/">surfaces</a>, <a href="reference/c-api/">C API</a> and <a href="reference/just-recipes/">Just recipes</a></li><li><a href="reference/scene-format/">Scene format</a> and <a href="reference/input-formats/#loss-matrix">loss matrix</a></li><li><a href="explanation/architecture/">Architecture</a> and <a href="explanation/math-fonts-and-layout/">how MATH drives layout</a></li><li><a href="explanation/platform-adapters/">Platform adapters</a>, <a href="explanation/rendering-targets/">choosing a target</a> and <a href="explanation/determinism-and-performance/">determinism</a></li></ul></div>
</div>
</div>
</section>
<p class="mw-footnote">Mathwright 0.2.0 · MIT OR Apache-2.0 · Bundled fonts keep their own licenses in <code>fonts/</code>.</p>
</div>
