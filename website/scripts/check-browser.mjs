import assert from "node:assert/strict";
import { createServer } from "node:http";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, extname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const websiteRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const distRoot = resolve(websiteRoot, "dist");

function normalizeBase(value) {
  const trimmed = value.trim();
  if (!trimmed) return "/mathwright/";
  const withSlash = trimmed.startsWith("/") ? trimmed : `/${trimmed}`;
  return withSlash.endsWith("/") ? withSlash : `${withSlash}/`;
}

function configuredBase() {
  if (process.env.SITE_BASE) return normalizeBase(process.env.SITE_BASE);
  const config = readFileSync(join(websiteRoot, "astro.config.mjs"), "utf8");
  const match = config.match(/SITE_BASE\s*\?\?\s*["']([^"']+)["']/);
  return normalizeBase(match?.[1] ?? "/mathwright/");
}

const base = configuredBase();
const mime = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".webp": "image/webp",
  ".woff2": "font/woff2",
  ".otf": "font/otf",
  ".wasm": "application/wasm",
  ".xml": "application/xml",
  ".txt": "text/plain; charset=utf-8",
  ".pdf": "application/pdf",
  ".map": "application/json; charset=utf-8",
};

function startServer() {
  return new Promise((resolveServer, reject) => {
    const server = createServer((req, res) => {
      try {
        const requestUrl = new URL(req.url ?? "/", "http://127.0.0.1");
        const pathname = decodeURIComponent(requestUrl.pathname);
        if (!pathname.startsWith(base)) {
          res.writeHead(404, { "content-type": "text/plain" });
          res.end("not found");
          return;
        }
        let relative = pathname.slice(base.length);
        if (!relative || relative.endsWith("/")) relative += "index.html";
        const target = resolve(distRoot, relative);
        if (!target.startsWith(distRoot + sep) || !existsSync(target) || statSync(target).isDirectory()) {
          const notFound = join(distRoot, "404.html");
          res.writeHead(404, { "content-type": "text/html; charset=utf-8" });
          res.end(existsSync(notFound) ? readFileSync(notFound) : "not found");
          return;
        }
        res.writeHead(200, { "content-type": mime[extname(target)] ?? "application/octet-stream" });
        res.end(readFileSync(target));
      } catch (error) {
        res.writeHead(500, { "content-type": "text/plain" });
        res.end(String(error));
      }
    });
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      resolveServer({ server, origin: `http://127.0.0.1:${address.port}${base}` });
    });
  });
}

const { server, origin } = await startServer();
const browser = await chromium.launch({ headless: true });
let checks = 0;

function urlFor(route) {
  return `${origin}${route.replace(/^\/+/, "")}`;
}

async function pageCheck(context, route, fn, { expectStatus = 200, allowConsoleErrors = false, skipFonts = false } = {}) {
  const page = await context.newPage();
  const errors = [];
  const external = [];
  page.on("pageerror", (error) => errors.push(`pageerror: ${error.message}`));
  page.on("console", (message) => {
    if (message.type() !== "error") return;
    const text = message.text();
    if (allowConsoleErrors && /Failed to load resource:.*404/.test(text)) return;
    errors.push(`console: ${text}`);
  });
  page.on("request", (request) => {
    const url = new URL(request.url());
    if ((url.protocol === "http:" || url.protocol === "https:") && url.hostname !== "127.0.0.1" && url.hostname !== "localhost") {
      external.push(request.url());
    }
  });
  const response = await page.goto(urlFor(route), { waitUntil: "load" });
  assert.equal(response?.status(), expectStatus, `${route}: unexpected HTTP status`);
  if (!skipFonts) await page.evaluate(() => document.fonts.ready);
  await fn(page, route);
  assert.deepEqual(errors, [], `${route}: page errors`);
  assert.deepEqual(external, [], `${route}: external runtime requests`);
  await page.close();
  checks += 1;
  console.log(`ok ${route}`);
}

async function assertNoOverflow(page, label) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.ok(overflow <= 0, `${label}: horizontal overflow ${overflow}px`);
}

function rightmost(rects) {
  return rects.reduce((best, item) => (item.right > best.right ? item : best), rects[0]);
}

try {
  const desktop = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: "light" });

  await pageCheck(desktop, "", async (page) => {
    await page.waitForSelector(".mw-head");
    await page.waitForSelector("[data-hero-render] svg");
    assert.equal(await page.locator(".mw-proof").count(), 0, "proof stats strip should stay removed");
    const header = await page.evaluate(() => ({
      brand: document.querySelector(".mw-brand__name")?.textContent,
      nav: Array.from(document.querySelectorAll(".mw-nav a")).map((a) => a.textContent?.trim()),
      tabs: Array.from(document.querySelectorAll(".mw-tools .mw-lang-tabs a")).map((a) => ({
        text: a.textContent?.trim(),
        current: a.getAttribute("aria-current"),
      })),
      tools: Array.from(document.querySelectorAll(".mw-tools > *"))
        .filter((el) => !(el instanceof HTMLScriptElement))
        .map((el) => ({ cls: el.className, right: Math.round(el.getBoundingClientRect().right) })),
      examplesHref: document.querySelector(".mw-specimens__foot a")?.getAttribute("href"),
      quickLinks: Array.from(document.querySelectorAll(".mw-quick__links a")).map((a) => a.getAttribute("href")),
      cardLinks: Array.from(document.querySelectorAll(".mw-core-card__action")).map((a) => a.getAttribute("href")),
      platformGroups: Array.from(document.querySelectorAll("#platforms [data-platform-legend]")).map((legend) => ({
        title: legend.querySelector(".mw-platform-legend__label")?.textContent?.trim(),
        count: Number(legend.querySelector(".mw-platform-legend__count")?.textContent?.trim()),
      })),
      platformCards: document.querySelectorAll("#platforms .mw-platform").length,
      platformIcons: document.querySelectorAll("#platforms .mw-platform__icon svg").length,
      platformTitles: document.querySelectorAll("#platforms .mw-platform__heading .mw-platform__name").length,
      platformSubtitles: document.querySelectorAll("#platforms .mw-platform__heading .mw-platform__group").length,
      platformColumns: getComputedStyle(document.querySelector("#platforms .mw-platform-grid")).gridTemplateColumns.split(" ").length,
      platformHrefs: Array.from(document.querySelectorAll("#platforms .mw-platform")).map((a) => a.getAttribute("href")),
      sectionOrder: Array.from(document.querySelectorAll("main > section[id]")).map((section) => section.id),
      heroFormats: Array.from(document.querySelectorAll(".mw-format-switch button")).map((button) => button.textContent?.trim()),
      specimens: document.querySelectorAll("#specimens .mw-specimen").length,
      specimenSpotlights: document.querySelectorAll("#specimens .mw-specimen.is-active").length,
      specimenHighlightTokens: document.querySelectorAll(".mw-specimen__source .astro-code span[style*='color']").length,
      specimenTabs: Array.from(document.querySelectorAll("#specimens [data-specimen-tab]")).map((tab) => tab.textContent?.trim()),
      specimenSelected: document.querySelector("#specimens [data-specimen-tab][aria-selected='true']")?.textContent?.trim(),
      visibleSpecimens: document.querySelectorAll("#specimens [data-specimen-panel]:not([hidden]) .mw-specimen").length,
      visibleBadges: Array.from(document.querySelectorAll("#specimens [data-specimen-panel]:not([hidden]) .mw-specimen__badge")).map((badge) => badge.textContent?.trim()),
    }));
    assert.equal(header.brand, "Mathwright");
    assert.equal(header.specimens, 24, "specimen gallery should render six examples in each of four input languages");
    assert.equal(header.visibleSpecimens, 6, "specimen gallery should show six cards per input language");
    assert.deepEqual(header.specimenTabs, ["TeX", "Typst", "UnicodeMath", "MathML"]);
    assert.equal(header.specimenSelected, "TeX");
    assert.deepEqual(header.visibleBadges, ["TeX", "TeX", "TeX", "TeX", "TeX", "TeX"]);
    assert.equal(header.specimenSpotlights, 0, "specimen gallery must not run an automatic spotlight");
    assert.ok(header.specimenHighlightTokens > 0, "specimen TeX source should be syntax highlighted");
    assert.deepEqual(header.heroFormats, ["TeX", "Typst"]);
    assert.deepEqual(header.nav, ["Home", "Docs", "Examples", "Playground"]);
    assert.deepEqual(header.tabs.map((tab) => tab.text), ["EN", "RU"]);
    assert.equal(header.tabs[0].current, "page");
    assert.equal(rightmost(header.tools).cls, "mw-gh-link", "GitHub must be the rightmost header control");
    assert.equal(header.examplesHref, `${base}docs/examples/`);
    assert.ok(header.quickLinks.includes(`${base}docs/explanation/platform-adapters/`));
    assert.ok(header.quickLinks.includes(`${base}docs/how-to/use-mathwright-from-agents/`));
    assert.equal(header.cardLinks[0], `${base}docs/reference/input-formats/`);
    assert.equal(header.cardLinks[1], `${base}docs/explanation/math-fonts-and-layout/`);
    assert.equal(header.cardLinks[2], `${base}docs/explanation/determinism-and-performance/`);
    assert.equal(header.cardLinks[3], `${base}docs/explanation/rendering-targets/`);
    assert.deepEqual(header.sectionOrder, ["specimens", "core", "platforms", "start"]);
    assert.deepEqual(header.platformGroups, [
      { title: "Native", count: 6 },
      { title: "Web & Node", count: 3 },
      { title: "Tools & agents", count: 3 },
    ]);
    assert.equal(header.platformCards, 12);
    assert.equal(header.platformIcons, 12, "every platform card should carry an SVG icon");
    assert.equal(header.platformTitles, 12, "every platform card should lead with its name beside the icon");
    assert.equal(header.platformSubtitles, 12, "every platform card should show its category subtitle under the name");
    assert.equal(header.platformColumns, 4, "desktop platform cards should form a balanced four-column grid");
    assert.equal(header.platformHrefs.length, 12);
    assert.ok(header.platformHrefs.every((href) => href?.startsWith(base) && href.includes("/docs/")));
    const before = await page.locator("[data-hero-render] svg").boundingBox();
    await page.click("[data-hero-run]");
    await page.waitForFunction(() => document.querySelector("[data-hero-status]")?.getAttribute("data-state") === "ready");
    const after = await page.locator("[data-hero-render] svg").boundingBox();
    assert.ok(before && after, "hero SVG missing");
    assert.ok(Math.abs(before.width - after.width) < 1 && Math.abs(before.height - after.height) < 1, "hero formula size changed in live mode");
    const initialHighlight = await page.evaluate(() => ({
      commands: Array.from(document.querySelectorAll("[data-hero-highlight] .tok-command")).map((el) => el.textContent),
      text: document.querySelector("[data-hero-highlight]")?.textContent,
      value: document.querySelector("[data-hero-source]")?.value,
    }));
    assert.ok(initialHighlight.commands.includes("\\frac") && initialHighlight.commands.includes("\\sqrt"), "hero TeX input should highlight commands");
    assert.equal(initialHighlight.text, initialHighlight.value, "hero highlight overlay should match the textarea text");
    await page.fill("[data-hero-source]", "\\sqrt{x} + y");
    await page.waitForFunction(() => document.querySelector("[data-hero-highlight]")?.textContent === "\\sqrt{x} + y");
    assert.deepEqual(
      await page.evaluate(() => Array.from(document.querySelectorAll("[data-hero-highlight] .tok-command")).map((el) => el.textContent)),
      ["\\sqrt"],
      "hero highlight should update while typing",
    );
    const longSource = Array.from({ length: 12 }, (_, index) => `\\frac{a_{${index}}+b}{c} = \\sqrt{x^2 + y_${index}}`).join("\n");
    await page.fill("[data-hero-source]", longSource);
    await page.waitForFunction(
      (value) => document.querySelector("[data-hero-highlight]")?.textContent === value,
      longSource,
    );
    const scrollSync = await page.evaluate(() => {
      const textarea = document.querySelector("[data-hero-source]");
      const highlight = document.querySelector(".mw-editor__highlight");
      textarea.scrollTop = 42;
      textarea.dispatchEvent(new Event("scroll"));
      return {
        textareaScroll: textarea.scrollTop,
        highlightScroll: highlight.scrollTop,
        textareaWidth: textarea.clientWidth,
        highlightWidth: highlight.clientWidth,
        textareaText: textarea.value,
        highlightText: highlight.textContent,
      };
    });
    assert.ok(scrollSync.textareaScroll > 0, "long hero input should overflow the textarea");
    assert.equal(scrollSync.highlightScroll, scrollSync.textareaScroll, "hero highlight scroll should follow the textarea");
    assert.ok(Math.abs(scrollSync.textareaWidth - scrollSync.highlightWidth) <= 1, "hero highlight overlay should match the textarea width");
    assert.equal(scrollSync.highlightText, scrollSync.textareaText, "long hero highlight should match the textarea text");
    await page.click('[data-hero-format="typst-math"]');
    await page.fill("[data-hero-source]", "#left( a + b ) // note");
    await page.waitForFunction(() => document.querySelector("[data-hero-highlight] .tok-command")?.textContent === "#left");
    const typstHighlight = await page.evaluate(() => ({
      commands: Array.from(document.querySelectorAll("[data-hero-highlight] .tok-command")).map((el) => el.textContent),
      comments: Array.from(document.querySelectorAll("[data-hero-highlight] .tok-comment")).map((el) => el.textContent),
    }));
    assert.deepEqual(typstHighlight.commands, ["#left"]);
    assert.deepEqual(typstHighlight.comments, ["// note"]);
    await page.click('[data-hero-format="tex"]');
    await page.fill("[data-hero-source]", "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}");
    await page.waitForFunction(() => document.querySelector("[data-hero-metrics]")?.textContent?.trim() === "8.10 × 1.90 em");

    assert.ok(
      await page.locator(".mw-action .mw-action__icon svg, .mw-core-card__action .mw-action__icon svg").count() >= 8,
      "landing action links should use the designed arrow pattern",
    );
    await page.click("#specimens [data-specimen-tab='mathml']");
    const specimenSwitch = await page.evaluate(() => ({
      selected: document.querySelector("#specimens [data-specimen-tab][aria-selected='true']")?.textContent?.trim(),
      visible: document.querySelectorAll("#specimens [data-specimen-panel]:not([hidden]) .mw-specimen").length,
      visiblePanels: document.querySelectorAll("#specimens [data-specimen-panel]:not([hidden])").length,
      hiddenPanels: document.querySelectorAll("#specimens [data-specimen-panel][hidden]").length,
      badges: Array.from(document.querySelectorAll("#specimens [data-specimen-panel]:not([hidden]) .mw-specimen__badge")).map((badge) => badge.textContent?.trim()),
    }));
    assert.equal(specimenSwitch.selected, "MathML");
    assert.equal(specimenSwitch.visible, 6);
    assert.equal(specimenSwitch.visiblePanels, 1);
    assert.equal(specimenSwitch.hiddenPanels, 3);
    assert.ok(specimenSwitch.badges.every((badge) => badge === "MathML"), "visible specimens should report the active input language");
    await page.click("#specimens [data-specimen-tab='tex']");
    assert.equal(await page.locator("[data-pipeline]").count(), 0, "pipeline diagram belongs to the architecture docs, not the landing");

    const cta = page.locator(".mw-actions .mw-btn--primary");
    assert.equal(await cta.count(), 1, "landing should expose one primary Playground CTA");
    await cta.hover();
    await page.waitForTimeout(260);
    const ctaHover = await cta.evaluate((el) => {
      const style = getComputedStyle(el);
      const before = getComputedStyle(el, "::before");
      return {
        fill: before.backgroundColor,
        background: style.backgroundColor,
        color: style.color,
        border: style.borderColor,
        shadow: style.boxShadow,
        transform: style.transform,
      };
    });
    assert.equal(ctaHover.fill, "rgb(27, 75, 196)", "primary CTA hover should wipe with the darker cobalt accent");
    assert.equal(ctaHover.background, "rgb(27, 75, 196)");
    assert.equal(ctaHover.color, "rgb(255, 255, 255)", "primary CTA should keep white text on hover");
    assert.equal(ctaHover.border, "rgb(27, 75, 196)");
    assert.equal(ctaHover.shadow, "rgb(17, 16, 13) 6px 6px 0px 0px", "hover shadow should step up to 6px ink");
    assert.equal(ctaHover.transform, "matrix(1, 0, 0, 1, -2, -2)");

    const copyButton = page.locator("#quick-tabs [data-code-copy]");
    const copyGeometry = await copyButton.evaluate((el) => {
      const style = getComputedStyle(el);
      const body = el.closest(".mw-code__body").getBoundingClientRect();
      const rect = el.getBoundingClientRect();
      const tab = document.querySelector("#quick-tabs [data-code-tab]").getBoundingClientRect();
      return {
        insideBody: el.parentElement?.className,
        position: style.position,
        top: Math.round(rect.top - body.top),
        right: Math.round(body.right - rect.right),
        height: Math.round(rect.height),
        shadow: style.boxShadow,
        background: style.backgroundColor,
        tabHeight: Math.round(tab.height),
        icon: getComputedStyle(el.querySelector(".mw-code__copy-icon-copy")).display,
        label: el.innerText.trim(),
      };
    });
    assert.equal(copyGeometry.insideBody, "mw-code__body");
    assert.equal(copyGeometry.position, "absolute");
    assert.equal(copyGeometry.top, 10);
    assert.equal(copyGeometry.right, 10);
    assert.equal(copyGeometry.height, 30);
    assert.equal(copyGeometry.icon, "block", "copy button should show its copy icon");
    assert.equal(copyGeometry.shadow, "rgb(17, 16, 13) 2px 2px 0px 0px");
    assert.notEqual(copyGeometry.background, "rgba(0, 0, 0, 0)", "copy button should be a raised surface, not a flat tab");
    assert.equal(copyGeometry.tabHeight, 45);
    assert.match(copyGeometry.label, /Copy/i);
    await page.locator("#quick-tabs [data-code-tab][aria-selected='true']").focus();
    for (let step = 0; step < 4; step += 1) {
      if (await copyButton.evaluate((el) => document.activeElement === el)) break;
      await page.keyboard.press("Tab");
    }
    const copyFocus = await copyButton.evaluate((el) => {
      const style = getComputedStyle(el);
      return {
        active: document.activeElement === el,
        visible: el.matches(":focus-visible"),
        outlineWidth: style.outlineWidth,
        outlineStyle: style.outlineStyle,
        outlineColor: style.outlineColor,
      };
    });
    assert.equal(copyFocus.active, true, "keyboard Tab should reach the copy button");
    assert.equal(copyFocus.visible, true, "copy button should expose keyboard focus");
    assert.equal(copyFocus.outlineWidth, "2px");
    assert.equal(copyFocus.outlineStyle, "solid");
    assert.equal(copyFocus.outlineColor, "rgb(37, 99, 235)");
    await copyButton.click();
    await page.waitForFunction(() => document.querySelector("#quick-tabs [data-code-copy]")?.dataset.copied === "true");
    await page.waitForTimeout(220);
    const copyState = await copyButton.evaluate((el) => ({
      label: el.innerText.trim(),
      aria: el.getAttribute("aria-label"),
      title: el.getAttribute("title"),
      check: getComputedStyle(el.querySelector(".mw-code__copy-icon-check")).display,
      copy: getComputedStyle(el.querySelector(".mw-code__copy-icon-copy")).display,
      background: getComputedStyle(el).backgroundColor,
    }));
    assert.match(copyState.label, /Copied/i);
    assert.equal(copyState.aria, "Copied");
    assert.equal(copyState.title, "Copied");
    assert.equal(copyState.check, "block");
    assert.equal(copyState.copy, "none");
    assert.equal(copyState.background, "rgb(37, 99, 235)");
    await page.waitForFunction(() => !document.querySelector("#quick-tabs [data-code-copy]")?.dataset.copied, null, { timeout: 2500 });
    const copyReset = await copyButton.evaluate((el) => ({
      label: el.innerText.trim(),
      aria: el.getAttribute("aria-label"),
      title: el.getAttribute("title"),
    }));
    assert.match(copyReset.label, /Copy/i);
    assert.equal(copyReset.aria, "Copy");
    assert.equal(copyReset.title, "Copy");

    await assertNoOverflow(page, "/");
  });

  await pageCheck(desktop, "/ru/", async (page) => {
    await page.waitForSelector(".mw-head");
    const info = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      h1: document.querySelector("h1")?.textContent?.replace(/\s+/g, " ").trim(),
      current: document.querySelector(".mw-tools .mw-lang-tabs a[aria-current='page']")?.textContent?.trim(),
      cardLinks: Array.from(document.querySelectorAll(".mw-core-card__action")).map((a) => a.getAttribute("href")),
      platformGroups: Array.from(document.querySelectorAll("#platforms [data-platform-legend]")).map((legend) => ({
        title: legend.querySelector(".mw-platform-legend__label")?.textContent?.trim(),
        count: Number(legend.querySelector(".mw-platform-legend__count")?.textContent?.trim()),
      })),
      platformIcons: document.querySelectorAll("#platforms .mw-platform__icon svg").length,
      platformHrefs: Array.from(document.querySelectorAll("#platforms .mw-platform")).map((a) => a.getAttribute("href")),
      quickTabs: Array.from(document.querySelectorAll("#quick-tabs [data-code-tab]")).map((tab) => tab.textContent?.trim()),
    }));
    assert.equal(info.lang, "ru");
    assert.match(info.h1 ?? "", /Наберите формулу один раз/);
    assert.equal(info.current, "RU");
    assert.equal(info.cardLinks[1], `${base}ru/docs/explanation/math-fonts-and-layout/`);
    assert.equal(info.cardLinks[2], `${base}ru/docs/explanation/determinism-and-performance/`);
    assert.equal(info.cardLinks[3], `${base}ru/docs/explanation/rendering-targets/`);
    assert.deepEqual(info.platformGroups, [
      { title: "Нативные", count: 6 },
      { title: "Web и Node", count: 3 },
      { title: "Инструменты и агенты", count: 3 },
    ]);
    assert.equal(info.platformIcons, 12, "Russian platform cards should carry twelve SVG icons");
    assert.equal(info.platformHrefs.length, 12);
    assert.ok(info.platformHrefs.every((href) => href?.startsWith(`${base}ru/`) && href.includes("/docs/")));
    assert.deepEqual(info.quickTabs, ["CLI", "Rust", "Node", "C++", "Браузер"]);
    await assertNoOverflow(page, "/ru/");
  });

  await pageCheck(desktop, "/docs/", async (page) => {
    await page.waitForSelector(".header");
    await page.waitForSelector(".mw-doc-card");
    const header = await page.evaluate(() => ({
      selects: document.querySelectorAll(".header select").length,
      langTabs: document.querySelectorAll(".header .mw-lang-tabs a").length,
      theme: document.querySelectorAll(".header .mw-theme-toggle").length,
      github: document.querySelectorAll(".header .mw-gh-link").length,
      search: document.querySelectorAll(".header .mw-head__search button[data-open-modal]").length,
      nav: Array.from(document.querySelectorAll(".header .mw-nav a")).map((a) => ({
        text: a.textContent?.trim(),
        current: a.getAttribute("aria-current"),
      })),
      tools: Array.from(document.querySelectorAll(".header .mw-tools > *"))
        .filter((el) => !(el instanceof HTMLScriptElement))
        .map((el) => ({ cls: el.className, right: Math.round(el.getBoundingClientRect().right) })),
      cards: document.querySelectorAll(".mw-doc-card").length,
      taskLinks: Array.from(document.querySelectorAll(".sl-markdown-content a")).map((a) => a.getAttribute("href")),
    }));
    assert.equal(header.selects, 0, "docs header should not use native select controls");
    assert.equal(header.langTabs, 2);
    assert.equal(header.theme, 1);
    assert.equal(header.github, 1);
    assert.equal(header.search, 1);
    assert.deepEqual(header.nav, [
      { text: "Home", current: null },
      { text: "Docs", current: "page" },
      { text: "Examples", current: null },
      { text: "Playground", current: null },
    ]);
    assert.ok(rightmost(header.tools).cls.includes("mw-gh-link"), "docs GitHub control must be rightmost");
    assert.ok(header.cards >= 6);
    for (const task of ["how-to/export-pdf/", "how-to/use-mathwright-from-agents/", "explanation/platform-adapters/"]) {
      assert.ok(header.taskLinks.includes(task), `docs overview is missing task link ${task}`);
    }
    await page.click(".mw-head__search button[data-open-modal]");
    await page.waitForFunction(() => document.querySelector("site-search dialog")?.open);
    await page.keyboard.press("Escape");
    await assertNoOverflow(page, "/docs/");

    const motion = await page.evaluate(() => ({
      pane: getComputedStyle(document.querySelector("#starlight__sidebar")).transitionDuration,
      right: getComputedStyle(document.querySelector(".right-sidebar-container")).transitionDuration,
      nav: getComputedStyle(document.querySelector("#starlight__sidebar ul.top-level")).transitionDuration,
      toggle: getComputedStyle(document.querySelector("[data-mw-sidebar-toggle]")).transitionDuration,
    }));
    assert.match(motion.pane, /0\.3s/, "sidebar rail width should transition, not snap");
    assert.match(motion.right, /0\.3s/, "right sidebar should collapse by width, not display:none");
    assert.match(motion.nav, /0\.2s/, "navigation links should fade and slide out");
    assert.match(motion.toggle, /0\.18s/, "toggle should morph in timed steps");
    const sidebarState = () => page.evaluate(() => {
      const pane = document.querySelector("#starlight__sidebar");
      const paneRect = pane.getBoundingClientRect();
      const button = document.querySelector("[data-mw-sidebar-toggle]");
      const frame = document.querySelector(".main-frame");
      const buttonRect = button?.getBoundingClientRect();
      const iconRect = document.querySelector(".mw-sidebar-toggle__icon")?.getBoundingClientRect();
      const railLabel = document.querySelector(".mw-sidebar-rail-label");
      const railLabelRect = railLabel?.getBoundingClientRect();
      const nav = document.querySelector("#starlight__sidebar ul.top-level");
      const right = document.querySelector(".right-sidebar-container");
      const rightStyle = getComputedStyle(right);
      const buttonStyle = button ? getComputedStyle(button, "::after") : null;
      return {
        paneWidth: Math.round(paneRect.width),
        paneHeight: Math.round(paneRect.height),
        padStart: Number.parseFloat(getComputedStyle(frame).paddingInlineStart),
        expanded: button?.getAttribute("aria-expanded"),
        label: button?.getAttribute("aria-label"),
        listed: document.querySelectorAll("#starlight__sidebar .sidebar-content a").length,
        buttonWidth: Math.round(buttonRect?.width ?? 0),
        buttonHeight: Math.round(buttonRect?.height ?? 0),
        iconBottom: iconRect ? Math.round(iconRect.bottom) : 0,
        railLabelTop: railLabelRect ? Math.round(railLabelRect.top) : 0,
        railLabelVisibility: getComputedStyle(railLabel).visibility,
        railLabelOpacity: Number(getComputedStyle(railLabel).opacity),
        navVisibility: getComputedStyle(nav).visibility,
        rightDisplay: rightStyle.display,
        rightVisibility: rightStyle.visibility,
        rightWidth: Math.round(right.getBoundingClientRect().width),
        rightOpacity: Number(rightStyle.opacity),
        toggleSurface: Number(buttonStyle?.opacity ?? 0),
      };
    });
    const expandedSidebar = await sidebarState();
    assert.ok(expandedSidebar.paneWidth >= 280, "desktop sidebar should start expanded");
    assert.equal(expandedSidebar.expanded, "true");
    assert.equal(expandedSidebar.label, "Collapse navigation");
    assert.equal(expandedSidebar.navVisibility, "visible");
    assert.equal(expandedSidebar.railLabelVisibility, "hidden");
    assert.equal(expandedSidebar.toggleSurface, 1);
    assert.ok(expandedSidebar.rightWidth > 0);
    await page.click("[data-mw-sidebar-toggle]");
    await page.waitForFunction(() => {
      const pane = document.querySelector("#starlight__sidebar");
      const button = document.querySelector("[data-mw-sidebar-toggle]");
      const nav = document.querySelector("#starlight__sidebar ul.top-level");
      const right = document.querySelector(".right-sidebar-container");
      const paneRect = pane.getBoundingClientRect();
      const buttonRect = button.getBoundingClientRect();
      return (
        Math.round(paneRect.width) === 48 &&
        Math.round(buttonRect.width) >= 46 &&
        Math.round(buttonRect.height) >= Math.round(paneRect.height) - 2 &&
        getComputedStyle(nav).visibility === "hidden" &&
        getComputedStyle(right).visibility === "hidden" &&
        Number(getComputedStyle(right).opacity) === 0 &&
        Number(getComputedStyle(button, "::after").opacity) === 0
      );
    }, null, { timeout: 2000 });
    const collapsedSidebar = await sidebarState();
    assert.equal(collapsedSidebar.paneWidth, 48, "collapsed sidebar should become a narrow rail");
    assert.equal(collapsedSidebar.padStart, 48, "content padding should follow the collapsed rail");
    assert.ok(
      collapsedSidebar.buttonWidth >= collapsedSidebar.paneWidth - 2,
      "the whole collapsed rail should be the expand button",
    );
    assert.ok(
      collapsedSidebar.buttonHeight >= collapsedSidebar.paneHeight - 2,
      "collapsed expand button should fill the rail height",
    );
    assert.ok(
      collapsedSidebar.railLabelTop > collapsedSidebar.iconBottom,
      "collapsed rail label must sit below the icon without overlapping it",
    );
    assert.equal(collapsedSidebar.expanded, "false");
    assert.equal(collapsedSidebar.label, "Expand navigation");
    assert.equal(collapsedSidebar.navVisibility, "hidden", "collapsed navigation should leave the tab order");
    assert.equal(collapsedSidebar.railLabelVisibility, "visible");
    assert.equal(collapsedSidebar.toggleSurface, 0, "square toggle surface should fade before the rail grows");
    assert.equal(collapsedSidebar.rightDisplay, "block", "right sidebar should keep its box for a real width transition");
    assert.equal(collapsedSidebar.rightVisibility, "hidden");
    assert.equal(collapsedSidebar.rightWidth, 0);
    assert.equal(collapsedSidebar.rightOpacity, 0);
    const closeMotion = await page.evaluate(() => ({
      pane: getComputedStyle(document.querySelector("#starlight__sidebar")).transitionDuration,
      main: getComputedStyle(document.querySelector(".main-pane")).transitionDuration,
      right: getComputedStyle(document.querySelector(".right-sidebar-container")).transitionDuration,
    }));
    assert.match(closeMotion.pane, /0\.28s/, "collapsing rail should keep the faster close curve");
    assert.match(closeMotion.main, /0\.28s/, "collapsing reading pane should follow the close curve");
    assert.match(closeMotion.right, /0\.28s/, "collapsing outline should follow the close curve");
    assert.equal(await page.evaluate(() => localStorage.getItem("mw-sidebar-collapsed")), "1");
    await assertNoOverflow(page, "/docs/");
    const railBox = await page.locator("#starlight__sidebar").boundingBox();
    assert.ok(railBox, "collapsed rail should have a bounding box");
    await page.mouse.click(railBox.x + railBox.width / 2, railBox.y + railBox.height - 40);
    await page.waitForFunction(() => {
      const pane = document.querySelector("#starlight__sidebar");
      const nav = document.querySelector("#starlight__sidebar ul.top-level");
      const rail = document.querySelector(".mw-sidebar-rail-label");
      const right = document.querySelector(".right-sidebar-container");
      return (
        Math.round(pane.getBoundingClientRect().width) >= 280 &&
        getComputedStyle(nav).visibility === "visible" &&
        Number(getComputedStyle(nav).opacity) === 1 &&
        getComputedStyle(rail).visibility === "hidden" &&
        getComputedStyle(right).visibility === "visible" &&
        Number(getComputedStyle(right).opacity) === 1 &&
        right.getBoundingClientRect().width > 0
      );
    }, null, { timeout: 2000 });
    const restoredSidebar = await sidebarState();
    assert.ok(restoredSidebar.paneWidth >= 280, "expanded sidebar should return to full width");
    assert.equal(restoredSidebar.expanded, "true");
    assert.equal(restoredSidebar.navVisibility, "visible");
    assert.equal(restoredSidebar.railLabelVisibility, "hidden");
    assert.equal(restoredSidebar.rightVisibility, "visible");
    assert.ok(restoredSidebar.rightWidth > 0);
    assert.ok(restoredSidebar.rightOpacity === 1);
    await page.evaluate(() => localStorage.removeItem("mw-sidebar-collapsed"));
  });

  await pageCheck(desktop, "/docs/how-to/use-the-cli/", async (page) => {
    await page.waitForSelector(".mw-formula img");
    const data = await page.evaluate(() => ({
      images: Array.from(document.querySelectorAll(".mw-formula img")).map((img) => ({
        complete: img.complete,
        width: img.naturalWidth,
      })),
      pagination: document.querySelectorAll(".mw-doc-pagination__link").length,
    }));
    assert.ok(data.images.length > 0 && data.images.every((img) => img.complete && img.width > 0), "formula images failed to load");
    assert.ok(data.pagination >= 1, "docs pagination missing");
    await assertNoOverflow(page, "/docs/how-to/use-the-cli/");

    const focusState = () => page.evaluate(() => {
      const right = document.querySelector(".right-sidebar-container");
      const rightStyle = getComputedStyle(right);
      const rail = document.querySelector(".mw-sidebar-rail-label");
      const railStyle = getComputedStyle(rail);
      const head = document.querySelector(".mw-sidebar-head-label");
      const headStyle = getComputedStyle(head);
      const visible = (style) => style.visibility !== "hidden" && Number(style.opacity) > 0.5;
      return {
        outlineVisible:
          rightStyle.display !== "none" &&
          rightStyle.visibility !== "hidden" &&
          Number(rightStyle.opacity) > 0.01 &&
          right.getBoundingClientRect().width > 0,
        outlineLinks: document.querySelectorAll(".right-sidebar-container a[href^='#']").length,
        label: rail?.textContent?.trim(),
        labelVisible: visible(railStyle),
        headLabel: head?.textContent?.trim(),
        headLabelVisible: visible(headStyle),
        mainWidth: Math.round(document.querySelector(".main-pane").getBoundingClientRect().width),
      };
    });
    const expandedFocus = await focusState();
    assert.equal(expandedFocus.outlineVisible, true, "expanded docs should show the outline");
    assert.ok(expandedFocus.outlineLinks >= 3, "expanded docs outline should list headings");
    assert.equal(expandedFocus.label, "Navigation");
    assert.equal(expandedFocus.labelVisible, false);
    assert.equal(expandedFocus.headLabel, "Navigation");
    assert.equal(expandedFocus.headLabelVisible, true);
    await page.click("[data-mw-sidebar-toggle]");
    await page.waitForFunction(() => {
      const right = document.querySelector(".right-sidebar-container");
      const rail = document.querySelector(".mw-sidebar-rail-label");
      return (
        Math.round(document.querySelector("#starlight__sidebar").getBoundingClientRect().width) === 48 &&
        getComputedStyle(right).visibility === "hidden" &&
        getComputedStyle(rail).visibility === "visible" &&
        Number(getComputedStyle(rail).opacity) === 1
      );
    }, null, { timeout: 2000 });
    const collapsedFocus = await focusState();
    assert.equal(collapsedFocus.outlineVisible, false, "collapsed navigation should hide the outline");
    assert.equal(collapsedFocus.labelVisible, true, "collapsed rail should show its vertical label");
    assert.equal(collapsedFocus.headLabelVisible, false, "collapsed rail should hide the horizontal header label");
    assert.ok(collapsedFocus.mainWidth > expandedFocus.mainWidth, "collapsed navigation should widen the reading pane");
    await assertNoOverflow(page, "/docs/how-to/use-the-cli/");
    await page.click("[data-mw-sidebar-toggle]");
    await page.waitForFunction(() => {
      const nav = document.querySelector("#starlight__sidebar ul.top-level");
      const rail = document.querySelector(".mw-sidebar-rail-label");
      return (
        Math.round(document.querySelector("#starlight__sidebar").getBoundingClientRect().width) >= 280 &&
        getComputedStyle(nav).visibility === "visible" &&
        Number(getComputedStyle(nav).opacity) === 1 &&
        getComputedStyle(rail).visibility === "hidden" &&
        Number(getComputedStyle(rail).opacity) === 0
      );
    }, null, { timeout: 2000 });
    await page.evaluate(() => localStorage.removeItem("mw-sidebar-collapsed"));
  });

  await pageCheck(desktop, "/docs/how-to/use-desktop-viewer/", async (page) => {
    await page.waitForSelector(".mw-shot img");
    const data = await page.evaluate(() => ({
      images: Array.from(document.querySelectorAll(".mw-shot img")).map((img) => ({
        complete: img.complete,
        width: img.naturalWidth,
      })),
      text: document.querySelector(".sl-markdown-content")?.textContent ?? "",
    }));
    assert.ok(data.images.length >= 3, "desktop viewer docs should show a full screenshot and component crops");
    assert.ok(data.images.every((img) => img.complete && img.width > 0), "desktop viewer screenshots failed to load");
    assert.match(data.text, /syntax highlighting/, "desktop viewer docs should document syntax highlighting");
    await assertNoOverflow(page, "/docs/how-to/use-desktop-viewer/");
  });

  await pageCheck(desktop, "/docs/explanation/platform-adapters/", async (page) => {
    await page.waitForSelector(".mw-native-showcase .mw-phone");
    const data = await page.evaluate(() => ({
      phones: document.querySelectorAll(".mw-native-showcase .mw-phone").length,
      notes: document.querySelectorAll(".mw-native-note").length,
      images: Array.from(document.querySelectorAll(".mw-phone__screen img")).map((img) => ({
        complete: img.complete,
        width: img.naturalWidth,
      })),
    }));
    assert.equal(data.phones, 3, "platform adapter docs should show three native phone mockups");
    assert.equal(data.notes, 2, "platform adapter docs should compare native and web embedding");
    assert.ok(data.images.length === 3 && data.images.every((img) => img.complete && img.width > 0), "native mockup formulas failed to load");
    await assertNoOverflow(page, "/docs/explanation/platform-adapters/");
  });

  await pageCheck(desktop, "/docs/how-to/render-on-the-web/", async (page) => {
    await page.waitForSelector(".mw-shot img");
    const images = await page.evaluate(() =>
      Array.from(document.querySelectorAll(".mw-shot img")).map((img) => ({
        complete: img.complete,
        width: img.naturalWidth,
      })),
    );
    assert.ok(images.length > 0 && images.every((img) => img.complete && img.width > 0), "Playground screenshot failed to load");
    await assertNoOverflow(page, "/docs/how-to/render-on-the-web/");
  });

  await pageCheck(desktop, "/docs/explanation/extensions/", async (page) => {
    await page.waitForSelector(".mw-ext-flow");
    await page.waitForSelector(".mw-ext-demo .mw-ext-demo__preset");
    await page.waitForSelector("[data-ext-render] svg", { timeout: 20000 });
    const data = await page.evaluate(() => ({
      concepts: document.querySelectorAll(".mw-ext-concept").length,
      presets: document.querySelectorAll(".mw-ext-demo__preset").length,
      buttons: document.querySelectorAll(".mw-ext-demo__preset").length,
      text: document.querySelector(".sl-markdown-content")?.textContent ?? "",
    }));
    assert.equal(data.concepts, 5, "extensions page should show the five shared concept cards");
    assert.ok(data.presets >= 4, "extensions page should show inline playground presets");
    assert.match(data.text, /\\coloneqq/);
    assert.match(data.text, /\\mathclap/);
    const buttons = await page.$$(".mw-ext-demo__preset");
    const extTokens = await page.evaluate(() => ({
      commands: Array.from(document.querySelectorAll("[data-ext-highlight] .tok-command")).map((el) => el.textContent),
      text: document.querySelector("[data-ext-highlight]")?.textContent,
      value: document.querySelector("[data-ext-source]")?.value,
    }));
    assert.ok(extTokens.commands.includes("\\coloneqq"), "extension playground source should highlight TeX commands");
    assert.equal(extTokens.text, extTokens.value, "extension playground highlight should match its textarea");
    let previous = await page.inputValue("[data-ext-source]");
    for (let index = 0; index < buttons.length; index += 1) {
      await buttons[index].click();
      const current = await page.inputValue("[data-ext-source]");
      assert.ok(current.length > 0, "preset source must not be empty");
      if (index > 0) {
        assert.notEqual(current, previous, "preset click should change the inline source");
      }
      assert.equal(
        await buttons[index].getAttribute("aria-pressed"),
        "true",
        "clicked preset should be marked as active",
      );
      previous = current;
    }
    await assertNoOverflow(page, "/docs/explanation/extensions/");
  });

  await pageCheck(desktop, "/docs/explanation/comparison/", async (page) => {
    await page.waitForSelector(".sl-markdown-content table");
    const data = await page.evaluate(() => ({
      rows: document.querySelectorAll(".sl-markdown-content table tbody tr").length,
      text: document.querySelector(".sl-markdown-content")?.textContent ?? "",
    }));
    assert.ok(data.rows >= 6, "comparison table should list at least six projects");
    assert.match(data.text, /MathJax/);
    assert.match(data.text, /KaTeX/);
    await assertNoOverflow(page, "/docs/explanation/comparison/");
  });

  await pageCheck(desktop, "/docs/explanation/architecture/", async (page) => {
    await page.waitForSelector("[data-pipeline] .mw-trace__stage");
    const data = await page.evaluate(() => ({
      steps: document.querySelectorAll("[data-pipeline] .mw-trace__stage").length,
      stages: Array.from(document.querySelectorAll("[data-pipeline] .mw-trace__stage")).map((stage) => ({
        label: stage.querySelector(".mw-trace__label")?.textContent?.trim() ?? "",
        title: stage.querySelector(".mw-trace__title")?.textContent?.trim() ?? "",
        body: stage.querySelector(".mw-trace__body")?.textContent?.trim() ?? "",
        artifacts: stage.querySelectorAll(".mw-trace__artifact, .mw-trace__routes").length,
      })),
      preview: document.querySelectorAll("[data-trace-preview] svg").length,
      metrics: document.querySelectorAll(".mw-trace__metric").length,
      routes: document.querySelectorAll(".mw-trace__route").length,
      tabs: document.querySelectorAll("[data-pipeline-step], .mw-flow__step").length,
      animations: Array.from(document.querySelectorAll("[data-pipeline] *"))
        .filter((node) => getComputedStyle(node).animationName !== "none").length,
      mermaid: document.body.innerText.includes("flowchart LR"),
      images: Array.from(document.querySelectorAll("img")).map((img) => img.complete && img.naturalWidth > 0),
    }));
    assert.equal(data.steps, 3);
    assert.deepEqual(data.stages.map((stage) => stage.label), ["Parse", "Lay out", "Render"]);
    assert.ok(data.stages.every((stage) => stage.title.length > 4 && stage.body.length >= 40 && stage.artifacts >= 1), "pipeline stages must expose concise copy and a real artifact");
    assert.equal(data.preview, 1);
    assert.equal(data.metrics, 3, "pipeline layout stage should show width, height and ascent");
    assert.equal(data.routes, 5, "pipeline render stage should map outputs to their source artifacts");
    assert.equal(data.tabs, 0, "pipeline should stay visible without tab switching");
    assert.equal(data.animations, 0, "pipeline should not run looping animations");
    assert.equal(data.mermaid, false);
    assert.ok(data.images.every(Boolean));
    await assertNoOverflow(page, "/docs/explanation/architecture/");
  });

  await pageCheck(desktop, "/docs/reference/schemas/", async (page) => {
    const status = await page.evaluate(async () => (await fetch("agent-response-1.json")).status);
    assert.equal(status, 200, "published schema asset is unavailable");
  });

  await pageCheck(desktop, "/ru/docs/", async (page) => {
    const info = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      h1: document.querySelector("h1")?.textContent?.trim(),
      cards: document.querySelectorAll(".mw-doc-card").length,
      railLabel: document.querySelector(".mw-sidebar-rail-label")?.textContent?.trim(),
    }));
    assert.equal(info.lang, "ru");
    assert.equal(info.h1, "Документация Mathwright");
    assert.equal(info.railLabel, "Навигация");
    assert.ok(info.cards >= 6);
    await assertNoOverflow(page, "/ru/docs/");
  });

  await pageCheck(desktop, "/ru/docs/reference/cli/", async (page) => {
    const info = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      active: document.querySelector(".header .mw-lang-tabs a[aria-current='page']")?.textContent?.trim(),
      h1: document.querySelector("h1")?.textContent?.trim(),
      body: document.body.innerText,
    }));
    assert.equal(info.lang, "ru");
    assert.equal(info.active, "RU");
    assert.equal(info.h1, "Справочник по CLI");
    assert.doesNotMatch(info.body, /Это содержимое пока не доступно/);
    assert.match(info.body, /mathwright-cli/);
    await assertNoOverflow(page, "/ru/docs/reference/cli/");
  });

  await pageCheck(desktop, "/playground/", async (page) => {
    await page.waitForSelector(".mw-head");
    await page.waitForSelector("#source");
    await page.waitForSelector(".stage svg", { timeout: 20000 });
    await page.click('#tabs [data-tab="canvas"]');
    await page.waitForSelector(".stage.canvas-stage canvas", { timeout: 20000 });
    const canvasInk = await page.evaluate(() => {
      const canvas = document.querySelector(".stage.canvas-stage canvas");
      if (!(canvas instanceof HTMLCanvasElement) || canvas.width === 0 || canvas.height === 0) {
        return 0;
      }
      const pixels = canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height).data;
      let opaque = 0;
      for (let index = 3; index < pixels.length; index += 4) {
        if (pixels[index] > 0) opaque += 1;
      }
      return opaque;
    });
    assert.ok(canvasInk > 0, "Playground Canvas tab should draw draw-commands paths");
    await page.locator('select[aria-label="Canvas ink color"]').selectOption("custom");
    await page.click(".color-picker:not(.hidden) .color-input");
    await page.waitForSelector(".color-popover:not([hidden])");
    const colorPicker = await page.evaluate(() => {
      const popover = document.querySelector(".color-popover:not([hidden])").getBoundingClientRect();
      return {
        left: popover.left,
        top: popover.top,
        right: popover.right,
        bottom: popover.bottom,
        viewportWidth: window.innerWidth,
        viewportHeight: window.innerHeight,
        swatches: document.querySelectorAll(".color-popover:not([hidden]) .color-swatch").length,
      };
    });
    assert.ok(colorPicker.left >= 7.5, "color picker should stay inside the left viewport edge");
    assert.ok(colorPicker.right <= colorPicker.viewportWidth - 7.5, "color picker should stay inside the right viewport edge");
    assert.ok(colorPicker.top >= 7.5, "color picker should stay inside the top viewport edge");
    assert.ok(colorPicker.bottom <= colorPicker.viewportHeight - 7.5, "color picker should stay inside the bottom viewport edge");
    assert.ok(colorPicker.swatches >= 12, "color picker should offer preset swatches");
    await page.click('.color-swatch[data-color="#dc2626"]');
    await page.waitForFunction(() => document.querySelector(".color-popover")?.hidden === true);
    const pickedColor = await page.evaluate(() => ({
      color: document.querySelector(".color-picker__trigger")?.dataset.color,
      expanded: document.querySelector(".color-picker__trigger")?.getAttribute("aria-expanded"),
      pressed: document.querySelector('.color-swatch[data-color="#dc2626"]')?.getAttribute("aria-pressed"),
    }));
    assert.deepEqual(pickedColor, { color: "#dc2626", expanded: "false", pressed: "true" });
    await page.waitForFunction(
      () => {
        const canvas = document.querySelector(".stage.canvas-stage canvas");
        if (!(canvas instanceof HTMLCanvasElement) || canvas.width === 0 || canvas.height === 0) return false;
        const pixels = canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height).data;
        for (let index = 0; index < pixels.length; index += 4) {
          if (pixels[index] > 140 && pixels[index + 1] < 110 && pixels[index + 2] < 110 && pixels[index + 3] > 0) {
            return true;
          }
        }
        return false;
      },
      null,
      { timeout: 5000 },
    );
    await page.click('#tabs [data-tab="mathml"]');
    await page.waitForFunction(() => {
      const text = document.querySelector(".stage.code-stage .code-block")?.textContent ?? "";
      return text.includes("<math");
    });
    await page.click('#tabs [data-tab="png"]');
    await page.waitForFunction(() => {
      const img = document.querySelector(".stage.png-stage img");
      return Boolean(img && img.complete && img.naturalWidth > 0);
    });
    await page.click('#modes [data-mode="data"]');
    await page.click('#tabs [data-tab="exports"]');
    const exportsHandle = await page.waitForFunction(() => {
      const text = document.querySelector(".stage.code-stage .code-block")?.textContent ?? "";
      return text.includes('"pixel_format"') ? text : false;
    });
    const exportsData = JSON.parse(await exportsHandle.jsonValue());
    assert.ok(exportsData.svg?.bytes > 100, "Playground exports should hash SVG text");
    assert.ok(exportsData.mathml?.bytes > 100, "Playground exports should hash MathML text");
    assert.equal(exportsData.png?.pixel_format, "rgba8", "Playground PNG exports should expose RGBA metadata");
    assert.ok(exportsData.commands?.items > 0, "Playground exports should count draw commands");
    await page.click('#modes [data-mode="render"]');
    await page.waitForSelector(".stage.svg-stage svg", { timeout: 20000 });
    const editorHighlight = await page.evaluate(() => ({
      commands: Array.from(document.querySelectorAll("#source-highlight .tok-command")).map((el) => el.textContent),
      numbers: document.querySelectorAll("#source-highlight .tok-number").length,
      braces: document.querySelectorAll("#source-highlight .tok-brace").length,
      text: document.getElementById("source-highlight")?.textContent,
      value: document.getElementById("source")?.value,
      highlighted: document.getElementById("source-editor")?.classList.contains("is-highlighted"),
      formats: Array.from(document.querySelectorAll("#format option")).map((option) => option.textContent?.trim()),
    }));
    assert.ok(editorHighlight.commands.includes("\\frac") && editorHighlight.commands.includes("\\sqrt"), "Playground source editor should highlight TeX commands");
    assert.ok(editorHighlight.numbers > 0 && editorHighlight.braces > 0, "Playground source editor should highlight TeX tokens");
    assert.equal(editorHighlight.text, editorHighlight.value, "Playground highlight overlay should match the textarea text");
    assert.equal(editorHighlight.highlighted, true, "Playground source editor should enable the highlight overlay");
    assert.ok(editorHighlight.formats.includes("TeX") && !editorHighlight.formats.includes("TeX subset"), "Playground format option should be named TeX");
    const info = await page.evaluate(() => ({
      oldHeader: getComputedStyle(document.querySelector(".app-header")).display,
      nav: Array.from(document.querySelectorAll(".mw-nav a")).map((a) => ({
        text: a.textContent?.trim(),
        current: a.getAttribute("aria-current"),
      })),
      tabs: Array.from(document.querySelectorAll(".mw-head .mw-lang-tabs a")).map((a) => a.textContent?.trim()),
      themeToggle: document.querySelectorAll(".mw-head .mw-theme-toggle").length,
      brandFont: getComputedStyle(document.querySelector(".mw-head .mw-brand__name")).fontFamily,
      navFont: getComputedStyle(document.querySelector(".mw-head .mw-nav a")).fontFamily,
      tools: Array.from(document.querySelectorAll(".mw-tools > *"))
        .filter((el) => !(el instanceof HTMLScriptElement))
        .map((el) => ({ cls: el.className, right: Math.round(el.getBoundingClientRect().right) })),
    }));
    assert.equal(info.oldHeader, "none");
    assert.deepEqual(info.nav, [
      { text: "Home", current: null },
      { text: "Docs", current: null },
      { text: "Examples", current: null },
      { text: "Playground", current: "page" },
    ]);
    assert.deepEqual(info.tabs, ["EN", "RU"]);
    assert.equal(info.themeToggle, 1);
    assert.match(info.brandFont, /Unbounded Variable/);
    assert.match(info.navFont, /Golos Text Variable/);
    assert.equal(rightmost(info.tools).cls, "mw-gh-link");
    await page.click("#open-samples");
    await page.waitForSelector("#samples-dialog[open] .sample-code--tex .tok-command", { timeout: 10000 });
    const sampleTokens = await page.evaluate(() => ({
      commands: document.querySelectorAll("#samples-content .sample-code--tex .tok-command").length,
      numbers: document.querySelectorAll("#samples-content .sample-code--tex .tok-number").length,
      braces: document.querySelectorAll("#samples-content .sample-code--tex .tok-brace").length,
      typstCommands: document.querySelectorAll("#samples-content .sample-code--typst-math .tok-command").length,
      markupTags: document.querySelectorAll("#samples-content .sample-code--mathml .tok-tag").length,
      jsonKeys: document.querySelectorAll("#samples-content .sample-code--ast-json .tok-attr").length,
    }));
    assert.ok(sampleTokens.commands > 0 && sampleTokens.numbers > 0 && sampleTokens.braces > 0, "Playground TeX samples should be syntax highlighted");
    const sampleGroups = await page.evaluate(() => ({
      titles: Array.from(document.querySelectorAll("#samples-content .sample-group > h3")).map((el) => el.textContent?.trim()),
      badges: document.querySelectorAll("#samples-content .badge").length,
      text: document.querySelector("#samples-content")?.textContent ?? "",
    }));
    assert.deepEqual(sampleGroups.titles, ["TeX", "Typst math", "UnicodeMath", "MathML", "OMML", "AST JSON"]);
    assert.equal(sampleGroups.badges, 0, "sample groups should not repeat the format as a badge");
    assert.doesNotMatch(sampleGroups.text, /Primary/, "sample groups should not show a Primary badge");
    assert.ok(sampleTokens.typstCommands > 0 && sampleTokens.markupTags > 0 && sampleTokens.jsonKeys > 0, "Playground examples should highlight every input format");
    await page.click("#samples-close");
    await page.selectOption("#format", "typst-math");
    await page.fill("#source", "#left( a + b ) // note");
    await page.waitForFunction(() => document.querySelector("#source-highlight .tok-command")?.textContent === "#left");
    const typstHighlight = await page.evaluate(() => ({
      commands: Array.from(document.querySelectorAll("#source-highlight .tok-command")).map((el) => el.textContent),
      comments: Array.from(document.querySelectorAll("#source-highlight .tok-comment")).map((el) => el.textContent),
    }));
    assert.deepEqual(typstHighlight.commands, ["#left"]);
    assert.deepEqual(typstHighlight.comments, ["// note"]);
    await page.selectOption("#format", "tex");
    await page.fill("#source", "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}");
    await page.evaluate(() => localStorage.removeItem("starlight-theme"));
    await page.reload();
    await page.waitForSelector(".stage svg", { timeout: 20000 });
    const beforeTheme = await page.evaluate(() => document.documentElement.dataset.theme);
    await page.click(".mw-head .mw-theme-toggle");
    const afterTheme = await page.evaluate(() => ({
      theme: document.documentElement.dataset.theme,
      stored: localStorage.getItem("starlight-theme"),
    }));
    assert.notEqual(afterTheme.theme, beforeTheme);
    assert.equal(afterTheme.stored, afterTheme.theme);
    await page.reload();
    await page.waitForSelector(".mw-head");
    assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), afterTheme.theme);
    const wasmContract = await page.evaluate(async () => {
      const moduleUrl = new URL("pkg/mathwright_wasm.js", window.location.href).href;
      const wasm = await import(moduleUrl);
      await wasm.default();
      const engine = new wasm.MathwrightEngine();
      const fontResponse = await fetch(new URL("fonts/latinmodern-math.otf", window.location.href));
      const font = engine.registerFont(
        "check-font",
        new Uint8Array(await fontResponse.arrayBuffer()),
      );
      engine.setDefaultMathFont(font);
      const before = engine.limits();
      let requestLimit = null;
      try {
        engine.layout("\\frac{a+b}{c}", { limits: { maxInputBytes: 4 } });
      } catch (error) {
        requestLimit = {
          kind: error.kind,
          details: error.details,
          legacyLimitName: "limitName" in error,
        };
      }
      const afterRequest = engine.limits();
      const requestOk = engine.layout("\\frac{a+b}{c}");
      engine.setLimits({ maxInputBytes: 4 });
      let engineLimit = null;
      try {
        engine.layout("\\frac{a+b}{c}");
      } catch (error) {
        engineLimit = {
          kind: error.kind,
          details: error.details,
          legacyLimitName: "limitName" in error,
        };
      }
      engine.resetLimits();
      const afterReset = engine.limits();
      const warningsResult = engine.layout("\\text{😀}");
      const capabilities = engine.capabilities();
      const profiles = engine.limitsProfiles().map((profile) => profile.name);
      return {
        beforeMax: before.maxInputBytes,
        afterRequestMax: afterRequest.maxInputBytes,
        afterResetMax: afterReset.maxInputBytes,
        requestLimit,
        requestOk: Boolean(requestOk && typeof requestOk.width === "number"),
        engineLimit,
        warnings: warningsResult.warnings.map((item) => item.code),
        profiles,
        schema: capabilities.schema_version,
        removedFields: ["operations", "features", "deviations", "internal"].filter(
          (field) => field in capabilities,
        ),
        fontsSchema: capabilities.schemas?.fonts,
        hasFontMetricsSchema: "font_metrics" in (capabilities.schemas ?? {}),
        profileCount: capabilities.limits_profiles?.length,
      };
    });
    assert.ok(wasmContract.beforeMax > 4, "WASM limits should expose positive maxInputBytes");
    assert.equal(wasmContract.requestLimit?.kind, "resource_limit");
    assert.equal(wasmContract.requestLimit?.details?.limit_name, "input_bytes");
    assert.equal(wasmContract.requestLimit?.details?.limit, 4);
    assert.ok(
      wasmContract.requestLimit?.details?.actual > 4,
      "limit error should report actual input size",
    );
    assert.equal(wasmContract.requestLimit?.legacyLimitName, false);
    assert.equal(wasmContract.afterRequestMax, wasmContract.beforeMax, "request limits must not mutate the engine");
    assert.equal(wasmContract.requestOk, true, "layout should succeed after a failed request override");
    assert.equal(wasmContract.engineLimit?.kind, "resource_limit");
    assert.equal(wasmContract.engineLimit?.details?.limit_name, "input_bytes");
    assert.equal(wasmContract.engineLimit?.details?.limit, 4);
    assert.equal(wasmContract.engineLimit?.legacyLimitName, false);
    assert.equal(wasmContract.afterResetMax, wasmContract.beforeMax, "resetLimits should restore defaults");
    assert.ok(wasmContract.warnings.includes("text_missing_glyph"), "layout warnings should reach the browser host");
    assert.deepEqual(wasmContract.profiles, ["default", "untrusted"]);
    assert.equal(wasmContract.schema, "capabilities/1");
    assert.deepEqual(wasmContract.removedFields, []);
    assert.equal(wasmContract.fontsSchema, "fonts/1");
    assert.equal(wasmContract.hasFontMetricsSchema, false);
    assert.equal(wasmContract.profileCount, 2);
    await assertNoOverflow(page, "/playground/");
  });

  await pageCheck(desktop, "/ru/playground/", async (page) => {
    await page.waitForSelector(".mw-head");
    await page.waitForSelector("#source");
    await page.waitForSelector(".stage svg", { timeout: 20000 });
    const info = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      nav: Array.from(document.querySelectorAll(".mw-nav a")).map((a) => a.textContent?.trim()),
      active: document.querySelector(".mw-head .mw-lang-tabs a[aria-current='page']")?.textContent?.trim(),
      render: document.getElementById("render")?.textContent?.trim(),
      sourceHeading: document.getElementById("input-heading")?.textContent?.trim(),
      examples: document.getElementById("open-samples")?.textContent?.trim(),
      formatLabel: document.getElementById("format")?.closest("label")?.querySelector(":scope > span")?.textContent?.trim(),
      formatValue: document.getElementById("format")?.selectedOptions?.[0]?.textContent?.trim(),
    }));
    assert.equal(info.lang, "ru");
    assert.deepEqual(info.nav, ["Главная", "Документация", "Примеры", "Playground"]);
    assert.equal(info.active, "RU");
    assert.equal(info.render, "Отрисовать");
    assert.equal(info.sourceHeading, "Исходник");
    assert.equal(info.examples, "Примеры");
    assert.equal(info.formatLabel, "Формат");
    assert.equal(info.formatValue, "TeX");
    await assertNoOverflow(page, "/ru/playground/");
  });

  await pageCheck(desktop, "/missing-page/", async (page) => {
    await page.waitForSelector("body");
    await assertNoOverflow(page, "/missing-page/");
  }, { expectStatus: 404, allowConsoleErrors: true });

  for (const [legacy, destination] of [
    ["/how-to/use-the-cli/", "/docs/how-to/use-the-cli/"],
    ["/how-to/publish-npm/", "/docs/contributing/publish-npm/"],
    ["/reference/input-formats/", "/docs/reference/input-formats/"],
    ["/explanation/architecture/", "/docs/explanation/architecture/"],
    ["/tutorials/first-formula/", "/docs/tutorials/first-formula/"],
    ["/examples/", "/docs/examples/"],
  ]) {
    await pageCheck(desktop, legacy, async (page) => {
      await page.waitForURL(urlFor(destination), { timeout: 5000 });
      await page.waitForSelector("h1");
      await page.evaluate(() => document.fonts.ready);
      await assertNoOverflow(page, legacy);
    }, { skipFonts: true });
  }
  const legacySchema = await desktop.request.get(urlFor("/reference/schemas/agent-response-1.json"));
  assert.equal(legacySchema.status(), 200, "legacy schema URL should stay available");
  assert.equal((await legacySchema.json()).$schema?.includes("json-schema"), true);

  const dark = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: "dark" });
  await pageCheck(dark, "/docs/", async (page) => {
    await page.waitForSelector(".header");
    const initial = await page.evaluate(() => document.documentElement.dataset.theme);
    assert.equal(initial, "dark");
    await page.click(".header .mw-theme-toggle");
    assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "light");
    await page.reload();
    await page.waitForSelector(".header");
    assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), "light");
  });
  await dark.close();

  const mobile = await browser.newContext({ viewport: { width: 390, height: 844 }, colorScheme: "light" });

  await pageCheck(mobile, "", async (page) => {
    await page.waitForSelector(".mw-head");
    await page.waitForSelector("[data-hero-render] svg");
    await assertNoOverflow(page, "mobile /");
    const controls = await page.evaluate(() => ({
      langTabs: document.querySelectorAll(".mw-tools .mw-lang-tabs").length,
      theme: document.querySelectorAll(".mw-tools .mw-theme-toggle").length,
      github: document.querySelectorAll(".mw-tools .mw-gh-link").length,
      platformGroups: document.querySelectorAll("#platforms [data-platform-legend]").length,
      platforms: document.querySelectorAll("#platforms .mw-platform").length,
    }));
    assert.deepEqual(controls, { langTabs: 1, theme: 1, github: 1, platformGroups: 3, platforms: 12 });
    const platformColumns = await page.evaluate(() => getComputedStyle(document.querySelector("#platforms .mw-platform-grid")).gridTemplateColumns);
    assert.equal(platformColumns.split(" ").length, 1, "mobile platform cards should stack in one column");
    const mobileCopy = await page.evaluate(() => {
      const button = document.querySelector("#quick-tabs [data-code-copy]");
      const icon = button.querySelector(".mw-code__copy-icon-copy");
      const rect = button.getBoundingClientRect();
      return {
        width: Math.round(rect.width),
        height: Math.round(rect.height),
        icon: getComputedStyle(icon).display,
      };
    });
    assert.deepEqual(mobileCopy, { width: 32, height: 30, icon: "block" });
    const mobileCopyButton = page.locator("#quick-tabs [data-code-copy]");
    await mobileCopyButton.click();
    await page.waitForFunction(() => document.querySelector("#quick-tabs [data-code-copy]")?.dataset.copied === "true");
    await page.waitForTimeout(220);
    const mobileCopied = await mobileCopyButton.evaluate((el) => ({
      check: getComputedStyle(el.querySelector(".mw-code__copy-icon-check")).display,
      copy: getComputedStyle(el.querySelector(".mw-code__copy-icon-copy")).display,
      background: getComputedStyle(el).backgroundColor,
      aria: el.getAttribute("aria-label"),
      width: Math.round(el.getBoundingClientRect().width),
    }));
    assert.deepEqual(mobileCopied, {
      check: "block",
      copy: "none",
      background: "rgb(37, 99, 235)",
      aria: "Copied",
      width: 32,
    });
  });

  await pageCheck(mobile, "/ru/", async (page) => {
    await page.waitForSelector(".mw-head");
    const nav = await page.evaluate(() => {
      const element = document.querySelector(".mw-head:not(.mw-head--docs) .mw-nav");
      return {
        scrollWidth: element.scrollWidth,
        clientWidth: element.clientWidth,
        labels: Array.from(element.querySelectorAll("a")).map((link) => link.textContent?.trim()),
      };
    });
    assert.deepEqual(nav.labels, ["Главная", "Документация", "Примеры", "Playground"]);
    assert.ok(
      nav.scrollWidth <= nav.clientWidth,
      `mobile RU navigation is clipped: ${nav.scrollWidth}px > ${nav.clientWidth}px`,
    );
    await assertNoOverflow(page, "mobile /ru/");
  });

  await pageCheck(mobile, "/docs/", async (page) => {
    await page.waitForSelector(".header");
    const toggle = page.locator("button.sl-menu-button");
    assert.equal(await toggle.count(), 1);
    await toggle.click();
    await page.waitForFunction(() => document.querySelector("#starlight__sidebar")?.matches(":popover-open"));
    const controls = await page.evaluate(() => ({
      theme: document.querySelectorAll(".mobile-preferences .mw-theme-toggle").length,
      langTabs: document.querySelectorAll(".mobile-preferences .mw-lang-tabs a").length,
      github: document.querySelectorAll(".mobile-preferences .mw-gh-link").length,
      sidebarToggleVisible: Array.from(document.querySelectorAll("[data-mw-sidebar-toggle]")).filter(
        (button) => button.getClientRects().length > 0,
      ).length,
    }));
    assert.deepEqual(controls, { theme: 1, langTabs: 2, github: 1, sidebarToggleVisible: 0 });
    await assertNoOverflow(page, "mobile /docs/");
  });

  await pageCheck(mobile, "/playground/", async (page) => {
    await page.waitForSelector(".mw-head");
    await page.waitForSelector("#source");
    await assertNoOverflow(page, "mobile /playground/");
    const headHeight = await page.evaluate(() => Math.round(document.querySelector(".mw-head").getBoundingClientRect().height));
    assert.ok(headHeight > 60 && headHeight < 170, `mobile Playground header height ${headHeight}`);
    await page.click('#tabs [data-tab="canvas"]');
    await page.waitForSelector(".stage.canvas-stage canvas", { timeout: 20000 });
    await page.locator('select[aria-label="Canvas ink color"]').selectOption("custom");
    await page.click(".color-picker:not(.hidden) .color-input");
    await page.waitForSelector(".color-popover:not([hidden])");
    const bounds = await page.evaluate(() => {
      const rect = document.querySelector(".color-popover:not([hidden])").getBoundingClientRect();
      return { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom, width: window.innerWidth, height: window.innerHeight };
    });
    assert.ok(bounds.left >= 7.5 && bounds.right <= bounds.width - 7.5, "mobile color picker should fit horizontally");
    assert.ok(bounds.top >= 7.5 && bounds.bottom <= bounds.height - 7.5, "mobile color picker should fit vertically");
    await assertNoOverflow(page, "mobile /playground/ color picker");
  });

  await mobile.close();
  await desktop.close();
  console.log(`browser checks ok: ${checks} pages`);
} finally {
  await browser.close();
  await new Promise((resolveClose) => server.close(resolveClose));
}
