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
const devDemosRoot = join(repoRoot, "dev-demos");
const fontsRoot = join(repoRoot, "fonts");

if (!existsSync(join(pkgRoot, "mathwright_wasm.js"))) {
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
  let relativePath = clean.replace(/^\/+/, "");
  if (!relativePath || clean.endsWith("/")) relativePath += "index.html";
  return { kind: "file", path: join(devDemosRoot, relativePath) };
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
            : devDemosRoot;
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
cpSync(join(pkgRoot, "mathwright_wasm.js"), join(ssrDir, "mathwright_wasm.js"));
cpSync(join(pkgRoot, "mathwright_wasm_bg.wasm"), join(ssrDir, "mathwright_wasm_bg.wasm"));
cpSync(elementShared, join(ssrDir, "element-shared.js"));
cpSync(ssrSource, join(ssrDir, "ssr.js"));
mkdirSync(join(ssrDir, "fonts"), { recursive: true });
cpSync(join(fontsRoot, "latinmodern-math.otf"), join(ssrDir, "fonts", "latinmodern-math.otf"));
const ssr = await import(pathToFileURL(join(ssrDir, "ssr.js")).href);
const preambleMacro = "\\newcommand{\\R}{\\mathbb{R}}";
const ssrBasic = await ssr.renderFormulaSvg("\\frac{a+b}{c}");
assert.ok(ssrBasic.svg.startsWith("<svg "), "SSR returns SVG markup");
assert.ok(ssrBasic.svg.includes('role="img"'), "SSR SVG has img role");
assert.ok(ssrBasic.svg.includes('data-mathwright-ssr="1"'), "SSR SVG carries the hydration marker");
assert.match(ssrBasic.svg, /width="[0-9.]+em"/, "SSR SVG uses em width");
assert.match(ssrBasic.svg, /vertical-align:-[0-9.]+em/, "SSR SVG carries baseline alignment");
assert.ok(ssrBasic.svg.includes("currentColor"), "SSR SVG defaults to currentColor");
assert.ok(ssrBasic.mathml.includes("<math"), "SSR returns MathML");
assert.ok(Array.isArray(ssrBasic.warnings));
const ssrRepeat = await ssr.renderFormulaSvg("\\frac{a+b}{c}");
assert.equal(ssrBasic.svg, ssrRepeat.svg, "SSR SVG is deterministic");
assert.equal(ssrBasic.mathml, ssrRepeat.mathml, "SSR MathML is deterministic");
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
const ssrFontSvg = await ssr.renderFormulaSvg("x^2", { font: fontBytes });
assert.ok(ssrFontSvg.svg.startsWith("<svg "), "SSR accepts custom font bytes");
await assert.rejects(
  () => ssr.renderFormulaHtml("x^2", { font: fontBytes }),
  (error) => error.code === "invalid_argument",
  "SSR HTML requires fontUrl with font bytes",
);
const ssrFontHtml = await ssr.renderFormulaHtml("x^2", { font: fontBytes, fontUrl: "/fonts/custom.otf" });
assert.ok(ssrFontHtml.includes('font-url="/fonts/custom.otf"'), "SSR HTML emits font-url for client hydration");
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
  assert.equal(basic.events.length, 1);
  assert.equal(basic.events[0].type, "render");
  assert.equal(basic.events[0].format, "tex");
  assert.equal(basic.events[0].display, false);
  assert.ok(basic.events[0].svgLength > 0);
  assert.equal(basic.events[0].svg, ssrBasic.svg.replace(' data-mathwright-ssr="1"', ""), "client and SSR SVG match");
  assert.ok(basic.renderPromise, "render() returns a Promise");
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
  assert.deepEqual(preserved, { id: "user-element-id", className: "user-element-class", dataUser: "keep-me", tag: "mathwright-formula" });
  ok("basic render and Promise");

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
  assert.equal(propertyResult.hasCurrentColor, true);
  ok("property reflection and Typst format");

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

  const preambleState = await page.evaluate(async () => {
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

    return {
      aPreamble: a.preamble,
      aAttr: a.getAttribute("preamble"),
      aSvg: aDetail.svg,
      bSvg: bDetail.svg,
      cCode: cError.code,
      cOffset: cError.offset,
      dCode: dError.code,
      eCode: eError.code,
    };
  });
  assert.equal(preambleState.aPreamble, "\\newcommand{\\R}{\\mathbb{R}}", "preamble property reflects attribute");
  assert.equal(preambleState.aAttr, preambleState.aPreamble);
  assert.ok(preambleState.aSvg.startsWith("<svg "), "preamble macro renders formula");
  assert.ok(preambleState.bSvg.startsWith("<svg "), "second element preamble renders formula");
  assert.notEqual(preambleState.aSvg, preambleState.bSvg, "different element preambles do not leak into each other");
  assert.equal(typeof preambleState.cCode, "string", "missing macro reports an error");
  assert.ok(Object.hasOwn(preambleState, "cOffset"), "preamble errors keep normalized offset field");
  assert.equal(typeof preambleState.dCode, "string", "invalid preamble reports an error");
  assert.equal(preambleState.eCode, "invalid_argument", "preamble on non-TeX format is rejected");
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
    };
  });
  assert.ok(errorState.fallbackText.includes("<img src=x onerror="), "fallback contains the source text");
  assert.equal(errorState.hasImg, false, "source text is not injected as HTML");
  assert.equal(errorState.xss, undefined, "source cannot execute script");
  assert.equal(errorState.mathml, null, "failed render clears getMathML result");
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
  await hydrationPage.goto(`${origin}/ssr.html`, { waitUntil: "load" });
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
      preamble: element.preamble,
    };
  });
  assert.equal(hydrated.shadowChildren, 1, "SSR hydration leaves one SVG in shadow root");
  assert.ok(hydrated.hostMarker?.startsWith("1-"), "SSR host marker stays before mutation");
  assert.equal(hydrated.svgMarker, "1");
  assert.equal(hydrated.ariaLabel, "Macro formula");
  assert.equal(hydrated.mathml, null, "getMathML is null until client engine render");
  assert.equal(hydrated.preamble, preambleMacro);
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
      events: events.length,
      svgTitle: svg?.querySelector("title")?.textContent ?? "",
    };
  });
  assert.equal(hydrationAfterConst.hostMarker, null, "client render removes SSR host marker");
  assert.equal(hydrationAfterConst.svgMarker, null, "client render replaces SSR SVG marker");
  assert.ok(hydrationAfterConst.mathml?.includes("<math"));
  assert.ok(hydrationAfterConst.events >= 1);
  assert.ok(hydrationAfterConst.svgTitle.includes("\\R^2"));
  assert.ok(hydrationRequests.some((path) => path.endsWith("mathwright_wasm_bg.wasm")), "mutation loads WASM lazily");
  assert.ok(hydrationRequests.some((path) => path.endsWith("latinmodern-math.otf")), "mutation loads font lazily");
  ok("SSR declarative shadow DOM hydration");

  const noJsContext = await browser.newContext({ javaScriptEnabled: false, viewport: { width: 900, height: 600 } });
  const noJsPage = await noJsContext.newPage();
  await noJsPage.goto(`${origin}/ssr-nojs.html`, { waitUntil: "load" });
  const noJsSvg = noJsPage.locator("mathwright-formula svg");
  await noJsSvg.waitFor({ state: "visible" });
  assert.equal(await noJsSvg.count(), 1, "no-JS SSR renders one SVG through declarative shadow DOM");
  const noJsBox = await noJsSvg.boundingBox();
  assert.ok(noJsBox && noJsBox.width > 0 && noJsBox.height > 0);
  await noJsContext.close();
  ok("SSR without JavaScript");

  const examplePage = await context.newPage();
  const exampleErrors = [];
  examplePage.on("pageerror", (error) => exampleErrors.push(error.message));
  await examplePage.goto(`${origin}/web-component/`, { waitUntil: "load" });
  await examplePage.waitForFunction(() => document.querySelectorAll("mathwright-formula").length > 10);
  await examplePage.waitForFunction(() => {
    const elements = Array.from(document.querySelectorAll("mathwright-formula"));
    return elements.filter((element) => element.shadowRoot?.querySelector("svg")).length >= 12;
  }, { timeout: 20000 });
  const exampleState = await examplePage.evaluate(() => {
    const elements = Array.from(document.querySelectorAll("mathwright-formula"));
    return {
      count: elements.length,
      rendered: elements.filter((element) => element.shadowRoot?.querySelector("svg")).length,
      errors: elements.filter((element) => element.hasAttribute("data-error")).length,
      injectedImages: document.querySelectorAll("img").length,
      xss: window.__xss,
    };
  });
  assert.ok(exampleState.count > 10);
  assert.ok(exampleState.rendered >= 12, `expected at least 12 rendered examples, got ${exampleState.rendered}`);
  assert.ok(exampleState.errors >= 1, "error probes show fallback");
  assert.equal(exampleState.injectedImages, 0, "error fallback does not inject HTML");
  assert.equal(exampleState.xss, undefined);
  assert.equal(exampleErrors.length, 0, `example page errors: ${exampleErrors.join(", ")}`);
  await examplePage.screenshot({ path: join(repoRoot, "target", "dev-demos-web-component.png"), fullPage: true });
  ok("internal dev demo page");

  const catalogPage = await context.newPage();
  watch(catalogPage);
  await catalogPage.goto(`${origin}/`, { waitUntil: "load" });
  await catalogPage.waitForSelector("a.card");
  const catalog = await catalogPage.evaluate(() => ({
    cards: Array.from(document.querySelectorAll("a.card")).map((card) => ({
      title: card.querySelector("h2")?.textContent,
      href: card.getAttribute("href"),
    })),
  }));
  assert.deepEqual(catalog.cards.map((card) => card.href), ["web-component/", "render-targets/", "engine-api/", "limits-errors/"]);
  assert.match(catalog.cards[0].title ?? "", /Web component/i);
  assert.equal(await catalogPage.locator("[data-status]").isVisible(), false, "catalog loading message hides after load");
  assert.equal(await catalogPage.locator("[data-catalog]").isVisible(), true, "catalog list is visible after load");
  assert.equal(await catalogPage.locator(".dd-brand").getAttribute("href"), "./", "catalog logo links home");
  await catalogPage.selectOption("#theme-select", "dark");
  assert.equal(await catalogPage.evaluate(() => document.documentElement.dataset.theme), "dark", "theme select applies dark");
  await catalogPage.reload({ waitUntil: "load" });
  await catalogPage.waitForSelector("a.card");
  assert.equal(await catalogPage.locator("#theme-select").inputValue(), "dark", "theme preference persists");
  assert.equal(await catalogPage.evaluate(() => document.documentElement.dataset.theme), "dark", "stored theme applies before load");
  assert.equal(await catalogPage.evaluate(() => localStorage.getItem("starlight-theme")), "dark", "theme uses shared site storage key");
  await catalogPage.selectOption("#theme-select", "system");
  assert.equal(await catalogPage.evaluate(() => document.documentElement.dataset.theme ?? ""), "", "system theme clears explicit override");
  assert.equal(await catalogPage.evaluate(() => localStorage.getItem("starlight-theme")), null, "system theme clears stored preference");
  ok("internal dev demo catalog");

  for (const [name, path, readySelector] of [
    ["render targets probe", "render-targets/", "#svg-preview svg"],
    ["engine API probe", "engine-api/", "#output"],
    ["limits and errors probe", "limits-errors/", "#svg-preview svg"],
  ]) {
    const probePage = await context.newPage();
    watch(probePage);
    await probePage.goto(`${origin}/${path}`, { waitUntil: "load" });
    await probePage.waitForFunction(() => document.querySelector("#status")?.textContent === "ready", { timeout: 20000 });
    await probePage.waitForSelector(readySelector);
    const probe = await probePage.evaluate((selectors) => ({
      status: document.querySelector("#status")?.textContent,
      hasOutput: selectors.every((selector) => Boolean(document.querySelector(selector))),
      brandHref: document.querySelector(".dd-brand")?.getAttribute("href"),
    }), [readySelector]);
    assert.equal(probe.status, "ready");
    assert.equal(probe.hasOutput, true);
    assert.equal(probe.brandHref, "../", "subpage logo links back to dev demos");
    await probePage.close();
    ok(name);
  }

  const brandPage = await context.newPage();
  watch(brandPage);
  await brandPage.goto(`${origin}/render-targets/`, { waitUntil: "load" });
  await brandPage.waitForSelector("#svg-preview svg");
  await Promise.all([
    brandPage.waitForURL(`${origin}/`),
    brandPage.locator(".dd-brand").click(),
  ]);
  await brandPage.waitForSelector("a.card");
  assert.equal(new URL(brandPage.url()).pathname, "/");
  await brandPage.close();
  ok("dev demo topbar returns home");

  const limitsPage = await context.newPage();
  watch(limitsPage);
  await limitsPage.goto(`${origin}/limits-errors/`, { waitUntil: "load" });
  await limitsPage.waitForFunction(() => document.querySelector("#status")?.textContent === "ready", { timeout: 20000 });
  await limitsPage.locator("#limit-error-button").click();
  await limitsPage.waitForFunction(() => document.querySelector("#status")?.dataset.error === "true", { timeout: 20000 });
  const limitError = await limitsPage.evaluate(() => ({
    status: document.querySelector("#status")?.textContent ?? "",
    output: document.querySelector("#output")?.textContent ?? "",
  }));
  assert.match(limitError.status, /resource_limit|limit|input/i);
  assert.match(limitError.output, /"kind"/);
  await limitsPage.close();
  ok("limits error probe");

  assert.deepEqual(errors, [], `page errors: ${errors.join("; ")}`);
  assert.deepEqual(external, [], `external requests: ${external.join(", ")}`);
  ok("no page errors or external requests");
} finally {
  await browser.close();
  await new Promise((resolveServer) => server.close(resolveServer));
  rmSync(ssrDir, { recursive: true, force: true });
}

console.log(`check-element-browser: ${checks} checks passed`);
