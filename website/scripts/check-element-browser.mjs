// @ts-nocheck
// Browser and SSR contract checks for the <mathwright-formula> custom element.
//
// Run with:
//   just check-element

import assert from "node:assert/strict";
import { createServer } from "node:http";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, extname, join, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { chromium } from "playwright";

const websiteRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repoRoot = resolve(websiteRoot, "..");
const pkgRoot = join(repoRoot, "crates", "mathwright-wasm", "pkg");
const elementSource = join(repoRoot, "crates", "mathwright-wasm", "element.js");
const elementTypes = join(repoRoot, "crates", "mathwright-wasm", "element.d.ts");
const elementShared = join(repoRoot, "crates", "mathwright-wasm", "element-shared.js");
const ssrSource = join(repoRoot, "crates", "mathwright-wasm", "ssr.js");
const fontsRoot = join(repoRoot, "fonts");

if (!existsSync(join(pkgRoot, "mathwright_wasm.js")) || !existsSync(join(pkgRoot, "slim", "mathwright_wasm.js"))) {
  console.error("check-element-browser: crates/mathwright-wasm/pkg is missing, run `just web-build` first");
  process.exit(1);
}

const mime = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".wasm": "application/wasm",
  ".otf": "font/otf",
  ".txt": "text/plain; charset=utf-8",
  ".md": "text/markdown; charset=utf-8",
};

const fixtureHtml = `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>element fixture</title><script type="module" src="/pkg/element.js"></script></head>
<body><main id="app"></main></body>
</html>`;

const optOutHtml = `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><title>element opt-out fixture</title></head>
<body>
<script>globalThis.MATHWRIGHT_ELEMENT_AUTO_DEFINE = false;</script>
<script type="module">
  import * as module from "/pkg/element.js";
  globalThis.__elementModule = module;
  globalThis.__autoDefined = Boolean(customElements.get("mathwright-formula"));
</script>
</body>
</html>`;

const dynamicRoutes = new Map();

function resolveRequest(pathname) {
  const clean = decodeURIComponent(pathname);
  if (dynamicRoutes.has(clean)) return { kind: "text", mime: "text/html; charset=utf-8", content: dynamicRoutes.get(clean) };
  if (clean === "/fixture.html") return { kind: "text", mime: "text/html; charset=utf-8", content: fixtureHtml };
  if (clean === "/optout.html") return { kind: "text", mime: "text/html; charset=utf-8", content: optOutHtml };
  if (clean === "/pkg/element.js") return { kind: "file", path: elementSource };
  if (clean === "/pkg/element.d.ts") return { kind: "file", path: elementTypes };
  if (clean === "/pkg/element-shared.js") return { kind: "file", path: elementShared };
  if (clean.startsWith("/pkg/fonts/")) {
    const name = clean.slice("/pkg/fonts/".length);
    return { kind: "file", path: join(fontsRoot, name) };
  }
  if (clean.startsWith("/pkg/")) {
    return { kind: "file", path: join(pkgRoot, clean.slice("/pkg/".length)) };
  }
  if (clean.startsWith("/fonts/")) {
    return { kind: "file", path: join(fontsRoot, clean.slice("/fonts/".length)) };
  }
  return null;
}

function serveFile(response, file, baseRoot) {
  if (!file.startsWith(baseRoot + sep) || !existsSync(file) || statSync(file).isDirectory()) {
    response.writeHead(404, { "content-type": "text/plain; charset=utf-8" });
    response.end("not found");
    return;
  }
  response.writeHead(200, { "content-type": mime[extname(file)] ?? "application/octet-stream" });
  response.end(readFileSync(file));
}

const server = createServer((request, response) => {
  try {
    const url = new URL(request.url ?? "/", "http://127.0.0.1");
    const resolved = resolveRequest(url.pathname);
    if (!resolved) {
      response.writeHead(404, { "content-type": "text/plain; charset=utf-8" });
      response.end("not found");
      return;
    }
    if (resolved.kind === "text") {
      response.writeHead(200, { "content-type": resolved.mime });
      response.end(resolved.content);
      return;
    }
    const base =
      resolved.path.startsWith(elementSource) || resolved.path.startsWith(elementTypes)
        ? join(repoRoot, "crates", "mathwright-wasm")
        : resolved.path === elementShared
          ? join(repoRoot, "crates", "mathwright-wasm")
          : resolved.path.startsWith(pkgRoot)
          ? pkgRoot
          : resolved.path.startsWith(fontsRoot)
            ? fontsRoot
            : null;
    if (!base) {
      response.writeHead(404, { "content-type": "text/plain; charset=utf-8" });
      response.end("not found");
      return;
    }
    serveFile(response, resolved.path, base);
  } catch (error) {
    response.writeHead(500, { "content-type": "text/plain; charset=utf-8" });
    response.end(String(error));
  }
});

await new Promise((resolveServer) => server.listen(0, "127.0.0.1", resolveServer));
const origin = `http://127.0.0.1:${server.address().port}`;
let checks = 0;

function ok(name) {
  checks += 1;
  console.log(`ok ${name}`);
}

// SSR-safe import in Node: no DOM access at module evaluation time.
const nodeModule = await import(pathToFileURL(elementSource).href);
assert.equal(typeof nodeModule.defineMathwrightElement, "function", "defineMathwrightElement export exists");
assert.equal(nodeModule.defineMathwrightElement(), undefined, "defineMathwrightElement is a no-op without DOM");
ok("ssr import");

// Stage a temporary package directory for the Node SSR helper. This keeps the source checkout layout independent
// from the generated pkg/ asset copies and lets the test run with plain wasm-pack artifacts in CI.
const ssrDir = mkdtempSync(join(tmpdir(), "mathwright-ssr-"));
cpSync(join(pkgRoot, "slim"), join(ssrDir, "slim"), { recursive: true });
cpSync(elementShared, join(ssrDir, "element-shared.js"));
cpSync(ssrSource, join(ssrDir, "ssr.js"));
mkdirSync(join(ssrDir, "fonts"), { recursive: true });
cpSync(join(fontsRoot, "latinmodern-math.otf"), join(ssrDir, "fonts", "latinmodern-math.otf"));
const ssr = await import(pathToFileURL(join(ssrDir, "ssr.js")).href);
const preambleMacro = "\\newcommand{\\R}{\\mathbb{R}}";
const operatorPreamble = String.raw`\DeclareMathOperator{\R}{rank}\DeclareMathOperator*{\argmax}{arg\,max}`;
const oversizedPreamble = " ".repeat(5000);
const ssrBasic = await ssr.renderFormulaSvg("\\frac{a+b}{c}");
assert.ok(ssrBasic.svg.startsWith("<svg "), "SSR returns SVG markup");
assert.ok(ssrBasic.svg.includes('role="img"'), "SSR SVG has img role");
assert.ok(ssrBasic.svg.includes('data-mathwright-ssr="1"'), "SSR SVG carries the hydration marker");
assert.match(ssrBasic.svg, /width="[0-9.]+em"/, "SSR SVG uses em width");
assert.match(ssrBasic.svg, /vertical-align:-[0-9.]+em/, "SSR SVG carries baseline alignment");
assert.ok(ssrBasic.svg.includes("currentColor"), "SSR SVG defaults to currentColor");
assert.ok(ssrBasic.mathml.includes("<math"), "SSR returns MathML");
assert.equal(ssrBasic.tex, "\\frac{a + b}{c}", "SSR returns canonical TeX");
assert.equal(ssrBasic.measurements.schema_version, "measurements/1", "SSR returns measurements schema");
assert.equal(ssrBasic.measurements.units, "em", "SSR measurements use em");
assert.ok(ssrBasic.measurements.width > 0 && ssrBasic.measurements.ascent > 0, "SSR measurements report geometry");
assert.equal(typeof ssrBasic.measurements.layout_fingerprint, "string", "SSR measurements include font fingerprint");
assert.ok(Array.isArray(ssrBasic.warnings));
const ssrSelectable = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { selectable: true });
assert.ok(ssrSelectable.includes('selectable=""'), "SSR HTML exposes selectable attribute");
assert.ok(ssrSelectable.includes('class="mw-text-layer"'), "SSR HTML includes selectable text layer");
assert.ok(ssrSelectable.includes('aria-hidden="true"'), "selectable layer stays aria-hidden");
assert.ok(ssrSelectable.includes("position:relative"), "selectable SSR scopes the host position");
assert.ok(
  ssrSelectable.includes(".mw-text-layer::selection{background:rgba(37,99,235,0.18)"),
  "selectable SSR styles selection as a translucent highlight",
);
assert.ok(ssrSelectable.includes(ssrBasic.tex), "selectable layer carries canonical TeX");
const ssrSelectableTex = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { selectable: true, copy: "tex" });
assert.equal(ssrSelectableTex, ssrSelectable, "explicit tex copy preserves the default SSR markup and key");
const ssrCopySource = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { selectable: true, copy: "source" });
assert.ok(ssrCopySource.includes('copy="source"'), "SSR HTML exposes copy mode");
assert.ok(ssrCopySource.includes(">\\frac{a+b}{c}</span>"), "source copy keeps the original input");
const ssrCopyUnicode = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { selectable: true, copy: "unicodemath" });
assert.ok(ssrCopyUnicode.includes('copy="unicodemath"'), "SSR HTML exposes unicodemath copy mode");
assert.ok(ssrCopyUnicode.includes(">{a + b}/{c}</span>"), "unicodemath copy uses canonical text export");
const ssrCopyIgnored = await ssr.renderFormulaHtml("x^2", { copy: "bogus" });
assert.ok(!ssrCopyIgnored.includes("copy="), "copy without selectable is ignored");
assert.ok(!ssrCopyIgnored.includes("mw-text-layer"), "copy without selectable does not add a conditionally absent layer");
await assert.rejects(
  () => ssr.renderFormulaHtml("x", { selectable: true, copy: "bogus" }),
  (error) => error.name === "MathwrightError" && error.kind === "invalid_argument",
  "SSR rejects unknown copy mode when selectable is enabled",
);
const ssrSvgCopy = await ssr.renderFormulaSvg("x^2", { copy: "source" });
assert.ok(!("copyText" in ssrSvgCopy), "renderFormulaSvg keeps its existing result shape for copy");
const ssrNotSelectable = await ssr.renderFormulaHtml("\\frac{a+b}{c}");
assert.ok(!ssrNotSelectable.includes('class="mw-text-layer"'), "default SSR omits selectable layer");
const ssrSelectableEmpty = await ssr.renderFormulaHtml("", { selectable: true });
assert.ok(ssrSelectableEmpty.includes('class="mw-text-layer"'), "empty selectable SSR still emits the layer");
assert.ok(ssrSelectableEmpty.includes('></span>'), "empty selectable SSR layer has empty text");
const ssrDisplay = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { display: true });
assert.ok(ssrDisplay.includes('display=""'), "display SSR exposes the display attribute");
assert.ok(ssrDisplay.includes("overflow-x:auto"), "display SSR scrolls horizontally by default");
assert.ok(ssrDisplay.includes("max-width:none"), "display SSR keeps the natural formula width by default");
const ssrDisplayScale = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { display: true, fit: "scale" });
assert.ok(ssrDisplayScale.includes('fit="scale"'), "scale SSR exposes the fit attribute");
assert.ok(ssrDisplayScale.includes("max-width:100%"), "scale SSR caps the SVG width");
const ssrDisplaySelectable = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { display: true, selectable: true });
assert.ok(
  /class="mw-text-layer"[^>]*style="[^"]*;width:[0-9.]+em/.test(ssrDisplaySelectable),
  "display selectable layer matches the natural formula width",
);
const ssrInlineSelectableLayer = ssrSelectable.match(/class="mw-text-layer"[^>]*style="([^"]*)"/);
assert.ok(ssrInlineSelectableLayer && !ssrInlineSelectableLayer[1].includes("width:"), "inline selectable layer uses the host width");
const wrapTex = String.raw`\sum_{k=1}^{n}\frac{\alpha_k \beta_k}{\gamma_k + \delta_k} = \frac{\sum_{k=1}^{n}\alpha_k \beta_k}{1 + \sum_{k=1}^{n}\gamma_k \delta_k} + \frac{\sum_{j=1}^{m}\lambda_j \mu_j}{\sum_{j=1}^{m}\rho_j \sigma_j}`;
const unwrappedSvg = await ssr.renderFormulaSvg(wrapTex, { display: true });
const wrappedSvg = await ssr.renderFormulaSvg(wrapTex, { display: true, wrapWidth: 8 });
const svgSize = (markup) => {
  const match = markup.match(/ width="([0-9.]+)em" height="([0-9.]+)em"/);
  assert.ok(match, "SVG exposes em dimensions");
  return { width: Number(match[1]), height: Number(match[2]) };
};
const unwrappedSize = svgSize(unwrappedSvg.svg);
const wrappedSize = svgSize(wrappedSvg.svg);
assert.ok(wrappedSize.width < unwrappedSize.width, "wrapWidth narrows the widest line");
assert.ok(wrappedSize.height > unwrappedSize.height, "wrapWidth adds lines to the SVG");
const wrappedLeftSvg = await ssr.renderFormulaSvg(wrapTex, { display: true, wrapWidth: 8, wrapAlign: "left" });
assert.notEqual(wrappedLeftSvg.svg, wrappedSvg.svg, "wrapAlign left changes wrapped line positions");
const ssrWrappedHtml = await ssr.renderFormulaHtml(wrapTex, { display: true, wrapWidth: 8 });
assert.ok(ssrWrappedHtml.includes('wrap-width="8"'), "SSR HTML exposes wrap-width");
assert.ok(ssrWrappedHtml.includes('wrap-align="center"'), "SSR HTML exposes default wrap-align");
await assert.rejects(
  () => ssr.renderFormulaHtml("x", { wrapWidth: 0 }),
  (error) => error.name === "MathwrightError" && error.code === "invalid_argument",
  "SSR rejects non-positive wrapWidth",
);
await assert.rejects(
  () => ssr.renderFormulaHtml("x+y", { wrapWidth: 8 }),
  (error) => error.name === "MathwrightError" && error.code === "invalid_argument",
  "SSR rejects wrapWidth without display",
);
await assert.rejects(
  () => ssr.renderFormulaHtml("x", { wrapAlign: "left" }),
  (error) => error.name === "MathwrightError" && error.code === "invalid_argument",
  "SSR rejects wrapAlign without wrapWidth",
);
await assert.rejects(
  () => ssr.renderFormulaHtml("x", { fit: "bogus" }),
  (error) => error.name === "MathwrightError" && error.code === "invalid_argument",
  "SSR rejects unknown fit modes",
);
const ssrSelectableSvg = await ssr.renderFormulaSvg("x", { selectable: true });
assert.ok(ssrSelectableSvg.svg.startsWith("<svg "), "renderFormulaSvg ignores selectable for SVG output");
const ssrRepeat = await ssr.renderFormulaSvg("\\frac{a+b}{c}");
assert.equal(ssrBasic.svg, ssrRepeat.svg, "SSR SVG is deterministic");
assert.equal(ssrBasic.mathml, ssrRepeat.mathml, "SSR MathML is deterministic");
assert.equal(ssrBasic.tex, ssrRepeat.tex, "SSR TeX is deterministic");
const ssrColor = await ssr.renderFormulaSvg("x", { color: "crimson", ariaLabel: "A & <B>" });
assert.ok(ssrColor.svg.includes("#dc143c"), "SSR resolves named CSS color");
assert.ok(ssrColor.svg.includes('aria-label="A &amp; &lt;B&gt;"'), "SSR escapes SVG aria-label");
await assert.rejects(
  () => ssr.renderFormulaSvg("x", { color: "rgba(255, 0, 0, 0.5)" }),
  (error) => error.code === "invalid_argument",
  "SSR rejects alpha colors",
);
await assert.rejects(
  () => ssr.renderFormulaSvg("x", { color: "transparent" }),
  (error) => error.code === "invalid_argument" && error.message.includes("opaque"),
  "transparent color rejects as alpha zero",
);
const ssrMacro = await ssr.renderFormulaSvg("\\R^n", { preamble: preambleMacro });
assert.ok(ssrMacro.svg.includes("<svg "), "SSR applies request-scoped preamble");
await assert.rejects(
  () => ssr.renderFormulaSvg("\\R^n"),
  (error) => error.name === "MathwrightError" && typeof error.code === "string",
  "SSR without preamble reports macro error",
);
await assert.rejects(
  () => ssr.renderFormulaSvg("frac(a, b)", { format: "typst-math", preamble: preambleMacro }),
  (error) => error.code === "invalid_argument",
  "SSR rejects preamble for non-TeX formats",
);
await assert.rejects(
  () => ssr.renderFormulaSvg("x", { preamble: "\\newcommand{\\a}{x}\\newcommand{\\a}{y}" }),
  (error) => error.name === "MathwrightError" && typeof error.code === "string",
  "SSR reports invalid preamble",
);
const ssrHtml = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { ariaLabel: "Fraction" });
const speechLabel = "the fraction with numerator a plus b and denominator c";
const ssrSpeechHtml = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { ariaLabel: speechLabel });
assert.ok(ssrSpeechHtml.includes(`aria-label="${speechLabel}"`), "SSR HTML accepts a speech/1 accessible label");
assert.ok(ssrHtml.startsWith("<mathwright-formula "), "SSR HTML has host element");
assert.ok(ssrHtml.includes('<template shadowrootmode="open"><svg '), "SSR HTML has declarative shadow root");
assert.ok(ssrHtml.includes('source="\\frac{a+b}{c}"'), "SSR HTML has source attribute");
assert.match(ssrHtml, /data-mathwright-ssr="1-[0-9a-f]{8}"/, "SSR HTML has hydration key");
assert.ok(ssrHtml.includes("</template>\\frac{a+b}{c}</mathwright-formula>"), "SSR HTML has text fallback");
const ssrXss = await ssr.renderFormulaHtml('<img src=x onerror="alert(1)">', { ariaLabel: '"><script>alert(1)</script>' });
assert.ok(!ssrXss.includes("<script>"), "SSR HTML escapes aria label");
assert.ok(!ssrXss.includes("<img "), "SSR HTML escapes source");
assert.ok(ssrXss.includes("&lt;img src=x onerror=&quot;alert(1)&quot;&gt;"), "SSR HTML keeps escaped source text");
await assert.rejects(
  () => ssr.renderFormulaHtml("x", { fontUrl: "/fonts/custom.otf" }),
  (error) => error.code === "invalid_argument",
  "SSR HTML requires font bytes with fontUrl",
);
const fontBytes = new Uint8Array(readFileSync(join(fontsRoot, "latinmodern-math.otf")));
const stixFontBytes = new Uint8Array(readFileSync(join(fontsRoot, "STIXTwoMath-Regular.otf")));
const ssrFontSvg = await ssr.renderFormulaSvg("x^2", { font: fontBytes });
assert.ok(ssrFontSvg.svg.startsWith("<svg "), "SSR accepts custom font bytes");
await assert.rejects(
  () => ssr.renderFormulaHtml("x^2", { font: fontBytes }),
  (error) => error.code === "invalid_argument",
  "SSR HTML requires fontUrl with font bytes",
);
const ssrFontHtml = await ssr.renderFormulaHtml("x^2", { font: fontBytes, fontUrl: "/fonts/custom.otf" });
assert.ok(ssrFontHtml.includes('font-url="/fonts/custom.otf"'), "SSR HTML emits font-url for client hydration");
const ssrStixHtml = await ssr.renderFormulaHtml("\\mathcal{ABC}", {
  font: stixFontBytes,
  fontUrl: "/fonts/STIXTwoMath-Regular.otf",
});
assert.ok(ssrStixHtml.includes('font-url="/fonts/STIXTwoMath-Regular.otf"'), "SSR HTML keeps custom font URL");
const ssrTextFonts = [
  { url: "/fonts/STIXTwoMath-Regular.otf", bytes: stixFontBytes },
];
const ssrTextSvg = await ssr.renderFormulaSvg("\\text{Привет}", { textFonts: ssrTextFonts });
assert.ok(ssrTextSvg.svg.startsWith("<svg "), "SSR renders text with a separate text font");
assert.equal(
  ssrTextSvg.warnings.filter((warning) => warning.code === "text_missing_glyph").length,
  0,
  "SSR text font covers Cyrillic text",
);
const ssrTextHtml = await ssr.renderFormulaHtml("\\text{Привет}", { textFonts: ssrTextFonts });
assert.ok(
  ssrTextHtml.includes('text-font-url="/fonts/STIXTwoMath-Regular.otf"'),
  "SSR HTML emits text-font-url for client hydration",
);
const ssrTextHtmlEmpty = await ssr.renderFormulaHtml("x", { textFonts: [] });
const ssrTextHtmlDefault = await ssr.renderFormulaHtml("x");
assert.equal(ssrTextHtmlEmpty, ssrTextHtmlDefault, "empty textFonts preserve the existing SSR markup and key");
await assert.rejects(
  () => ssr.renderFormulaSvg("x", { textFonts: [{ url: "/a.otf", bytes: new Uint8Array() }] }),
  (error) => error.name === "MathwrightError",
  "SSR rejects invalid text font bytes",
);
await assert.rejects(
  () => ssr.renderFormulaSvg("x", { textFonts: [{ url: "", bytes: stixFontBytes }] }),
  (error) => error.code === "invalid_argument",
  "SSR rejects empty text font URL",
);
await assert.rejects(
  () =>
    ssr.renderFormulaSvg("x", {
      textFonts: [
        { url: "/a.otf", bytes: stixFontBytes },
        { url: "/a.otf", bytes: stixFontBytes },
      ],
    }),
  (error) => error.code === "invalid_argument",
  "SSR rejects duplicate text font URLs",
);
const ssrTypst = await ssr.renderFormulaSvg("frac(a, b)", { format: "typst-math", display: true });
assert.ok(ssrTypst.svg.startsWith("<svg "), "SSR renders Typst math");
assert.ok(ssrTypst.mathml.includes("<math"), "SSR returns MathML for Typst math");
assert.ok(Array.isArray(ssrTypst.warnings), "SSR returns warnings for Typst math");
const ssrMathmlInput = await ssr.renderFormulaSvg("<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>", { format: "mathml" });
assert.ok(ssrMathmlInput.svg.startsWith("<svg "), "SSR renders MathML input");
assert.ok(ssrMathmlInput.mathml.includes("<math"), "SSR returns MathML for MathML input");
assert.equal(ssrMathmlInput.tex, "\\frac{a}{b}", "SSR returns canonical TeX for MathML input");
const ssrColorHtml = await ssr.renderFormulaHtml("\\sqrt{x}", { color: "crimson" });
assert.ok(ssrColorHtml.includes('color="#dc143c"'), "SSR HTML normalizes named colors");
assert.ok(ssrColorHtml.includes("data-mathwright-ssr=\"1-"), "SSR HTML color markup has hydration key");
const ssrHsl = await ssr.renderFormulaSvg("x", { color: "hsl(100grad 50% 50%)" });
assert.ok(ssrHsl.svg.includes("#80bf40"), "SSR accepts hsl grad hue");
const ssrRgb = await ssr.renderFormulaSvg("x", { color: "rgb(100% 0% 0%)" });
assert.ok(ssrRgb.svg.includes("#ff0000"), "SSR accepts space-separated rgb percentage");
const ssrFontUrlXss = await ssr.renderFormulaHtml("x", { font: fontBytes, fontUrl: '/f.otf"><script>alert(1)</script>' });
assert.ok(!ssrFontUrlXss.includes("<script>"), "SSR HTML escapes font-url");
assert.ok(ssrFontUrlXss.includes('font-url="/f.otf&quot;&gt;&lt;script&gt;alert(1)&lt;/script&gt;"'), "SSR HTML escapes font-url quotes and brackets");
const normalizedErrorFields = ["name", "status", "kind", "code", "stage", "message", "offset", "span", "byte_span", "line", "column", "format", "path", "details"];
for (const [label, fn] of [
  ["invalid options", () => ssr.renderFormulaSvg("x", null)],
  ["invalid color", () => ssr.renderFormulaSvg("x", { color: "lab(1 2 3)" })],
  ["invalid font", () => ssr.renderFormulaSvg("x", { font: "not-bytes" })],
  ["invalid input", () => ssr.renderFormulaSvg(123)],
]) {
  await assert.rejects(
    fn,
    (error) => {
      assert.equal(error.name, "MathwrightError", `${label} keeps error name`);
      for (const field of normalizedErrorFields) {
        assert.ok(Object.hasOwn(error, field), `${label} error exposes ${field}`);
      }
      assert.equal(error.offset, null, `${label} error exposes null offset`);
      assert.equal(error.details, null, `${label} error exposes null details`);
      return true;
    },
    `${label} error is normalized`,
  );
}
await assert.rejects(
  () => ssr.renderFormulaSvg("x", { preamble: oversizedPreamble }),
  (error) => error.code === "resource_limit" && error.details?.limit_name === "input_bytes",
  "SSR reports resource-limit preamble errors",
);
const ssrHtmlRepeat = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { ariaLabel: "Fraction" });
assert.equal(ssrHtml, ssrHtmlRepeat, "SSR HTML is deterministic");
ok("SSR helper");

const ssrHydrationMarkup = await ssr.renderFormulaHtml("\\R^n", { preamble: preambleMacro, ariaLabel: "Macro formula" });
dynamicRoutes.set(
  "/ssr.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR hydration</title><script type="module" src="/pkg/element.js"></script></head><body>${ssrHydrationMarkup}</body></html>`,
);
dynamicRoutes.set(
  "/ssr-nojs.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR static</title></head><body>${ssrHydrationMarkup}</body></html>`,
);
dynamicRoutes.set(
  "/ssr-events.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR events</title><script>window.__ssrEvents=[];for (const type of ["mathwright-render","mathwright-error"]) document.addEventListener(type, (event) => window.__ssrEvents.push(event.type));</script><script type="module" src="/pkg/element.js"></script></head><body>${ssrHydrationMarkup}</body></html>`,
);
const ssrDisplayMarkup = await ssr.renderFormulaHtml(
  "\\sum_{k=1}^{n}\\frac{k^2+2k+1}{(k+1)(k+2)} + \\int_a^b f(t)\\,dt",
  { display: true, ariaLabel: "Display formula" },
);
dynamicRoutes.set(
  "/ssr-display.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR display</title><script type="module" src="/pkg/element.js"></script></head><body style="width:120px">${ssrDisplayMarkup}</body></html>`,
);
const ssrSelectableMarkup = await ssr.renderFormulaHtml("\\frac{a+b}{c}", { selectable: true, ariaLabel: "Selectable formula" });
const ssrSourceSyncMarkup = (
  await ssr.renderFormulaHtml("x^2 + 1", { ariaLabel: "Source sync SSR formula" })
).replace("<mathwright-formula ", "<mathwright-formula source-sync ");
dynamicRoutes.set(
  "/ssr-source-sync.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR source sync</title><script type="module" src="/pkg/element.js"></script></head><body>${ssrSourceSyncMarkup}</body></html>`,
);
dynamicRoutes.set(
  "/ssr-selectable.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR selectable</title><script>window.__ssrEvents=[];for (const type of ["mathwright-render","mathwright-error"]) document.addEventListener(type, (event) => window.__ssrEvents.push(event.type));</script><script type="module" src="/pkg/element.js"></script></head><body>${ssrSelectableMarkup}</body></html>`,
);
const ssrSelectableStaticMarkup = await ssr.renderFormulaHtml("x^2 + 1 = 0", { selectable: true });
dynamicRoutes.set(
  "/ssr-selectable-static.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR selectable static</title></head><body>${ssrSelectableStaticMarkup}</body></html>`,
);
const ssrCopyMarkup =
  (await ssr.renderFormulaHtml("\\frac{a+b}{c}", { selectable: true, copy: "source" })) +
  (await ssr.renderFormulaHtml("\\frac{a+b}{c}", { selectable: true, copy: "unicodemath" }));
dynamicRoutes.set(
  "/ssr-copy.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR copy modes</title><script>window.__ssrEvents=[];for (const type of ["mathwright-render","mathwright-error"]) document.addEventListener(type, (event) => window.__ssrEvents.push(event.type));</script><script type="module" src="/pkg/element.js"></script></head><body>${ssrCopyMarkup}</body></html>`,
);
dynamicRoutes.set(
  "/ssr-color.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR color</title><script type="module" src="/pkg/element.js"></script></head><body>${ssrColorHtml}</body></html>`,
);
dynamicRoutes.set(
  "/ssr-font.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR custom font</title><script type="module" src="/pkg/element.js"></script></head><body>${ssrStixHtml}</body></html>`,
);
dynamicRoutes.set(
  "/ssr-text-font.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR text font</title><script type="module" src="/pkg/element.js"></script></head><body>${ssrTextHtml}</body></html>`,
);
const ssrMismatchMarkup = ssrHydrationMarkup.replace(/source="[^"]*"/, 'source="x^2"');
dynamicRoutes.set(
  "/ssr-mismatch.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR mismatch</title><script type="module" src="/pkg/element.js"></script></head><body>${ssrMismatchMarkup}</body></html>`,
);
const ssrClosedMarkup = ssrHydrationMarkup.replace('shadowrootmode="open"', 'shadowrootmode="closed"');
dynamicRoutes.set(
  "/ssr-closed.html",
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>SSR closed shadow root</title><script>window.__ssrErrors=[];document.addEventListener("mathwright-error", (event) => window.__ssrErrors.push({ code: event.detail.code, kind: event.detail.kind, message: event.detail.message }));</script><script type="module" src="/pkg/element.js"></script></head><body>${ssrClosedMarkup}</body></html>`,
);

const browser = await chromium.launch({ headless: true });
const errors = [];
const external = [];
const requests = [];

function watch(page) {
  page.on("pageerror", (error) => errors.push(`pageerror: ${error.message}`));
  page.on("console", (message) => {
    if (message.type() !== "error") return;
    const text = message.text();
    if (!/Failed to load resource: the server responded with a status of 404/.test(text)) {
      errors.push(`console: ${text}`);
    }
  });
  page.on("request", (request) => {
    const url = new URL(request.url());
    requests.push(url.pathname);
    if ((url.protocol === "http:" || url.protocol === "https:") && url.hostname !== "127.0.0.1") {
      external.push(request.url());
    }
  });
}

async function createElement(page, properties = {}) {
  return page.evaluate((props) => {
    const element = document.createElement("mathwright-formula");
    window.__events = [];
    element.addEventListener("mathwright-render", (event) => {
      window.__events.push({ type: "render", detail: event.detail });
    });
    element.addEventListener("mathwright-error", (event) => {
      window.__events.push({ type: "error", detail: event.detail });
    });
    for (const [key, value] of Object.entries(props)) {
      if (key === "text") element.textContent = value;
      else if (key === "display" || key === "color" || key === "aria-label") {
        if (value !== null) element.setAttribute(key === "aria-label" ? key : key, value === true ? "" : String(value));
      } else if (key === "fontUrl") element.setAttribute("font-url", value);
      else if (key === "textFontUrl") element.setAttribute("text-font-url", value);
      else element.setAttribute(key, String(value));
    }
    document.querySelector("#app").append(element);
    window.__element = element;
    return true;
  }, properties);
}

try {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  watch(page);
  await page.goto(`${origin}/fixture.html`, { waitUntil: "load" });
  await page.evaluate(() => {
    window.__bubbled = [];
    document.addEventListener("mathwright-render", (event) => {
      window.__bubbled.push({ type: event.type, bubbles: event.bubbles, composed: event.composed });
    });
  });
  await page.waitForFunction(() => Boolean(customElements.get("mathwright-formula")));

  await createElement(page, { source: "\\frac{a+b}{c}" });
  await page.waitForFunction(() => window.__element.shadowRoot?.querySelector("svg"));
  const basic = await page.evaluate(() => {
    const element = window.__element;
    const shadow = element.shadowRoot;
    const svg = shadow.querySelector("svg");
    return {
      children: shadow.children.length,
      tag: svg?.tagName.toLowerCase(),
      role: svg?.getAttribute("role"),
      ariaLabel: svg?.getAttribute("aria-label"),
      viewBox: svg?.getAttribute("viewBox"),
      width: svg?.getAttribute("width"),
      verticalAlign: svg?.style.verticalAlign ?? "",
      fillCurrentColor: svg?.innerHTML.includes("currentColor") ?? false,
      mathml: element.getMathML(),
      tex: element.getTeX(),
      events: window.__events.map((event) => ({ type: event.type, format: event.detail.format, display: event.detail.display, svgLength: event.detail.svg?.length, svg: event.detail.svg })),
      renderPromise: element.render() instanceof Promise,
    };
  });
  assert.equal(basic.children, 1, "shadow root has one wrapper-free SVG");
  assert.equal(basic.tag, "svg");
  assert.equal(basic.role, "img");
  assert.ok(basic.ariaLabel?.includes("\\frac{a+b}{c}"), "SVG has a source-derived aria-label");
  assert.ok(basic.viewBox?.startsWith("0 0 "), "SVG has a viewBox");
  assert.ok(basic.width?.endsWith("em"), "SVG width is expressed in em for inherited font-size scaling");
  assert.match(basic.verticalAlign, /^-[0-9.]+em$/, "inline SVG baseline is offset by the formula descent");
  assert.ok(basic.fillCurrentColor, "default SVG inherits currentColor");
  assert.ok(basic.mathml?.includes("<math"), "getMathML returns MathML after success");
  assert.equal(basic.tex, "\\frac{a + b}{c}", "getTeX returns canonical TeX after success");
  assert.equal(basic.events.length, 1);
  assert.equal(basic.events[0].type, "render");
  assert.equal(basic.events[0].format, "tex");
  assert.equal(basic.events[0].display, false);
  assert.ok(basic.events[0].svgLength > 0);
  assert.equal(basic.events[0].svg, ssrBasic.svg.replace(' data-mathwright-ssr="1"', ""), "client and SSR SVG match");
  assert.ok(basic.renderPromise, "render() returns a Promise");
  const measureState = await page.evaluate(async () => {
    const make = (source) => {
      const element = document.createElement("mathwright-formula");
      element.source = source;
      return element;
    };
    const early = make("\\frac{a+b}{c}");
    const earlyBefore = {
      shadowRoot: early.shadowRoot,
      children: early.shadowRoot?.children.length ?? null,
    };
    const value = await early.measure();
    const cached = await early.measure();
    const earlyAfter = {
      shadowRoot: early.shadowRoot,
      children: early.shadowRoot?.children.length ?? null,
    };
    const styled = make("\\frac{a+b}{c}");
    styled.setAttribute("color", "crimson");
    styled.setAttribute("aria-label", "Measure label");
    styled.setAttribute("selectable", "");
    const styledValue = await styled.measure();
    const display = make("\\frac{a+b}{c}");
    display.display = true;
    const displayValue = await display.measure();
    const preamble = make("\\R^n");
    preamble.setAttribute("preamble", "\\newcommand{\\R}{\\mathbb{R}}");
    const preambleValue = await preamble.measure();
    const invalid = make("\\frac{");
    let invalidError = null;
    try {
      await invalid.measure();
    } catch (error) {
      invalidError = { name: error.name, code: error.code, kind: error.kind, stage: error.stage };
    }
    const streaming = make("\\frac{a+b}{c}");
    streaming.streaming = true;
    const streamingValue = await streaming.measure();
    const invalidStreaming = make("\\frac{");
    invalidStreaming.streaming = true;
    let streamingError = null;
    try {
      await invalidStreaming.measure();
    } catch (error) {
      streamingError = { name: error.name, code: error.code, kind: error.kind };
    }
    const customFont = make("\\mathcal{ABC}");
    const customBase = await customFont.measure();
    customFont.setAttribute("font-url", "/fonts/STIXTwoMath-Regular.otf");
    const customFontValue = await customFont.measure();
    return {
      value,
      cached,
      earlyBefore,
      earlyAfter,
      styledValue,
      displayValue,
      preambleValue,
      invalidError,
      streamingValue,
      streamingError,
      customBase,
      customFontValue,
    };
  });
  assert.equal(measureState.earlyBefore.shadowRoot, null, "measure works before the first render");
  assert.equal(measureState.earlyAfter.shadowRoot, null, "measure does not create shadow DOM");
  const { layout_fingerprint: clientFingerprint, ...clientGeometry } = measureState.value;
  const { layout_fingerprint: ssrFingerprint, ...ssrGeometry } = ssrBasic.measurements;
  assert.deepEqual(clientGeometry, ssrGeometry, "element measure geometry matches SSR measurements");
  assert.match(clientFingerprint, /^layout\/\d+\/fonts\/[0-9a-f]{16}$/);
  assert.match(ssrFingerprint, /^layout\/\d+\/fonts\/[0-9a-f]{16}$/);
  assert.deepEqual(measureState.cached, measureState.value, "measure caches equal inputs");
  assert.deepEqual(measureState.styledValue, measureState.value, "color, aria-label and selectable do not change measurements");
  assert.notDeepEqual(measureState.displayValue, measureState.value, "display changes measurements");
  assert.ok(measureState.preambleValue.width > 0, "measure applies request-scoped preamble");
  assert.equal(measureState.invalidError?.name, "MathwrightError");
  assert.equal(measureState.invalidError?.kind, "parse");
  assert.deepEqual(measureState.streamingValue, measureState.value, "measure ignores streaming mode");
  assert.equal(measureState.streamingError?.kind, "parse", "invalid streaming source still rejects in measure");
  assert.notEqual(
    measureState.customFontValue.layout_fingerprint,
    measureState.customBase.layout_fingerprint,
    "changing font-url changes measurement fingerprint",
  );
  ok("measure API");
  const bubbled = await page.evaluate(() => window.__bubbled);
  assert.ok(bubbled.some((event) => event.type === "mathwright-render" && event.bubbles && event.composed), "render event bubbles and crosses shadow boundary");
  await page.evaluate(() => window.__element.render());
  const preserved = await page.evaluate(async () => {
    const element = window.__element;
    element.id = "user-element-id";
    element.className = "user-element-class";
    element.setAttribute("data-user", "keep-me");
    element.source = "x^2";
    await element.render();
    return {
      id: element.id,
      className: element.className,
      dataUser: element.getAttribute("data-user"),
      tag: element.tagName.toLowerCase(),
    };
  });
  assert.equal(preserved.id, "user-element-id");
  assert.equal(preserved.className, "user-element-class");
  assert.equal(preserved.dataUser, "keep-me");
  assert.equal(preserved.tag, "mathwright-formula");
  assert.equal(bubbled.some((event) => event.type === "mathwright-render" && event.bubbles && event.composed), true, "render event bubbles and crosses shadow boundary");
  ok("basic render and Promise");

  const sourceSyncSetup = await page.evaluate(async () => {
    const element = document.createElement("mathwright-formula");
    element.id = "source-sync-element";
    element.source = "\\frac{a}{b}^2 + \\sqrt{x}";
    element.sourceSync = true;
    window.__sourceEvents = [];
    for (const type of ["mathwright-source-hover", "mathwright-source-pick"]) {
      element.addEventListener(type, (event) => {
        window.__sourceEvents.push({
          type,
          detail: event.detail
            ? {
                block_id: event.detail.block_id,
                role: event.detail.role,
                span: { ...event.detail.span },
                bounds: { ...event.detail.bounds },
              }
            : null,
        });
      });
    }
    const rendered = new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("source-sync render timed out")), 5000);
      element.addEventListener("mathwright-render", () => {
        clearTimeout(timer);
        resolve();
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(event.detail.message));
      }, { once: true });
    });
    document.querySelector("#app").append(element);
    await rendered;
    const shadow = element.shadowRoot;
    const svg = shadow.querySelector("svg");
    const overlay = svg.querySelector("g.mw-source-overlay");
    const regions = element.getSourceRegions();
    const aStart = element.source.lastIndexOf("a");
    const aRegions = regions.filter(
      (region) => region.span.start === aStart && region.span.end === aStart + 1,
    );
    const aRegion = aRegions.find((region) => region.role === "atom");
    const metrics = await element.measure();
    const x = ((aRegion.bounds.left + aRegion.bounds.right) / 2) * 16;
    const y = (metrics.ascent - (aRegion.bounds.top + aRegion.bounds.bottom) / 2) * 16;
    const point = svg.createSVGPoint();
    point.x = x;
    point.y = y;
    const client = point.matrixTransform(svg.getScreenCTM());
    return {
      aStart,
      aSpan: aRegion.span,
      aRegions: aRegions.map((region) => region.role),
      regionCount: regions.length,
      boundsFinite: regions.every(
        (region) =>
          Number.isFinite(region.bounds.left) &&
          Number.isFinite(region.bounds.right) &&
          Number.isFinite(region.bounds.bottom) &&
          Number.isFinite(region.bounds.top) &&
          region.bounds.left <= region.bounds.right &&
          region.bounds.bottom <= region.bounds.top,
      ),
      hasOverlay: Boolean(overlay),
      overlayAria: overlay?.getAttribute("aria-hidden") ?? null,
      overlayPointerEvents: overlay?.getAttribute("pointer-events") ?? null,
      hasHoverPath: Boolean(overlay?.querySelector(".mw-source-hover")),
      hasHighlightPath: Boolean(overlay?.querySelector(".mw-source-highlight")),
      svgTabindex: svg.getAttribute("tabindex"),
      shadowChildren: shadow.children.length,
      clientX: client.x,
      clientY: client.y,
    };
  });
  assert.equal(sourceSyncSetup.aSpan.start, sourceSyncSetup.aStart);
  assert.equal(sourceSyncSetup.aSpan.end, sourceSyncSetup.aStart + 1);
  assert.deepEqual(sourceSyncSetup.aRegions.sort(), ["atom", "row"], "source-sync keeps nested row and atom regions");
  assert.ok(sourceSyncSetup.regionCount >= 6, "source-sync exposes formula regions");
  assert.equal(sourceSyncSetup.boundsFinite, true, "source-sync bounds are finite and ordered");
  assert.equal(sourceSyncSetup.hasOverlay, true, "source-sync adds an overlay group");
  assert.equal(sourceSyncSetup.overlayAria, "true", "source-sync overlay is hidden from accessibility");
  assert.equal(sourceSyncSetup.overlayPointerEvents, "none", "source-sync overlay does not intercept pointer events");
  assert.equal(sourceSyncSetup.hasHoverPath, true);
  assert.equal(sourceSyncSetup.hasHighlightPath, true);
  assert.equal(sourceSyncSetup.svgTabindex, "0", "source-sync SVG is keyboard focusable");
  assert.equal(sourceSyncSetup.shadowChildren, 1, "source-sync keeps one SVG child");

  await page.mouse.move(sourceSyncSetup.clientX, sourceSyncSetup.clientY);
  await page.waitForFunction(() => window.__sourceEvents.some((event) => event.type === "mathwright-source-hover"));
  const sourceSyncHover = await page.evaluate(() => ({
    events: window.__sourceEvents.filter((event) => event.type === "mathwright-source-hover"),
    path: document.querySelector("#source-sync-element").shadowRoot.querySelector(".mw-source-hover")?.getAttribute("d") ?? "",
  }));
  const hoverDetail = sourceSyncHover.events.at(-1)?.detail;
  assert.equal(hoverDetail?.span.start, sourceSyncSetup.aSpan.start, "hover reports the source start of the picked atom");
  assert.equal(hoverDetail?.span.end, sourceSyncSetup.aSpan.end, "hover reports the source end of the picked atom");
  assert.ok(sourceSyncHover.path.length > 0, "hover draws a source region path");

  await page.mouse.click(sourceSyncSetup.clientX, sourceSyncSetup.clientY);
  const sourceSyncPick = await page.evaluate(() =>
    window.__sourceEvents.filter((event) => event.type === "mathwright-source-pick"),
  );
  assert.equal(sourceSyncPick.length, 1, "click emits one source pick");
  assert.equal(sourceSyncPick[0].detail.span.start, sourceSyncSetup.aSpan.start);
  assert.equal(sourceSyncPick[0].detail.span.end, sourceSyncSetup.aSpan.end);

  const highlightState = await page.evaluate(() => {
    const element = document.querySelector("#source-sync-element");
    const highlight = element.shadowRoot.querySelector(".mw-source-highlight");
    element.highlightSource({ start: 0, end: 0 });
    const empty = highlight.getAttribute("d") ?? "";
    element.highlightSource({ start: 0, end: element.source.length });
    const full = highlight.getAttribute("d") ?? "";
    element.highlightSource(null);
    const cleared = highlight.getAttribute("d") ?? "";
    let invalid = null;
    try {
      element.highlightSource({ start: 3, end: 2 });
    } catch (error) {
      invalid = { name: error.name, code: error.code };
    }
    return { empty, full, cleared, invalid };
  });
  assert.equal(highlightState.empty, "");
  assert.ok(highlightState.full.length > 0, "highlightSource draws matching regions");
  assert.equal(highlightState.cleared, "", "highlightSource(null) clears the highlight");
  assert.equal(highlightState.invalid?.name, "MathwrightError");
  assert.equal(highlightState.invalid?.code, "invalid_argument");

  const beforeKeyboard = await page.evaluate(() => {
    window.__sourceEvents = [];
    const svg = document.querySelector("#source-sync-element").shadowRoot.querySelector("svg");
    svg.focus();
    return document.activeElement?.id === "source-sync-element";
  });
  assert.equal(beforeKeyboard, true, "source-sync SVG can receive keyboard focus");
  await page.keyboard.press("ArrowRight");
  const keyboardHover = await page.evaluate(() => window.__sourceEvents.filter((event) => event.type === "mathwright-source-hover"));
  assert.equal(keyboardHover.length, 1, "ArrowRight picks a source region");
  assert.ok(keyboardHover[0].detail?.span.end > keyboardHover[0].detail?.span.start);
  await page.keyboard.press("Enter");
  const keyboardPick = await page.evaluate(() => window.__sourceEvents.filter((event) => event.type === "mathwright-source-pick"));
  assert.equal(keyboardPick.length, 1, "Enter emits a source pick for the keyboard region");
  await page.keyboard.press("Escape");
  const keyboardCleared = await page.evaluate(() => window.__sourceEvents.filter((event) => event.type === "mathwright-source-hover"));
  assert.equal(keyboardCleared.at(-1)?.detail, null, "Escape clears keyboard hover");
  await page.evaluate(() => document.querySelector("#source-sync-element")?.remove());
  ok("source-sync regions, pointer, highlight and keyboard");

  const sourceSyncStreaming = await page.evaluate(async () => {
    const element = document.createElement("mathwright-formula");
    element.source = "\\frac{a}{b}";
    element.sourceSync = true;
    element.streaming = true;
    document.querySelector("#app").append(element);
    await element.render();
    const during = {
      regions: element.getSourceRegions().length,
      overlay: Boolean(element.shadowRoot.querySelector(".mw-source-overlay")),
    };
    await element.finishStreaming();
    const after = {
      regions: element.getSourceRegions().length,
      overlay: Boolean(element.shadowRoot.querySelector(".mw-source-overlay")),
    };
    element.remove();
    return { during, after };
  });
  assert.equal(sourceSyncStreaming.during.regions, 0, "streaming source-sync exposes no regions");
  assert.equal(sourceSyncStreaming.during.overlay, false, "streaming source-sync omits the overlay");
  assert.ok(sourceSyncStreaming.after.regions > 0, "finishStreaming restores source regions");
  assert.equal(sourceSyncStreaming.after.overlay, true, "finishStreaming restores the source overlay");
  ok("source-sync streaming boundaries");

  const inactiveSourceSync = await page.evaluate(async () => {
    const element = document.createElement("mathwright-formula");
    element.source = "x";
    document.querySelector("#app").append(element);
    await element.render();
    element.highlightSource({ start: 0, end: 1 });
    let invalid = null;
    try {
      element.highlightSource({ start: 2, end: 1 });
    } catch (error) {
      invalid = { name: error.name, code: error.code };
    }
    const state = {
      regions: element.getSourceRegions().length,
      overlay: Boolean(element.shadowRoot.querySelector(".mw-source-overlay")),
      invalid,
    };
    element.remove();
    return state;
  });
  assert.equal(inactiveSourceSync.regions, 0);
  assert.equal(inactiveSourceSync.overlay, false, "highlightSource without source-sync creates no overlay");
  assert.equal(inactiveSourceSync.invalid?.name, "MathwrightError");
  assert.equal(inactiveSourceSync.invalid?.code, "invalid_argument");
  ok("source-sync inactive highlight is a no-op");

  const styledParityInput = "\\sum_{k=1}^{n} k";
  const styledSsr = await ssr.renderFormulaSvg(styledParityInput, {
    color: "crimson",
    display: true,
    ariaLabel: "Styled parity",
  });
  const styledClientSvg = await page.evaluate(async (input) => {
    const element = document.createElement("mathwright-formula");
    element.source = input;
    element.display = true;
    element.color = "crimson";
    element.setAttribute("aria-label", "Styled parity");
    const detail = await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("styled parity render timed out")), 5000);
      element.addEventListener("mathwright-render", (event) => {
        clearTimeout(timer);
        resolve(event.detail);
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(event.detail.message));
      }, { once: true });
      document.querySelector("#app").append(element);
    });
    element.remove();
    return detail.svg;
  }, styledParityInput);
  assert.equal(styledClientSvg, styledSsr.svg.replace(' data-mathwright-ssr="1"', ""), "client and SSR SVG match with display, color and aria-label");
  ok("SSR and client SVG parity for styled options");

  await page.evaluate(() => {
    const element = window.__element;
    element.setAttribute("display", "");
    element.setAttribute("color", "crimson");
    element.setAttribute("aria-label", "Pythagorean identity in formal prose");
  });
  await page.waitForFunction(() => window.__events.some((event) => event.detail.display === true));
  const styled = await page.evaluate(() => {
    const element = window.__element;
    const svg = element.shadowRoot.querySelector("svg");
    return {
      displayEvents: window.__events.filter((event) => event.detail.display === true).length,
      ariaLabel: svg.getAttribute("aria-label"),
      hasCurrentColor: svg.innerHTML.includes("currentColor"),
      hasResolvedColor: svg.innerHTML.includes("#dc143c") || svg.innerHTML.includes("#DC143C"),
    };
  });
  assert.ok(styled.displayEvents > 0, "display change triggers a new render event");
  assert.equal(styled.ariaLabel, "Pythagorean identity in formal prose");
  assert.equal(styled.hasCurrentColor, false, "color attribute resolves the formula color");
  assert.ok(styled.hasResolvedColor, "CSS color is normalized to an SVG fill");
  ok("attributes, color and aria-label");

  const selectableState = await page.evaluate(async () => {
    const element = document.createElement("mathwright-formula");
    element.source = "x^2 + y^2 = r^2";
    element.display = true;
    element.selectable = true;
    const rendered = new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("selectable render timed out")), 5000);
      element.addEventListener("mathwright-render", () => {
        clearTimeout(timer);
        resolve();
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(event.detail.message));
      }, { once: true });
    });
    document.querySelector("#app").append(element);
    await rendered;
    const shadow = element.shadowRoot;
    const layer = shadow.querySelector(".mw-text-layer");
    const svg = shadow.querySelector("svg");
    const range = document.createRange();
    range.selectNodeContents(layer);
    const selection = window.getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    const selected = selection.toString();
    selection.removeAllRanges();
    const state = {
      children: shadow.children.length,
      tag: layer?.tagName.toLowerCase(),
      text: layer?.textContent ?? "",
      tex: element.getTeX(),
      ariaHidden: layer?.getAttribute("aria-hidden"),
      selected,
      position: getComputedStyle(element).position,
      pointerEvents: getComputedStyle(layer).pointerEvents,
      userSelect: getComputedStyle(layer).userSelect,
      layerWidth: layer.style.width,
      svgCount: shadow.querySelectorAll("svg").length,
    };
    element.selectable = false;
    await element.render();
    const removed = {
      children: shadow.children.length,
      layer: Boolean(shadow.querySelector(".mw-text-layer")),
    };
    element.source = "";
    element.selectable = true;
    await element.render();
    const empty = {
      layer: Boolean(shadow.querySelector(".mw-text-layer")),
      text: shadow.querySelector(".mw-text-layer")?.textContent ?? null,
      children: shadow.children.length,
    };
    element.remove();
    return { state, removed, empty };
  });
  assert.equal(selectableState.state.children, 2, "selectable adds one text layer beside SVG");
  assert.equal(selectableState.state.tag, "span");
  assert.equal(selectableState.state.ariaHidden, "true");
  assert.equal(selectableState.state.svgCount, 1);
  assert.ok(selectableState.state.text.length > 0);
  assert.equal(selectableState.state.text, selectableState.state.tex, "selectable layer carries canonical TeX");
  assert.ok(selectableState.state.selected.length > 0, "selectable layer participates in browser selection");
  assert.equal(selectableState.state.position, "relative");
  assert.equal(selectableState.state.pointerEvents, "auto");
  assert.equal(selectableState.state.userSelect, "text");
  assert.ok(selectableState.state.layerWidth.endsWith("em"), "display selectable layer matches natural width");
  assert.equal(selectableState.removed.children, 1, "removing selectable restores one SVG child");
  assert.equal(selectableState.removed.layer, false);
  assert.equal(selectableState.empty.layer, true, "empty formula keeps a selectable layer");
  assert.equal(selectableState.empty.text, "");
  assert.equal(selectableState.empty.children, 2);
  ok("selectable text layer");

  const selectableStreaming = await page.evaluate(async () => {
    const element = document.createElement("mathwright-formula");
    element.source = "\\frac{a}{b}";
    element.streaming = true;
    element.selectable = true;
    document.querySelector("#app").append(element);
    await element.render();
    const during = {
      tex: element.getTeX(),
      hasLayer: Boolean(element.shadowRoot.querySelector(".mw-text-layer")),
      children: element.shadowRoot.children.length,
    };
    await element.finishStreaming();
    const after = {
      tex: element.getTeX(),
      hasLayer: Boolean(element.shadowRoot.querySelector(".mw-text-layer")),
      text: element.shadowRoot.querySelector(".mw-text-layer")?.textContent ?? "",
      children: element.shadowRoot.children.length,
    };
    element.remove();
    return { during, after };
  });
  assert.equal(selectableStreaming.during.tex, null);
  assert.equal(selectableStreaming.during.hasLayer, false, "streaming render omits selectable layer while TeX is unavailable");
  assert.equal(selectableStreaming.during.children, 1);
  assert.ok(selectableStreaming.after.tex?.includes("\\frac"));
  assert.equal(selectableStreaming.after.hasLayer, true, "finished streaming adds selectable layer");
  assert.equal(selectableStreaming.after.text, selectableStreaming.after.tex);
  assert.equal(selectableStreaming.after.children, 2);
  ok("selectable layer follows strict render boundaries");

  const copyState = await page.evaluate(async () => {
    const waitRender = (element) =>
      new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error("copy render timed out")), 5000);
        element.addEventListener("mathwright-render", () => {
          clearTimeout(timer);
          resolve();
        }, { once: true });
        element.addEventListener("mathwright-error", (event) => {
          clearTimeout(timer);
          reject(new Error(event.detail.message));
        }, { once: true });
      });
    const element = document.createElement("mathwright-formula");
    element.source = "\\frac{a+b}{c}";
    element.selectable = true;
    element.copy = "source";
    const sourceRender = waitRender(element);
    document.querySelector("#app").append(element);
    await sourceRender;
    const source = {
      copyProperty: element.copy,
      copyAttribute: element.getAttribute("copy"),
      layer: element.shadowRoot.querySelector(".mw-text-layer")?.textContent ?? "",
      layerWidth: element.shadowRoot.querySelector(".mw-text-layer")?.style.width ?? "",
      tex: element.getTeX(),
    };
    element.copy = "unicodemath";
    const unicodeRender = waitRender(element);
    await unicodeRender;
    const unicode = {
      copyProperty: element.copy,
      layer: element.shadowRoot.querySelector(".mw-text-layer")?.textContent ?? "",
      tex: element.getTeX(),
    };
    element.copy = "bogus";
    let invalid = null;
    try {
      await element.render();
    } catch (error) {
      invalid = { name: error.name, code: error.code, kind: error.kind };
    }
    const invalidState = {
      error: invalid,
      dataError: element.getAttribute("data-error"),
    };
    element.remove();

    const booleanSelectable = document.createElement("mathwright-formula");
    booleanSelectable.source = "\\frac{a+b}{c}";
    booleanSelectable.setAttribute("selectable", "source");
    const booleanRender = waitRender(booleanSelectable);
    document.querySelector("#app").append(booleanSelectable);
    await booleanRender;
    const booleanValue = booleanSelectable.shadowRoot.querySelector(".mw-text-layer")?.textContent ?? "";
    booleanSelectable.remove();

    const noSelectable = document.createElement("mathwright-formula");
    noSelectable.source = "x^2";
    noSelectable.copy = "source";
    const noSelectRender = waitRender(noSelectable);
    document.querySelector("#app").append(noSelectable);
    await noSelectRender;
    const noSelectState = {
      copy: noSelectable.copy,
      layer: Boolean(noSelectable.shadowRoot.querySelector(".mw-text-layer")),
      children: noSelectable.shadowRoot.children.length,
    };
    noSelectable.remove();
    return { source, unicode, invalidState, booleanValue, noSelectState };
  });
  assert.equal(copyState.source.copyProperty, "source");
  assert.equal(copyState.source.copyAttribute, "source");
  assert.equal(copyState.source.layer, "\\frac{a+b}{c}", "source copy keeps exact input");
  assert.equal(copyState.source.layerWidth, "", "inline selectable layer uses host width");
  assert.equal(copyState.source.tex, "\\frac{a + b}{c}");
  assert.equal(copyState.unicode.copyProperty, "unicodemath");
  assert.equal(copyState.unicode.layer, "{a + b}/{c}", "unicodemath copy uses canonical text export");
  assert.equal(copyState.unicode.tex, "\\frac{a + b}{c}");
  assert.equal(copyState.invalidState.error?.name, "MathwrightError");
  assert.equal(copyState.invalidState.error?.kind, "invalid_argument");
  assert.equal(copyState.invalidState.dataError, "invalid_argument");
  assert.equal(copyState.booleanValue, "\\frac{a + b}{c}", "selectable remains boolean when its value is not tex");
  assert.equal(copyState.noSelectState.copy, "source");
  assert.equal(copyState.noSelectState.layer, false, "copy without selectable does not create a layer");
  assert.equal(copyState.noSelectState.children, 1, "copy without selectable leaves one SVG child");
  ok("copy modes for selectable layer");

  const propertyResult = await page.evaluate(async () => {
    const element = window.__element;
    window.__events = [];
    element.color = null;
    element.format = "typst-math";
    element.source = "frac(a, b)";
    element.display = false;
    await element.render();
    const svg = element.shadowRoot.querySelector("svg");
    return {
      attrs: {
        source: element.getAttribute("source"),
        format: element.getAttribute("format"),
        display: element.hasAttribute("display"),
        color: element.getAttribute("color"),
      },
      props: {
        source: element.source,
        format: element.format,
        display: element.display,
        color: element.color,
      },
      mathml: element.getMathML(),
      tex: element.getTeX(),
      hasCurrentColor: svg.innerHTML.includes("currentColor"),
    };
  });
  assert.equal(propertyResult.attrs.source, "frac(a, b)");
  assert.equal(propertyResult.attrs.format, "typst-math");
  assert.equal(propertyResult.attrs.display, false);
  assert.equal(propertyResult.attrs.color, null);
  assert.equal(propertyResult.props.source, "frac(a, b)");
  assert.equal(propertyResult.props.format, "typst-math");
  assert.equal(propertyResult.props.display, false);
  assert.equal(propertyResult.props.color, null);
  assert.ok(propertyResult.mathml?.includes("<math"));
  assert.ok(propertyResult.tex?.includes("\\frac"), "getTeX returns canonical TeX for Typst input");
  assert.equal(propertyResult.hasCurrentColor, true);
  ok("property reflection and Typst format");

  const propertyClearing = await page.evaluate(() => {
    const element = document.createElement("mathwright-formula");
    element.source = "x";
    element.preamble = "\\newcommand{\\R}{\\mathbb{R}}";
    element.fontUrl = "/fonts/STIXTwoMath-Regular.otf";
    element.textFontUrl = "/fonts/STIXTwoMath-Regular.otf";
    element.color = "teal";
    element.display = true;
    const withValues = {
      source: element.source,
      preamble: element.preamble,
      fontUrl: element.fontUrl,
      textFontUrl: element.textFontUrl,
      color: element.color,
      display: element.display,
    };
    element.source = null;
    element.format = null;
    element.preamble = null;
    element.fontUrl = null;
    element.textFontUrl = null;
    element.color = null;
    element.display = false;
    return {
      withValues,
      cleared: {
        source: element.getAttribute("source"),
        format: element.getAttribute("format"),
        formatValue: element.format,
        preamble: element.getAttribute("preamble"),
        fontUrl: element.getAttribute("font-url"),
        textFontUrl: element.getAttribute("text-font-url"),
        color: element.getAttribute("color"),
        display: element.hasAttribute("display"),
      },
    };
  });
  assert.deepEqual(propertyClearing.withValues, {
    source: "x",
    preamble: "\\newcommand{\\R}{\\mathbb{R}}",
    fontUrl: "/fonts/STIXTwoMath-Regular.otf",
    textFontUrl: "/fonts/STIXTwoMath-Regular.otf",
    color: "teal",
    display: true,
  });
  assert.deepEqual(propertyClearing.cleared, {
    source: null,
    format: null,
    formatValue: "tex",
    preamble: null,
    fontUrl: null,
    textFontUrl: null,
    color: null,
    display: false,
  });
  ok("property reflection for preamble, fontUrl, textFontUrl and clearing");

  await page.evaluate(() => {
    const element = window.__element;
    window.__events = [];
    element.format = "tex";
    element.source = "\\frac{1}{2}";
    element.source = "\\frac{2}{3}";
    element.source = "\\frac{3}{4}";
  });
  await page.waitForFunction(() => {
    const title = window.__element.shadowRoot?.querySelector("svg title")?.textContent;
    return title?.includes("\\frac{3}{4}");
  });
  await page.waitForTimeout(50);
  const coalesced = await page.evaluate(() => {
    const element = window.__element;
    const svg = element.shadowRoot.querySelector("svg");
    return {
      source: element.source,
      events: window.__events.length,
      title: svg.querySelector("title")?.textContent ?? "",
    };
  });
  assert.equal(coalesced.source, "\\frac{3}{4}");
  assert.ok(coalesced.events <= 1, `rapid attribute updates should coalesce, got ${coalesced.events} events`);
  assert.ok(coalesced.title.includes("\\frac{3}{4}"), "stale renders do not overwrite the latest source");
  ok("coalesced attribute updates");

  const streamingState = await page.evaluate(async () => {
    const app = document.querySelector("#app");
    const events = [];
    const element = document.createElement("mathwright-formula");
    element.streaming = true;
    element.display = true;
    element.wrapWidth = 4;
    element.wrapAlign = "left";
    element.color = "crimson";
    element.preamble = "\\newcommand{\\R}{\\mathbb{R}}";
    element.setAttribute("aria-label", "Streamed formula");
    element.addEventListener("mathwright-render", (event) => {
      events.push({
        type: "render",
        format: event.detail.format,
        display: event.detail.display,
        complete: event.detail.complete,
        streaming: event.detail.streaming,
        incomplete: event.detail.incomplete.map((part) => part.code),
      });
    });
    element.addEventListener("mathwright-error", (event) => {
      events.push({ type: "error", code: event.detail.code, message: event.detail.message });
    });
    app.append(element);
    const steps = [];
    for (const chunk of ["\\R", " + \\f", "rac{a+b", "}{c}"]) {
      element.appendSource(chunk);
      await element.render();
      const svg = element.shadowRoot.querySelector("svg");
      steps.push({
        source: element.source,
        hasSvg: Boolean(svg),
        dataError: element.getAttribute("data-error"),
        ariaLabel: svg?.getAttribute("aria-label") ?? null,
        hasColor: svg?.innerHTML.includes("#dc143c") ?? false,
        incomplete: element.getIncomplete().map((part) => part.code),
        mathml: element.getMathML(),
        tex: element.getTeX(),
      });
    }
    const strict = document.createElement("mathwright-formula");
    strict.display = true;
    strict.wrapWidth = 4;
    strict.wrapAlign = "left";
    strict.color = "crimson";
    strict.preamble = element.preamble;
    strict.setAttribute("aria-label", "Streamed formula");
    strict.source = element.source;
    const strictRendered = new Promise((resolve, reject) => {
      strict.addEventListener("mathwright-render", () => resolve(), { once: true });
      strict.addEventListener("mathwright-error", (event) => reject(new Error(event.detail.message)), { once: true });
    });
    app.append(strict);
    await strictRendered;
    const strictSvg = strict.shadowRoot.querySelector("svg")?.outerHTML ?? "";
    strict.remove();
    const streamingSvg = element.shadowRoot.querySelector("svg")?.outerHTML ?? "";
    const beforeFinish = {
      streaming: element.streaming,
      mathml: element.getMathML(),
      tex: element.getTeX(),
      incomplete: element.getIncomplete().map((part) => part.code),
      svg: streamingSvg,
      dataError: element.getAttribute("data-error"),
    };
    await element.finishStreaming();
    const afterFinish = {
      streaming: element.streaming,
      attr: element.getAttribute("streaming"),
      mathml: element.getMathML(),
      tex: element.getTeX(),
      incomplete: element.getIncomplete(),
      svg: element.shadowRoot.querySelector("svg")?.outerHTML ?? "",
      dataError: element.getAttribute("data-error"),
      events,
    };
    element.remove();
    return { steps, beforeFinish, afterFinish, strictSvg };
  });
  assert.equal(streamingState.steps.length, 4);
  assert.ok(streamingState.steps.every((step) => step.hasSvg && step.dataError === null), "streaming prefixes render SVG without error fallback");
  assert.ok(streamingState.steps.every((step) => step.ariaLabel === "Streamed formula" && step.hasColor), "streaming keeps aria-label and resolved color");
  assert.ok(streamingState.steps.every((step) => step.mathml === null && step.tex === null), "streaming keeps canonical getters empty");
  assert.deepEqual(streamingState.steps.map((step) => step.incomplete.some((code) => code === "incomplete_command")), [false, true, false, false]);
  assert.ok(streamingState.steps[1].incomplete.includes("incomplete_command"), "streaming recovers partial command");
  assert.ok(streamingState.steps[2].incomplete.includes("unclosed_group"), "streaming recovers unclosed group");
  assert.equal(streamingState.steps[3].incomplete.length, 0, "complete streaming prefix has no markers");
  assert.equal(streamingState.beforeFinish.streaming, true);
  assert.equal(streamingState.beforeFinish.mathml, null);
  assert.equal(streamingState.beforeFinish.tex, null);
  assert.deepEqual(streamingState.beforeFinish.incomplete, []);
  assert.equal(streamingState.beforeFinish.dataError, null);
  assert.equal(streamingState.beforeFinish.svg, streamingState.strictSvg, "complete streaming SVG matches strict SVG");
  assert.equal(streamingState.afterFinish.streaming, false);
  assert.equal(streamingState.afterFinish.attr, null);
  assert.equal(streamingState.afterFinish.dataError, null);
  assert.ok(streamingState.afterFinish.mathml?.includes("<math"));
  assert.ok(streamingState.afterFinish.tex?.includes("\\frac"), "finished streaming exposes canonical TeX");
  assert.deepEqual(streamingState.afterFinish.incomplete, []);
  assert.equal(streamingState.afterFinish.svg, streamingState.strictSvg, "finished streaming SVG matches strict SVG");
  assert.equal(streamingState.afterFinish.events.some((event) => event.type === "error"), false, "incomplete prefixes do not emit errors");
  assert.ok(streamingState.afterFinish.events.some((event) => event.type === "render" && event.streaming && !event.complete));
  assert.equal(streamingState.afterFinish.events.at(-1).streaming, false);
  assert.equal(streamingState.afterFinish.events.at(-1).complete, true);
  ok("streaming TeX lifecycle, preamble, color and final parity");

  const streamingEdgeState = await page.evaluate(async () => {
    const app = document.querySelector("#app");
    const typst = document.createElement("mathwright-formula");
    typst.streaming = true;
    typst.format = "typst-math";
    typst.source = "frac(a,";
    app.append(typst);
    await typst.render();
    const partial = {
      hasSvg: Boolean(typst.shadowRoot.querySelector("svg")),
      incomplete: typst.getIncomplete().map((part) => part.code),
      dataError: typst.getAttribute("data-error"),
    };
    typst.source = "frac(a, b)";
    await typst.render();
    const complete = { mathml: typst.getMathML(), tex: typst.getTeX(), streaming: typst.streaming };
    await typst.finishStreaming();
    const final = { tex: typst.getTeX(), mathml: typst.getMathML() };
    typst.remove();

    const broken = document.createElement("mathwright-formula");
    broken.streaming = true;
    broken.source = "\\foo";
    let errorCode = null;
    broken.addEventListener("mathwright-error", (event) => {
      errorCode = event.detail.code;
    });
    app.append(broken);
    let rejected = null;
    try {
      await broken.render();
    } catch (error) {
      rejected = error.code;
    }
    const errorState = { rejected, errorCode, dataError: broken.getAttribute("data-error") };
    broken.source = "x";
    await broken.render();
    const recovered = {
      dataError: broken.getAttribute("data-error"),
      hasSvg: Boolean(broken.shadowRoot.querySelector("svg")),
    };
    broken.remove();

    const unsupported = document.createElement("mathwright-formula");
    unsupported.streaming = true;
    unsupported.format = "mathml";
    unsupported.source = "<math><mi>x</mi></math>";
    let unsupportedCode = null;
    try {
      await unsupported.render();
    } catch (error) {
      unsupportedCode = error.code;
    }
    unsupported.remove();
    return { partial, complete, final, errorState, recovered, unsupportedCode };
  });
  assert.equal(streamingEdgeState.partial.hasSvg, true, "Typst streaming prefix renders SVG");
  assert.equal(streamingEdgeState.partial.dataError, null);
  assert.ok(streamingEdgeState.partial.incomplete.includes("unclosed_call"), "Typst streaming reports unclosed call");
  assert.equal(streamingEdgeState.complete.tex, null, "Typst streaming keeps canonical getter empty");
  assert.equal(streamingEdgeState.complete.streaming, true);
  assert.ok(streamingEdgeState.final.mathml?.includes("<math"));
  assert.ok(streamingEdgeState.final.tex?.includes("\\frac"), "Typst streaming final renders canonical TeX");
  assert.equal(streamingEdgeState.errorState.rejected, "unsupported");
  assert.equal(streamingEdgeState.errorState.errorCode, "unsupported");
  assert.equal(streamingEdgeState.errorState.dataError, "unsupported");
  assert.equal(streamingEdgeState.recovered.dataError, null, "streaming recovers after a genuine error");
  assert.equal(streamingEdgeState.recovered.hasSvg, true);
  assert.equal(streamingEdgeState.unsupportedCode, "partial_unsupported");
  ok("streaming Typst and genuine error boundaries");

  const detachedState = await page.evaluate(async () => {
    const element = document.createElement("mathwright-formula");
    element.source = "x^2";
    let events = 0;
    element.addEventListener("mathwright-render", () => {
      events += 1;
    });
    const app = document.querySelector("#app");
    app.append(element);
    element.remove();
    await new Promise((resolve) => setTimeout(resolve, 60));
    const afterDetach = events;
    const rendered = new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("reconnected render timed out")), 5000);
      element.addEventListener("mathwright-render", (event) => {
        clearTimeout(timer);
        resolve(event.detail);
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(event.detail.message));
      }, { once: true });
    });
    app.append(element);
    const detail = await rendered;
    return { afterDetach, afterReconnect: events, svg: detail.svg };
  });
  assert.equal(detachedState.afterDetach, 0, "disconnected element cancels pending render");
  assert.ok(detachedState.afterReconnect >= 1, "reconnected element renders again");
  assert.ok(detachedState.svg.startsWith("<svg "));
  await page.evaluate(() => document.querySelector("#app").lastElementChild?.remove());
  ok("disconnect cancels and reconnect renders");

  const scaling = await page.evaluate(async () => {
    const wrap = document.createElement("div");
    wrap.style.width = "120px";
    document.querySelector("#app").append(wrap);
    const element = document.createElement("mathwright-formula");
    element.source = "\\sum_{k=1}^{n}\\frac{k^2+2k+1}{(k+1)(k+2)} + \\int_a^b f(t)\\,dt";
    const rendered = new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("scaling render timed out")), 5000);
      element.addEventListener("mathwright-render", () => {
        clearTimeout(timer);
        resolve();
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(event.detail.message));
      }, { once: true });
    });
    wrap.append(element);
    await rendered;
    const svg = element.shadowRoot.querySelector("svg");
    const rect = svg.getBoundingClientRect();
    const viewBox = svg.viewBox.baseVal;
    return {
      width: rect.width,
      height: rect.height,
      ratio: rect.width / rect.height,
      viewBoxRatio: viewBox.width / viewBox.height,
      hostDisplay: getComputedStyle(element).display,
      svgMaxWidth: getComputedStyle(svg).maxWidth,
    };
  });
  assert.ok(scaling.width > 0 && scaling.width <= 121, `scaled SVG should fit 120px container, got ${scaling.width}`);
  assert.ok(Math.abs(scaling.ratio - scaling.viewBoxRatio) < 0.02, "SVG keeps its viewBox aspect ratio when constrained");
  assert.equal(scaling.hostDisplay, "inline-block", "host defaults to inline-block for CSS width control");
  assert.equal(scaling.svgMaxWidth, "100%");
  ok("baseline alignment and CSS scaling");

  const displayFit = await page.evaluate(async () => {
    const waitRender = (element) => new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("display fit render timed out")), 5000);
      element.addEventListener("mathwright-render", () => {
        clearTimeout(timer);
        resolve();
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(event.detail.message));
      }, { once: true });
    });
    const wrap = document.createElement("div");
    wrap.style.width = "120px";
    wrap.style.textAlign = "center";
    document.querySelector("#app").append(wrap);
    const element = document.createElement("mathwright-formula");
    element.source = "\\sum_{k=1}^{n}\\frac{k^2+2k+1}{(k+1)(k+2)} + \\int_a^b f(t)\\,dt";
    element.display = true;
    const first = waitRender(element);
    wrap.append(element);
    await first;
    const scrollSvg = element.shadowRoot.querySelector("svg");
    const scrollHost = element.getBoundingClientRect();
    const scroll = {
      fit: element.fit,
      attr: element.getAttribute("fit"),
      overflowX: getComputedStyle(element).overflowX,
      svgWidth: scrollSvg.getBoundingClientRect().width,
      svgLeft: scrollSvg.getBoundingClientRect().left - scrollHost.left,
      hostWidth: scrollHost.width,
      scrollWidth: element.scrollWidth,
      clientWidth: element.clientWidth,
    };
    element.fit = "scale";
    const second = waitRender(element);
    await second;
    const scaleSvg = element.shadowRoot.querySelector("svg");
    const scale = {
      fit: element.fit,
      attr: element.getAttribute("fit"),
      overflowX: getComputedStyle(element).overflowX,
      svgWidth: scaleSvg.getBoundingClientRect().width,
      svgMaxWidth: getComputedStyle(scaleSvg).maxWidth,
      hostWidth: element.getBoundingClientRect().width,
    };
    element.remove();
    wrap.remove();
    const invalid = document.createElement("mathwright-formula");
    invalid.source = "x^2";
    invalid.setAttribute("fit", "bogus");
    document.querySelector("#app").append(invalid);
    let invalidError = null;
    try {
      await invalid.render();
    } catch (error) {
      invalidError = { name: error.name, code: error.code, kind: error.kind };
    }
    const invalidState = { error: invalidError, dataError: invalid.getAttribute("data-error") };
    invalid.remove();
    return { scroll, scale, invalidState };
  });
  assert.equal(displayFit.scroll.fit, "scroll", "fit defaults to scroll in the property");
  assert.equal(displayFit.scroll.attr, null, "default fit is not serialized as an attribute");
  assert.equal(displayFit.scroll.overflowX, "auto", "display formula scrolls horizontally by default");
  assert.ok(displayFit.scroll.svgWidth > displayFit.scroll.hostWidth, "default display formula keeps its natural width");
  assert.ok(Math.abs(displayFit.scroll.svgLeft) < 1, "wide centered display formula starts at the scroll origin");
  assert.ok(displayFit.scroll.scrollWidth > displayFit.scroll.clientWidth, "default display host is horizontally scrollable");
  assert.equal(displayFit.scale.fit, "scale", "fit property reports scale");
  assert.equal(displayFit.scale.attr, "scale", "fit property serializes scale");
  assert.equal(displayFit.scale.overflowX, "hidden", "scale mode disables horizontal scrolling");
  assert.ok(displayFit.scale.svgWidth <= displayFit.scale.hostWidth + 1, "scale mode fits the SVG into the container");
  assert.equal(displayFit.scale.svgMaxWidth, "100%", "scale mode caps the SVG width");
  assert.equal(displayFit.invalidState.error?.name, "MathwrightError");
  assert.equal(displayFit.invalidState.error?.code, "invalid_argument");
  assert.equal(displayFit.invalidState.dataError, "invalid_argument");
  ok("display overflow scroll and scale modes");

  const displayAlignment = await page.evaluate(async () => {
    const wrap = document.createElement("div");
    wrap.style.width = "240px";
    wrap.style.textAlign = "center";
    document.querySelector("#app").append(wrap);
    const element = document.createElement("mathwright-formula");
    element.source = "x";
    element.display = true;
    const rendered = new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("display alignment render timed out")), 5000);
      element.addEventListener("mathwright-render", () => {
        clearTimeout(timer);
        resolve();
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(event.detail.message));
      }, { once: true });
    });
    wrap.append(element);
    await rendered;
    const host = element.getBoundingClientRect();
    const svg = element.shadowRoot.querySelector("svg").getBoundingClientRect();
    const result = {
      left: svg.left - host.left,
      right: host.right - svg.right,
      svgWidth: svg.width,
      hostWidth: host.width,
    };
    element.remove();
    wrap.remove();
    return result;
  });
  assert.ok(displayAlignment.svgWidth < displayAlignment.hostWidth, "centered display formula is narrower than its host");
  assert.ok(
    Math.abs(displayAlignment.left - displayAlignment.right) < 2,
    "narrow display formula centers inside a centered container",
  );

  const wrapState = await page.evaluate(async (tex) => {
    const waitRender = (element) => new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("wrap render timed out")), 5000);
      element.addEventListener("mathwright-render", () => {
        clearTimeout(timer);
        resolve();
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(event.detail.message));
      }, { once: true });
    });
    const host = document.createElement("div");
    host.style.width = "160px";
    document.querySelector("#app").append(host);
    const element = document.createElement("mathwright-formula");
    element.display = true;
    element.source = tex;
    const first = waitRender(element);
    host.append(element);
    await first;
    const plainSvg = element.shadowRoot.querySelector("svg");
    const plainHeight = plainSvg.getBoundingClientRect().height;
    element.wrapWidth = 8;
    const second = waitRender(element);
    await second;
    await new Promise((resolve) => requestAnimationFrame(resolve));
    const svg = element.shadowRoot.querySelector("svg");
    const measurement = await element.measure();
    const centeredSvg = svg.outerHTML;
    const alignRender = waitRender(element);
    element.wrapAlign = "left";
    await alignRender;
    await new Promise((resolve) => requestAnimationFrame(resolve));
    const leftSvg = element.shadowRoot.querySelector("svg");
    const state = {
      attribute: element.getAttribute("wrap-width"),
      property: element.wrapWidth,
      alignAttribute: element.getAttribute("wrap-align"),
      alignProperty: element.wrapAlign,
      leftChanged: leftSvg.outerHTML !== centeredSvg,
      svgWidth: leftSvg.getBoundingClientRect().width,
      svgHeight: leftSvg.getBoundingClientRect().height,
      plainHeight,
      hostWidth: element.clientWidth,
      scrollWidth: element.scrollWidth,
      measuredWidth: measurement.width,
      fontSize: Number.parseFloat(getComputedStyle(element).fontSize) || 16,
    };
    element.remove();
    host.remove();
    const invalid = document.createElement("mathwright-formula");
    invalid.source = "x";
    invalid.setAttribute("wrap-width", "0");
    document.querySelector("#app").append(invalid);
    let invalidError = null;
    try {
      await invalid.render();
    } catch (error) {
      invalidError = { name: error.name, code: error.code };
    }
    invalid.remove();
    const inlineWrap = document.createElement("mathwright-formula");
    inlineWrap.source = "x+y";
    inlineWrap.setAttribute("wrap-width", "8");
    document.querySelector("#app").append(inlineWrap);
    let inlineWrapError = null;
    try {
      await inlineWrap.render();
    } catch (error) {
      inlineWrapError = { name: error.name, code: error.code };
    }
    inlineWrap.remove();
    const alignWithoutWidth = document.createElement("mathwright-formula");
    alignWithoutWidth.source = "x";
    alignWithoutWidth.setAttribute("wrap-align", "left");
    document.querySelector("#app").append(alignWithoutWidth);
    let alignWithoutWidthError = null;
    try {
      await alignWithoutWidth.render();
    } catch (error) {
      alignWithoutWidthError = { name: error.name, code: error.code };
    }
    alignWithoutWidth.remove();
    return { state, invalidError, inlineWrapError, alignWithoutWidthError };
  }, wrapTex);
  assert.equal(wrapState.state.attribute, "8");
  assert.equal(wrapState.state.property, 8);
  assert.equal(wrapState.state.alignAttribute, "left");
  assert.equal(wrapState.state.alignProperty, "left");
  assert.equal(wrapState.state.leftChanged, true, "wrapAlign changes rendered line placement");
  assert.ok(wrapState.state.svgWidth <= 8 * wrapState.state.fontSize + 2, "wrap width caps the SVG width");
  assert.ok(wrapState.state.svgHeight > wrapState.state.plainHeight + 4, "wrapped SVG has multiple lines");
  assert.ok(wrapState.state.scrollWidth <= wrapState.state.hostWidth + 1, "wrapped formula fits its host width");
  assert.ok(wrapState.state.measuredWidth <= 8.01, "measure reflects wrapped width");
  assert.equal(wrapState.invalidError?.name, "MathwrightError");
  assert.equal(wrapState.invalidError?.code, "invalid_argument");
  assert.equal(wrapState.inlineWrapError?.name, "MathwrightError");
  assert.equal(wrapState.inlineWrapError?.code, "invalid_argument");
  assert.equal(wrapState.alignWithoutWidthError?.name, "MathwrightError");
  assert.equal(wrapState.alignWithoutWidthError?.code, "invalid_argument");
  ok("display row wrapping");

  const preambleState = await page.evaluate(async ({ operatorPreamble, oversizedPreamble }) => {
    const waitRender = (element) => new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("preamble render timed out")), 5000);
      element.addEventListener("mathwright-render", (event) => {
        clearTimeout(timer);
        resolve(event.detail);
      }, { once: true });
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        reject(new Error(`unexpected error: ${event.detail.message}`));
      }, { once: true });
    });
    const waitError = (element) => new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("preamble error event timed out")), 5000);
      element.addEventListener("mathwright-error", (event) => {
        clearTimeout(timer);
        resolve(event.detail);
      }, { once: true });
      element.addEventListener("mathwright-render", (event) => {
        clearTimeout(timer);
        reject(new Error(`unexpected render: ${event.detail.format}`));
      }, { once: true });
    });
    const macroA = "\\newcommand{\\R}{\\mathbb{R}}";
    const macroB = "\\newcommand{\\R}{\\mathcal{R}}";
    const a = document.createElement("mathwright-formula");
    a.preamble = macroA;
    a.source = "\\R^n";
    const aRendered = waitRender(a);
    document.querySelector("#app").append(a);
    const aDetail = await aRendered;

    const b = document.createElement("mathwright-formula");
    b.setAttribute("preamble", macroB);
    b.setAttribute("source", "\\R^n");
    const bRendered = waitRender(b);
    document.querySelector("#app").append(b);
    const bDetail = await bRendered;

    const c = document.createElement("mathwright-formula");
    c.source = "\\R^n";
    const cErrorPromise = waitError(c);
    document.querySelector("#app").append(c);
    const cError = await cErrorPromise;

    const d = document.createElement("mathwright-formula");
    d.source = "x";
    d.preamble = "\\newcommand{\\a}{x}\\newcommand{\\a}{y}";
    const dErrorPromise = waitError(d);
    document.querySelector("#app").append(d);
    const dError = await dErrorPromise;

    const e = document.createElement("mathwright-formula");
    e.format = "typst-math";
    e.source = "frac(a, b)";
    e.preamble = macroA;
    const eErrorPromise = waitError(e);
    document.querySelector("#app").append(e);
    const eError = await eErrorPromise;

    const dRejected = await d.render().then(
      () => ({ rejected: false }),
      (error) => ({ rejected: true, code: error.code, detailsSource: error.details?.source ?? null }),
    );

    const f = document.createElement("mathwright-formula");
    f.preamble = operatorPreamble;
    f.source = "\\R(A)+\\argmax_{x} f(x)";
    const fRendered = waitRender(f);
    document.querySelector("#app").append(f);
    const fDetail = await fRendered;

    const g = document.createElement("mathwright-formula");
    g.preamble = oversizedPreamble;
    g.source = "x";
    const gErrorPromise = waitError(g);
    document.querySelector("#app").append(g);
    const gError = await gErrorPromise;

    const live = document.createElement("mathwright-formula");
    live.source = "x";
    const liveFirst = waitRender(live);
    document.querySelector("#app").append(live);
    await liveFirst;
    const liveSecond = waitRender(live);
    live.preamble = "\\newcommand{\\R}{\\mathbb{R}}";
    live.source = "\\R^n";
    const liveDetail = await liveSecond;

    return {
      aPreamble: a.preamble,
      aAttr: a.getAttribute("preamble"),
      aSvg: aDetail.svg,
      bSvg: bDetail.svg,
      cCode: cError.code,
      cOffset: cError.offset,
      cFallback: c.shadowRoot.querySelector("[data-error]")?.textContent ?? "",
      cDataError: c.getAttribute("data-error"),
      dCode: dError.code,
      dRejected,
      eCode: eError.code,
      fSvg: fDetail.svg,
      fPreamble: f.preamble,
      gCode: gError.code,
      gLimitName: gError.details?.limit_name ?? null,
      gHasFallback: (g.shadowRoot.querySelector("[data-error]")?.textContent ?? "").includes("resource limit"),
      liveSvg: liveDetail.svg,
      livePreamble: live.preamble,
      liveMathml: live.getMathML(),
    };
  }, { operatorPreamble, oversizedPreamble });
  assert.equal(preambleState.aPreamble, "\\newcommand{\\R}{\\mathbb{R}}", "preamble property reflects attribute");
  assert.equal(preambleState.aAttr, preambleState.aPreamble);
  assert.ok(preambleState.aSvg.startsWith("<svg "), "preamble macro renders formula");
  assert.ok(preambleState.bSvg.startsWith("<svg "), "second element preamble renders formula");
  assert.notEqual(preambleState.aSvg, preambleState.bSvg, "different element preambles do not leak into each other");
  assert.equal(typeof preambleState.cCode, "string", "missing macro reports an error");
  assert.ok(Object.hasOwn(preambleState, "cOffset"), "preamble errors keep normalized offset field");
  assert.equal(typeof preambleState.dCode, "string", "invalid preamble reports an error");
  assert.equal(preambleState.eCode, "invalid_argument", "preamble on non-TeX format is rejected");
  assert.ok(preambleState.cFallback.includes("\\R^n"), "missing macro error keeps source fallback");
  assert.equal(preambleState.cDataError, preambleState.cCode, "preamble error marks host data-error");
  assert.equal(preambleState.dRejected.rejected, true, "render() rejects invalid preamble");
  assert.equal(typeof preambleState.dRejected.code, "string");
  assert.equal(preambleState.dRejected.detailsSource, "preamble", "preamble error keeps details.source");
  assert.ok(preambleState.fSvg.startsWith("<svg "), "DeclareMathOperator and starred operator render");
  assert.ok(preambleState.fPreamble.includes("DeclareMathOperator"));
  assert.equal(preambleState.gCode, "resource_limit", "oversized preamble reports resource_limit");
  assert.equal(preambleState.gLimitName, "input_bytes", "oversized preamble reports input_bytes limit");
  assert.ok(preambleState.gHasFallback, "oversized preamble keeps safe fallback");
  assert.ok(preambleState.liveSvg.startsWith("<svg "), "live preamble change renders");
  assert.ok(preambleState.liveMathml?.includes("<math"), "live preamble change updates MathML");
  ok("request-scoped preamble");

  await page.evaluate(() => {
    const element = window.__element;
    window.__events = [];
    element.render = element.render.bind(element);
    element.source = '<img src=x onerror="window.__xss=1">';
  });
  await page.waitForFunction(() => window.__element.hasAttribute("data-error"));
  const errorState = await page.evaluate(() => {
    const element = window.__element;
    const fallback = element.shadowRoot.querySelector("[data-error]");
    const error = window.__events.find((event) => event.type === "error")?.detail;
    return {
      fallbackText: fallback?.textContent ?? "",
      fallbackRole: fallback?.getAttribute("role"),
      error,
      hasImg: Boolean(element.shadowRoot.querySelector("img")),
      xss: window.__xss,
      mathml: element.getMathML(),
      tex: element.getTeX(),
    };
  });
  assert.ok(errorState.fallbackText.includes("<img src=x onerror="), "fallback contains the source text");
  assert.equal(errorState.hasImg, false, "source text is not injected as HTML");
  assert.equal(errorState.xss, undefined, "source cannot execute script");
  assert.equal(errorState.mathml, null, "failed render clears getMathML result");
  assert.equal(errorState.tex, null, "failed render clears getTeX result");
  assert.equal(errorState.error?.name, "MathwrightError");
  assert.equal(typeof errorState.error?.code, "string");
  assert.equal(typeof errorState.error?.kind, "string");
  assert.equal(typeof errorState.error?.message, "string");
  assert.ok("offset" in (errorState.error ?? {}), "normalized error includes offset");
  const rejected = await page.evaluate(async () => {
    try {
      await window.__element.render();
      return { rejected: false };
    } catch (error) {
      return { rejected: true, code: error.code, offset: error.offset, message: error.message };
    }
  });
  assert.equal(rejected.rejected, true, "render() rejects on errors");
  assert.equal(typeof rejected.code, "string");
  assert.ok("offset" in rejected);
  ok("error fallback, safety and rejection");

  await page.evaluate(() => {
    const element = window.__element;
    element.format = "not-a-format";
    element.source = "x";
  });
  await page.waitForFunction(() => window.__element.getAttribute("data-error") === "invalid_argument");
  ok("unknown format error");

  const loadCounts = await page.evaluate(() => ({
    wasm: performance.getEntriesByType("resource").filter((entry) => entry.name.endsWith("mathwright_wasm_bg.wasm")).length,
    font: performance.getEntriesByType("resource").filter((entry) => entry.name.endsWith("latinmodern-math.otf")).length,
  }));
  assert.equal(loadCounts.wasm, 1, "WASM module loads once per page");
  assert.equal(loadCounts.font, 1, "bundled font loads once per page");
  ok("shared WASM and bundled font assets");

  await page.evaluate(() => {
    const element = window.__element;
    element.removeAttribute("data-error");
    element.format = "tex";
    element.source = "\\frac{a+b}{c}";
    element.fontUrl = "/fonts/STIXTwoMath-Regular.otf";
  });
  await page.waitForFunction(() => Boolean(window.__element.shadowRoot?.querySelector("svg")));
  await page.waitForFunction(() => performance.getEntriesByType("resource").some((entry) => entry.name.endsWith("STIXTwoMath-Regular.otf")));
  assert.ok(
    (await page.evaluate(() => performance.getEntriesByType("resource").filter((entry) => entry.name.endsWith("STIXTwoMath-Regular.otf")).length)) === 1,
    "custom font-url loads once",
  );
  ok("custom font-url");

  const textFontState = await page.evaluate(async () => {
    const app = document.querySelector("#app");
    const create = (source, textFontUrl = null) => {
      const element = document.createElement("mathwright-formula");
      element.source = source;
      if (textFontUrl !== null) element.textFontUrl = textFontUrl;
      app.append(element);
      return element;
    };
    const withCyrillic = create("\\text{Привет}", "/fonts/STIXTwoMath-Regular.otf");
    const withoutCyrillic = create("\\text{Привет}");
    await withCyrillic.render();
    await withoutCyrillic.render();
    const mathWithTextFont = create("x^2", "/fonts/STIXTwoMath-Regular.otf");
    const mathWithoutTextFont = create("x^2");
    await Promise.all([mathWithTextFont.render(), mathWithoutTextFont.render()]);
    const duplicate = create("x", "/fonts/STIXTwoMath-Regular.otf /fonts/STIXTwoMath-Regular.otf");
    let duplicateError = null;
    try {
      await duplicate.render();
    } catch (error) {
      duplicateError = { code: error.code, kind: error.kind };
    }
    const cyrillicWith = withCyrillic.shadowRoot?.querySelector("svg")?.innerHTML ?? "";
    const cyrillicWithout = withoutCyrillic.shadowRoot?.querySelector("svg")?.innerHTML ?? "";
    const mathWith = mathWithTextFont.shadowRoot?.querySelector("svg")?.innerHTML ?? "";
    const mathWithout = mathWithoutTextFont.shadowRoot?.querySelector("svg")?.innerHTML ?? "";
    const textFontUrl = withCyrillic.textFontUrl;
    return {
      cyrillicWith,
      cyrillicWithout,
      mathWith,
      mathWithout,
      textFontUrl,
      duplicateError,
      duplicateAttr: duplicate.getAttribute("data-error"),
      measure: await withCyrillic.measure(),
    };
  });
  assert.equal(textFontState.textFontUrl, "/fonts/STIXTwoMath-Regular.otf");
  assert.ok(textFontState.cyrillicWith.length > 0, "separate text font renders Cyrillic text");
  assert.notEqual(
    textFontState.cyrillicWith,
    textFontState.cyrillicWithout,
    "text-font-url changes text glyph coverage without touching math fonts",
  );
  assert.equal(
    textFontState.mathWith,
    textFontState.mathWithout,
    "text-font-url does not change math glyphs",
  );
  assert.equal(textFontState.duplicateError?.code, "invalid_argument");
  assert.equal(textFontState.duplicateAttr, "invalid_argument");
  assert.ok(textFontState.measure.width > 0, "measure works with a text font chain");
  ok("text-font-url isolation and text fallback");

  const optOut = await context.newPage();
  watch(optOut);
  await optOut.goto(`${origin}/optout.html`, { waitUntil: "load" });
  await optOut.waitForFunction(() => globalThis.__elementModule !== undefined);
  const optOutState = await optOut.evaluate(() => ({
    autoDefined: globalThis.__autoDefined,
    registered: Boolean(customElements.get("mathwright-formula")),
    exported: typeof globalThis.__elementModule.defineMathwrightElement,
    first: globalThis.__elementModule.defineMathwrightElement() === customElements.get("mathwright-formula"),
    second: globalThis.__elementModule.defineMathwrightElement() === customElements.get("mathwright-formula"),
  }));
  assert.equal(optOutState.autoDefined, false, "auto-define can be disabled explicitly");
  assert.equal(optOutState.registered, false);
  assert.equal(optOutState.exported, "function");
  assert.equal(optOutState.first, true);
  assert.equal(optOutState.second, true, "defineMathwrightElement is idempotent");
  ok("explicit define and auto-define opt-out");

  const hydrationPage = await context.newPage();
  const hydrationRequests = [];
  watch(hydrationPage);
  hydrationPage.on("request", (request) => hydrationRequests.push(new URL(request.url()).pathname));
  await hydrationPage.goto(`${origin}/ssr-events.html`, { waitUntil: "load" });
  await hydrationPage.waitForFunction(() => Boolean(customElements.get("mathwright-formula")));
  await hydrationPage.waitForTimeout(80);
  const hydrated = await hydrationPage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    const svg = element.shadowRoot?.querySelector("svg");
    return {
      shadowChildren: element.shadowRoot?.children.length,
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      svgMarker: svg?.getAttribute("data-mathwright-ssr"),
      ariaLabel: svg?.getAttribute("aria-label"),
      mathml: element.getMathML(),
      tex: element.getTeX(),
      preamble: element.preamble,
      ssrEvents: window.__ssrEvents,
    };
  });
  assert.equal(hydrated.shadowChildren, 1, "SSR hydration leaves one SVG in shadow root");
  assert.ok(hydrated.hostMarker?.startsWith("1-"), "SSR host marker stays before mutation");
  assert.equal(hydrated.svgMarker, "1");
  assert.equal(hydrated.ariaLabel, "Macro formula");
  assert.equal(hydrated.mathml, null, "getMathML is null until client engine render");
  assert.equal(hydrated.tex, null, "getTeX is null until client engine render");
  assert.equal(hydrated.preamble, preambleMacro);
  assert.deepEqual(hydrated.ssrEvents, [], "hydration emits no render or error events");
  assert.equal(
    hydrationRequests.filter((path) => path.endsWith("mathwright_wasm_bg.wasm") || path.endsWith("latinmodern-math.otf")).length,
    0,
    "SSR hydration does not fetch WASM or font before mutation",
  );
  const hydrationAfterConst = await hydrationPage.evaluate(async () => {
    const element = document.querySelector("mathwright-formula");
    const events = [];
    element.addEventListener("mathwright-render", (event) => events.push(event.detail));
    element.source = "\\R^2";
    await element.render();
    const svg = element.shadowRoot?.querySelector("svg");
    return {
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      svgMarker: svg?.getAttribute("data-mathwright-ssr"),
      mathml: element.getMathML(),
      tex: element.getTeX(),
      events: events.length,
      svgTitle: svg?.querySelector("title")?.textContent ?? "",
    };
  });
  assert.equal(hydrationAfterConst.hostMarker, null, "client render removes SSR host marker");
  assert.equal(hydrationAfterConst.svgMarker, null, "client render replaces SSR SVG marker");
  assert.ok(hydrationAfterConst.mathml?.includes("<math"));
  assert.ok(typeof hydrationAfterConst.tex === "string" && hydrationAfterConst.tex.length > 0);
  assert.ok(hydrationAfterConst.events >= 1);
  assert.ok(hydrationAfterConst.svgTitle.includes("\\R^2"));
  assert.ok(hydrationRequests.some((path) => path.endsWith("mathwright_wasm_bg.wasm")), "mutation loads WASM lazily");
  assert.ok(hydrationRequests.some((path) => path.endsWith("latinmodern-math.otf")), "mutation loads font lazily");
  ok("SSR declarative shadow DOM hydration");

  const displayHydrationPage = await context.newPage();
  const displayHydrationRequests = [];
  watch(displayHydrationPage);
  displayHydrationPage.on("request", (request) => displayHydrationRequests.push(new URL(request.url()).pathname));
  await displayHydrationPage.goto(`${origin}/ssr-display.html`, { waitUntil: "load" });
  await displayHydrationPage.waitForFunction(() => Boolean(customElements.get("mathwright-formula")));
  await displayHydrationPage.waitForTimeout(80);
  const displayHydrated = await displayHydrationPage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    const svg = element.shadowRoot?.querySelector("svg");
    return {
      hydrated: element._ssrHydrated === true,
      children: element.shadowRoot?.children.length ?? 0,
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      overflowX: getComputedStyle(element).overflowX,
      svgWidth: svg?.getBoundingClientRect().width ?? 0,
      hostWidth: element.getBoundingClientRect().width,
      scrollWidth: element.scrollWidth,
      clientWidth: element.clientWidth,
    };
  });
  assert.equal(displayHydrated.hydrated, true, "display SSR hydrates without replacing the server SVG");
  assert.equal(displayHydrated.children, 2, "display SSR shadow contains style and SVG");
  assert.ok(displayHydrated.hostMarker?.startsWith("1-"), "display SSR keeps its hydration marker");
  assert.equal(displayHydrated.overflowX, "auto", "hydrated display formula scrolls horizontally by default");
  assert.ok(displayHydrated.svgWidth > displayHydrated.hostWidth, "hydrated display formula keeps its natural width");
  assert.ok(displayHydrated.scrollWidth > displayHydrated.clientWidth, "hydrated display host is scrollable");
  assert.equal(
    displayHydrationRequests.filter((path) => path.endsWith("mathwright_wasm_bg.wasm") || path.endsWith("latinmodern-math.otf")).length,
    0,
    "display SSR hydration does not fetch WASM or font before mutation",
  );
  await displayHydrationPage.close();
  ok("SSR display scroll hydration");

  const selectablePage = await context.newPage();
  const selectableRequests = [];
  watch(selectablePage);
  selectablePage.on("request", (request) => selectableRequests.push(new URL(request.url()).pathname));
  await selectablePage.goto(`${origin}/ssr-selectable.html`, { waitUntil: "load" });
  await selectablePage.waitForFunction(() => Boolean(customElements.get("mathwright-formula")));
  await selectablePage.waitForTimeout(80);
  const selectableHydrated = await selectablePage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    const layer = element.shadowRoot?.querySelector(".mw-text-layer");
    return {
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      layerText: layer?.textContent ?? "",
      layerAriaHidden: layer?.getAttribute("aria-hidden"),
      children: element.shadowRoot?.children.length,
      events: window.__ssrEvents,
      mathml: element.getMathML(),
    };
  });
  assert.ok(selectableHydrated.hostMarker?.startsWith("1-"));
  assert.equal(selectableHydrated.layerText, "\\frac{a + b}{c}");
  assert.equal(selectableHydrated.layerAriaHidden, "true");
  assert.equal(selectableHydrated.children, 3, "selectable SSR shadow contains style, SVG and layer");
  assert.deepEqual(selectableHydrated.events, [], "selectable SSR hydration emits no render or error events");
  assert.equal(selectableHydrated.mathml, null);
  assert.equal(
    selectableRequests.filter((path) => path.endsWith("mathwright_wasm_bg.wasm") || path.endsWith("latinmodern-math.otf")).length,
    0,
    "selectable SSR hydration does not fetch WASM or font before mutation",
  );
  await selectablePage.close();
  ok("SSR selectable text hydration");

  const selectableStaticPage = await context.newPage();
  watch(selectableStaticPage);
  await selectableStaticPage.goto(`${origin}/ssr-selectable-static.html`, { waitUntil: "load" });
  const selectableStatic = await selectableStaticPage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    const layer = element?.shadowRoot?.querySelector(".mw-text-layer");
    const range = document.createRange();
    if (layer) range.selectNodeContents(layer);
    const selection = window.getSelection();
    selection.removeAllRanges();
    if (layer) selection.addRange(range);
    const selected = selection.toString();
    selection.removeAllRanges();
    return {
      hasElementApi: typeof element?.getTeX,
      layerText: layer?.textContent ?? null,
      selected,
    };
  });
  assert.equal(selectableStatic.hasElementApi, "undefined", "static page loads no element script");
  assert.equal(selectableStatic.layerText, "x^2 + 1 = 0");
  assert.equal(selectableStatic.selected, "x^2 + 1 = 0", "selectable SSR text works without JavaScript");
  await selectableStaticPage.close();
  ok("SSR selectable text without JavaScript");

  const copyPage = await context.newPage();
  const copyRequests = [];
  watch(copyPage);
  copyPage.on("request", (request) => copyRequests.push(new URL(request.url()).pathname));
  await copyPage.goto(`${origin}/ssr-copy.html`, { waitUntil: "load" });
  await copyPage.waitForFunction(() => document.querySelectorAll("mathwright-formula").length === 2 && Array.from(document.querySelectorAll("mathwright-formula")).every((element) => element._ssrHydrated === true));
  await copyPage.waitForTimeout(80);
  const copyHydrated = await copyPage.evaluate(() => {
    const formulas = Array.from(document.querySelectorAll("mathwright-formula"));
    return {
      attrs: formulas.map((formula) => formula.getAttribute("copy")),
      layers: formulas.map((formula) => formula.shadowRoot?.querySelector(".mw-text-layer")?.textContent ?? ""),
      events: window.__ssrEvents,
      hostMarkers: formulas.map((formula) => formula.getAttribute("data-mathwright-ssr")),
    };
  });
  assert.deepEqual(copyHydrated.attrs, ["source", "unicodemath"]);
  assert.deepEqual(copyHydrated.layers, ["\\frac{a+b}{c}", "{a + b}/{c}"]);
  assert.deepEqual(copyHydrated.events, [], "copy SSR hydration emits no render or error events");
  assert.ok(copyHydrated.hostMarkers.every((marker) => marker?.startsWith("1-")));
  assert.equal(
    copyRequests.filter((path) => path.endsWith("mathwright_wasm_bg.wasm") || path.endsWith("latinmodern-math.otf")).length,
    0,
    "copy SSR hydration does not fetch WASM or font before mutation",
  );
  await copyPage.close();
  ok("SSR copy modes hydration");

  const colorPage = await context.newPage();
  const colorRequests = [];
  watch(colorPage);
  colorPage.on("request", (request) => colorRequests.push(new URL(request.url()).pathname));
  await colorPage.goto(`${origin}/ssr-color.html`, { waitUntil: "load" });
  await colorPage.waitForFunction(() => Boolean(customElements.get("mathwright-formula")));
  await colorPage.waitForTimeout(80);
  const colorHydrated = await colorPage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    const svg = element.shadowRoot?.querySelector("svg");
    return {
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      svg: svg?.innerHTML ?? "",
      mathml: element.getMathML(),
    };
  });
  assert.ok(colorHydrated.hostMarker?.startsWith("1-"), "colored SSR host marker stays before mutation");
  assert.ok(colorHydrated.svg.includes("#dc143c"), "colored SSR SVG keeps resolved color");
  assert.equal(colorHydrated.mathml, null);
  assert.equal(
    colorRequests.filter((path) => path.endsWith("mathwright_wasm_bg.wasm") || path.endsWith("latinmodern-math.otf")).length,
    0,
    "colored SSR hydration does not fetch WASM or font before mutation",
  );
  await colorPage.close();
  ok("SSR color hydration");

  const fontPage = await context.newPage();
  const fontRequests = [];
  watch(fontPage);
  fontPage.on("request", (request) => fontRequests.push(new URL(request.url()).pathname));
  await fontPage.goto(`${origin}/ssr-font.html`, { waitUntil: "load" });
  await fontPage.waitForFunction(() => Boolean(customElements.get("mathwright-formula")));
  await fontPage.waitForTimeout(80);
  const fontHydrated = await fontPage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    return {
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      fontUrl: element.getAttribute("font-url"),
      mathml: element.getMathML(),
    };
  });
  assert.ok(fontHydrated.hostMarker?.startsWith("1-"));
  assert.equal(fontHydrated.fontUrl, "/fonts/STIXTwoMath-Regular.otf");
  assert.equal(fontHydrated.mathml, null);
  assert.equal(
    fontRequests.filter((path) => path.endsWith("mathwright_wasm_bg.wasm") || path.endsWith("STIXTwoMath-Regular.otf")).length,
    0,
    "custom-font SSR hydration does not fetch WASM or font before mutation",
  );
  const fontUpdated = await fontPage.evaluate(async () => {
    const element = document.querySelector("mathwright-formula");
    element.source = "\\mathcal{XYZ}";
    await element.render();
    const svg = element.shadowRoot?.querySelector("svg");
    return {
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      svgMarker: svg?.getAttribute("data-mathwright-ssr") ?? null,
      mathml: element.getMathML(),
    };
  });
  await fontPage.waitForFunction(() => performance.getEntriesByType("resource").some((entry) => entry.name.endsWith("STIXTwoMath-Regular.otf")));
  assert.equal(fontUpdated.hostMarker, null);
  assert.equal(fontUpdated.svgMarker, null);
  assert.ok(fontUpdated.mathml?.includes("<math"));
  assert.ok(fontRequests.some((path) => path.endsWith("mathwright_wasm_bg.wasm")), "custom-font mutation loads WASM");
  assert.ok(fontRequests.some((path) => path.endsWith("STIXTwoMath-Regular.otf")), "custom-font mutation loads font");
  await fontPage.close();
  ok("SSR custom font hydration");

  const textFontPage = await context.newPage();
  const textFontRequests = [];
  watch(textFontPage);
  textFontPage.on("request", (request) => textFontRequests.push(new URL(request.url()).pathname));
  await textFontPage.goto(`${origin}/ssr-text-font.html`, { waitUntil: "load" });
  await textFontPage.waitForFunction(() => Boolean(customElements.get("mathwright-formula")));
  await textFontPage.waitForTimeout(80);
  const textFontHydrated = await textFontPage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    return {
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      textFontUrl: element.getAttribute("text-font-url"),
      mathml: element.getMathML(),
    };
  });
  assert.ok(textFontHydrated.hostMarker?.startsWith("1-"));
  assert.equal(textFontHydrated.textFontUrl, "/fonts/STIXTwoMath-Regular.otf");
  assert.equal(textFontHydrated.mathml, null);
  assert.equal(
    textFontRequests.filter((path) => path.endsWith("mathwright_wasm_bg.wasm") || path.endsWith("STIXTwoMath-Regular.otf")).length,
    0,
    "text-font SSR hydration does not fetch WASM or text font before mutation",
  );
  await textFontPage.evaluate(async () => {
    const element = document.querySelector("mathwright-formula");
    element.source = "\\text{Мир}";
    await element.render();
  });
  await textFontPage.waitForFunction(() => performance.getEntriesByType("resource").some((entry) => entry.name.endsWith("STIXTwoMath-Regular.otf")));
  assert.ok(textFontRequests.some((path) => path.endsWith("mathwright_wasm_bg.wasm")), "text-font mutation loads WASM");
  assert.ok(textFontRequests.some((path) => path.endsWith("STIXTwoMath-Regular.otf")), "text-font mutation loads text font");
  await textFontPage.close();
  ok("SSR text font hydration");

  const sourceSyncSsrPage = await context.newPage();
  watch(sourceSyncSsrPage);
  await sourceSyncSsrPage.goto(`${origin}/ssr-source-sync.html`, { waitUntil: "load" });
  await sourceSyncSsrPage.waitForFunction(() => {
    const element = document.querySelector("mathwright-formula");
    return (
      Boolean(customElements.get("mathwright-formula")) &&
      element?.getSourceRegions().length > 0
    );
  }, { timeout: 20000 });
  const sourceSyncSsrState = await sourceSyncSsrPage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    const svg = element.shadowRoot?.querySelector("svg");
    return {
      hydrated: element._ssrHydrated === true,
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      svgMarker: svg?.getAttribute("data-mathwright-ssr") ?? null,
      overlay: Boolean(svg?.querySelector(".mw-source-overlay")),
      regions: element.getSourceRegions().length,
      svgCount: element.shadowRoot?.querySelectorAll("svg").length ?? 0,
    };
  });
  assert.equal(sourceSyncSsrState.hydrated, false, "source-sync skips SSR hydration");
  assert.equal(sourceSyncSsrState.hostMarker, null, "source-sync removes the SSR host marker after rendering");
  assert.equal(sourceSyncSsrState.svgMarker, null, "source-sync replaces the SSR SVG marker");
  assert.equal(sourceSyncSsrState.overlay, true, "source-sync renders its overlay after client rendering");
  assert.ok(sourceSyncSsrState.regions > 0, "source-sync exposes regions after SSR fallback render");
  assert.equal(sourceSyncSsrState.svgCount, 1);
  await sourceSyncSsrPage.close();
  ok("SSR source-sync re-renders on the client");

  const mismatchPage = await context.newPage();
  const mismatchRequests = [];
  watch(mismatchPage);
  mismatchPage.on("request", (request) => mismatchRequests.push(new URL(request.url()).pathname));
  await mismatchPage.goto(`${origin}/ssr-mismatch.html`, { waitUntil: "load" });
  await mismatchPage.waitForFunction(() => {
    const element = document.querySelector("mathwright-formula");
    return Boolean(customElements.get("mathwright-formula")) && !element.hasAttribute("data-mathwright-ssr") && Boolean(element.getMathML());
  }, { timeout: 20000 });
  const mismatchHydrated = await mismatchPage.evaluate(() => {
    const element = document.querySelector("mathwright-formula");
    const svg = element.shadowRoot?.querySelector("svg");
    return {
      source: element.source,
      hostMarker: element.getAttribute("data-mathwright-ssr"),
      svgMarker: svg?.getAttribute("data-mathwright-ssr") ?? null,
      mathml: element.getMathML(),
      dataError: element.getAttribute("data-error"),
    };
  });
  assert.equal(mismatchHydrated.source, "x^2");
  assert.equal(mismatchHydrated.hostMarker, null, "mismatched SSR marker is removed after client render");
  assert.equal(mismatchHydrated.svgMarker, null, "mismatched SSR SVG marker is replaced");
  assert.ok(mismatchHydrated.mathml?.includes("<math"));
  assert.equal(mismatchHydrated.dataError, null);
  assert.ok(mismatchRequests.some((path) => path.endsWith("mathwright_wasm_bg.wasm")), "mismatched SSR loads WASM");
  assert.ok(mismatchRequests.some((path) => path.endsWith("latinmodern-math.otf")), "mismatched SSR loads font");
  await mismatchPage.close();
  ok("SSR mismatch re-renders");

  const closedPage = await context.newPage();
  const closedRequests = [];
  watch(closedPage);
  closedPage.on("request", (request) => closedRequests.push(new URL(request.url()).pathname));
  await closedPage.goto(`${origin}/ssr-closed.html`, { waitUntil: "load" });
  await closedPage.waitForFunction(() => document.querySelector("mathwright-formula")?.hasAttribute("data-error"), { timeout: 20000 });
  const closedState = await closedPage.evaluate(async () => {
    const element = document.querySelector("mathwright-formula");
    let rendered;
    try {
      await element.render();
      rendered = { rejected: false };
    } catch (error) {
      rendered = { rejected: true, code: error.code, details: error.details };
    }
    return {
      dataError: element.getAttribute("data-error"),
      errors: window.__ssrErrors,
      render: rendered,
      hostMarker: element.getAttribute("data-mathwright-ssr"),
    };
  });
  assert.equal(closedState.dataError, "unsupported");
  assert.equal(closedState.errors.length, 1);
  assert.equal(closedState.errors[0].code, "unsupported");
  assert.equal(closedState.render.rejected, true);
  assert.equal(closedState.render.code, "unsupported");
  assert.equal(closedState.hostMarker, null);
  assert.equal(closedRequests.filter((path) => path.endsWith("mathwright_wasm_bg.wasm") || path.endsWith("latinmodern-math.otf")).length, 0);
  await closedPage.close();
  ok("SSR closed shadow root reports unsupported fallback");

  const noJsContext = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 900, height: 600 } });
  const noJsPage = await noJsContext.newPage();
  await noJsPage.goto(`${origin}/ssr-nojs.html`, { waitUntil: "load" });
  const noJsSvg = noJsPage.locator("mathwright-formula svg");
  await noJsSvg.waitFor({ state: "visible" });
  assert.equal(await noJsSvg.count(), 1, "no-JS SSR renders one SVG through declarative shadow DOM");
  const noJsBox = await noJsSvg.boundingBox();
  assert.ok(noJsBox && noJsBox.width > 0 && noJsBox.height > 0);
  const noJsHostText = await noJsPage.locator("mathwright-formula").innerText();
  assert.equal(noJsHostText, "", "no-JS source fallback is not shown over declarative shadow SVG");
  await noJsContext.close();
  ok("SSR without JavaScript");

  assert.deepEqual(errors, [], `page errors: ${errors.join("; ")}`);
  assert.deepEqual(external, [], `external requests: ${external.join(", ")}`);
  ok("no page errors or external requests");
} finally {
  await browser.close();
  await new Promise((resolveServer) => server.close(resolveServer));
  rmSync(ssrDir, { recursive: true, force: true });
}

console.log(`check-element-browser: ${checks} checks passed`);
