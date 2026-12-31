---
title: "Use MathML for accessibility and learning platforms"
description: "Generate presentation MathML from Mathwright, paste semantic math into HTML pages, and use it as a no-JavaScript fallback for screen readers and learning management systems."
---

Mathwright serializes presentation MathML from canonical Math IR.
The same parsed formula can produce SVG, PDF, PNG or a `<math>` element without running layout or downloading a math font.
A pasted `<math>` fragment renders natively in the browser without JavaScript, which makes it a practical fallback for HTML pages, exported documents and question banks in learning management systems such as Moodle.
The live [MathML beside the render demo](/mathwright/demos/mathml/) puts this output next to the SVG from the same formula.

## What Mathwright emits

`mathwright render --mathml` and the MathML APIs return only the `<math>` fragment, without an XML declaration, an HTML wrapper or `<semantics>` and `<annotation>` blocks.
The root element carries `xmlns="http://www.w3.org/1998/Math/MathML"` and adds `display="block"` for display mode.

Tokens become `<mi>`, `<mn>`, `<mo>` and `<mtext>`, and structures become `<mfrac>`, `<msqrt>`, `<mroot>`, scripts, limits, matrices and other presentation elements.
Styles map to `mathvariant`, colors map to `mathcolor` and `mathbackground`, and operators carry attributes such as `stretchy`, `fence` or `largeop`.
Most output uses MathML Core elements.
Boxed and canceled expressions use broader presentation MathML such as `<menclose>`, so check that target browsers and sanitizers keep it.

The markup carries no layout geometry, fonts or CSS.
The browser chooses the math font and spacing, so the same fragment can look different across platforms.

For the input `\frac{a+b}{c}` in display mode, Mathwright writes one line like this:

```html
<math xmlns="http://www.w3.org/1998/Math/MathML" display="block"><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>
```

Formatting the markup across lines in an editor does not change its meaning.
MathML carries semantics, not a screenshot.
It does not promise pixel parity with Mathwright SVG or with another browser.

## Get MathML from Mathwright

### Command line

```sh
mathwright render '\frac{a+b}{c}' --display --mathml formula.mathml
```

`--mathml` takes an output path, so the fragment goes to a file while `--json` reports artifact metadata instead of writing SVG to stdout.
Use `--format` for other input formats and `--preamble <FILE>` for TeX macros.
From a repository checkout, prefix the command with `cargo run -p mathwright-cli --`.

### Browser WASM

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();

const { mathml, warnings } = engine.renderMathMl("\\frac{a+b}{c}", {
  display: true,
});
document.getElementById("formula").innerHTML = mathml;
```

`renderMathMl` returns `{ mathml, warnings }` and accepts the same `format`, `display`, `preamble` and `limits` options as other engine calls.
The `@mathwright/wasm/slim` entry includes this API as well.
Node hosts use the same method name through `@mathwright/core`.
The core Rust API exposes `to_math_ml_document` and `to_math_ml_document_with_display`, and the C ABI exposes `mw_engine_render_mathml`.

### Web component

```html
<script type="module" src="/vendor/mathwright/element.js"></script>

<mathwright-formula id="formula" source="\frac{a+b}{c}"></mathwright-formula>

<script type="module">
  const formula = document.getElementById("formula");
  await customElements.whenDefined("mathwright-formula");
  await formula.render();
  const mathml = formula.getMathML();
  console.log(mathml);
</script>
```

With a bundler, import `@mathwright/wasm/element` instead of adding the external script tag.
`getMathML()` returns the current MathML snapshot after a successful strict render and returns `null` before the first render or while `streaming` is active.
You can also read it from a `mathwright-render` listener after the element updates.

### Node.js and static sites

```js
import { renderFormulaSvg } from "@mathwright/wasm/ssr";

const { svg, mathml, tex } = await renderFormulaSvg("\\frac{a+b}{c}", {
  display: true,
});
```

`renderFormulaSvg` returns `svg`, `mathml`, canonical `tex`, measurements and warnings for one formula, so a static site can emit both visual and semantic output at build time.
`renderFormulaHtml` wraps the pre-rendered SVG in a declarative shadow DOM for no-JavaScript rendering in modern browsers.
A plain `<math>` element instead hands the formula to the browser native MathML renderer.

## Copy and paste into HTML

Paste the generated fragment inside the HTML body where the formula belongs.
Do not add an XML prolog or an HTML wrapper.
The namespace attribute is part of the fragment and should stay.

```html
<p>
  Inline fraction:
  <math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>.
</p>

<math xmlns="http://www.w3.org/1998/Math/MathML" display="block"><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>
```

If your HTML editor escapes angle brackets into character entities, paste into the source or HTML view instead of the visual editor.
Content management systems and learning management system editors often sanitize HTML.
Allow the `<math>` element, its MathML children and attributes such as `xmlns`, `display`, `mathvariant`, `mathcolor`, `mathbackground`, `stretchy`, `fence`, `largeop`, `displaystyle` and `linethickness`.
If a sanitizer strips MathML or drops elements such as `<menclose>` and `<mpadded>`, simplify the formula markup or use the platform math support instead.

MathML uses browser fonts.
If a formula contains characters missing from the available fonts, glyph fallback may look wrong, so test the page with the font stack your learners actually have.

## Add MathML to question banks in learning platforms

Moodle HTML editors and question fields accept raw HTML only when the current user can use an HTML text format.
Paste the `<math>` fragment into the HTML source view of a label, description or question text, then check the saved page as a student.
Some filters and sanitizers strip MathML.
When the site does not allow MathML, use the Moodle built-in math filter or TeX input instead.

STACK questions are authored in CAS text and typeset by the STACK pipeline itself.
Raw `<math>` pasted into STACK question text is usually not the right input.
Use STACK CAS and TeX notation for live question text, and keep Mathwright MathML for exported HTML, static explanations or reports that leave the question engine.

Other learning and assessment platforms can keep `<math>` when they store question HTML and preserve unknown tags.
Check the import path, sanitizer and print or export flow.
If a system strips MathML, use its TeX or LaTeX mode, or keep an SVG with `aria-label` or a text alternative.

MathML gives a screen reader a structured math tree instead of a flat image, but speech output depends on the browser and screen reader pair.
Test with the assistive technology your learners use and add a human-written text alternative for high-stakes or unusual formulas.
For local speech plans, use `mathwright speech` and the `speech/1` plan described in [Use from agents](../use-mathwright-from-agents/).

## Browser support

Native MathML Core support is implemented in modern browser engines.
The table lists engine families rather than version numbers because support still changes and embedded browsers can lag.

| Browser engine | Native MathML | What to check |
|---|---|---|
| Chromium (Chrome, Edge, Chromium-based browsers) | Modern versions render MathML Core natively | Platform math fonts, embedded WebViews and sanitizers |
| Gecko (Firefox) | Native MathML Core rendering | Font coverage on Linux, Windows and macOS |
| WebKit (Safari on macOS, iOS and iPadOS) | Native MathML Core rendering | System math fonts and app WebViews |
| Other clients (email, PDF converters, embedded browsers) | Not guaranteed | Keep a text alternative or an SVG render |

MathML Core is a web standard and is rendered natively, without a math JavaScript library.
Exact line breaks, spacing and glyph shapes depend on the browser, operating system, installed fonts and CSS.
Do not expect pixel parity with Mathwright SVG or with another browser.

## SVG and MathML side by side

| Concern | Mathwright SVG | Native MathML |
|---|---|---|
| Geometry | Deterministic from OpenType MATH and the bundled font | Browser layout with browser fonts |
| JavaScript | None for static or SSR SVG | None for `<math>` |
| Text selection and search | Path-only by default, `selectable` adds a TeX layer | Native text and semantics |
| Accessibility | `role="img"`, `<title>` and `aria-label` | Structured math tree exposed by the browser, announcement varies |
| Portability | Same visual result across hosts | Depends on the browser and installed fonts |
| Best use | Print, PDF comparison, exact visual output | HTML semantics, no-JavaScript fallback, learning platform storage |

Keep SVG where the visual result must match print or another host.
Use MathML where markup semantics, browser text selection and no-JavaScript delivery matter.
The [MathML demo](/mathwright/demos/mathml/) shows both from one formula, and the [rendering targets explanation](../../explanation/rendering-targets/) summarizes the contract.

## Checklist before publishing

- Generate `<math>` from the CLI, `renderMathMl` or SSR and paste only the fragment.
- Verify that the target sanitizer keeps `<math>` and its children.
- Test the page with JavaScript disabled and on the target browsers.
- Test with the screen reader used by learners.
- Add `aria-label` or a text alternative when using SVG instead.
