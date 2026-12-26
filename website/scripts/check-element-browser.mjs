// @ts-nocheck
// Browser and SSR contract checks for the <mathwright-formula> custom element.
//
// Run after `just web-build`:
//   cd website && npm run check:element

import assert from "node:assert/strict";
import { createServer } from "node:http";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, extname, join, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { chromium } from "playwright";

const websiteRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repoRoot = resolve(websiteRoot, "..");
const pkgRoot = join(repoRoot, "crates", "mathwright-wasm", "pkg");
const elementSource = join(repoRoot, "crates", "mathwright-wasm", "element.js");
const elementTypes = join(repoRoot, "crates", "mathwright-wasm", "element.d.ts");
const examplesRoot = join(repoRoot, "examples");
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

function resolveRequest(pathname) {
  const clean = decodeURIComponent(pathname);
  if (clean === "/fixture.html") return { kind: "text", mime: "text/html; charset=utf-8", content: fixtureHtml };
  if (clean === "/optout.html") return { kind: "text", mime: "text/html; charset=utf-8", content: optOutHtml };
  if (clean === "/pkg/element.js") return { kind: "file", path: elementSource };
  if (clean === "/pkg/element.d.ts") return { kind: "file", path: elementTypes };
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
  return { kind: "file", path: join(examplesRoot, relativePath) };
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
        : resolved.path.startsWith(pkgRoot)
          ? pkgRoot
          : resolved.path.startsWith(fontsRoot)
            ? fontsRoot
            : examplesRoot;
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
      events: window.__events.map((event) => ({ type: event.type, format: event.detail.format, display: event.detail.display, svgLength: event.detail.svg?.length })),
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
  await examplePage.screenshot({ path: join(repoRoot, "target", "examples-web-component.png"), fullPage: true });
  ok("internal example page");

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
  assert.ok(catalog.cards.length >= 1);
  assert.equal(catalog.cards[0].href, "web-component/");
  assert.match(catalog.cards[0].title ?? "", /Web component/i);
  ok("internal examples catalog");

  assert.deepEqual(errors, [], `page errors: ${errors.join("; ")}`);
  assert.deepEqual(external, [], `external requests: ${external.join(", ")}`);
  ok("no page errors or external requests");
} finally {
  await browser.close();
  await new Promise((resolveServer) => server.close(resolveServer));
}

console.log(`check-element-browser: ${checks} checks passed`);
