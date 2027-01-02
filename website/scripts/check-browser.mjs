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
  const articleHtml = readFileSync(join(distRoot, "demos", "article", "index.html"), "utf8");
  assert.ok(articleHtml.includes('<template shadowrootmode="open">'), "article should ship declarative shadow DOM");
  assert.ok(articleHtml.includes('data-mathwright-ssr="1-'), "article hosts should carry SSR hydration keys");
  assert.ok(articleHtml.includes('fill="currentColor"'), "article SSR SVG should keep currentColor");
  assert.ok((articleHtml.match(/<mathwright-formula /g) ?? []).length >= 9, "article SSR should prerender every formula");

  const desktop = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    colorScheme: "light",
    permissions: ["clipboard-read", "clipboard-write"],
  });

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
      specimenTabs: document.querySelectorAll("#specimens [role='tablist'], #specimens [role='tab']").length,
      specimenBadges: Array.from(document.querySelectorAll("#specimens .mw-specimen__badge")).map((badge) => badge.textContent?.trim()),
    }));
    assert.equal(header.brand, "Mathwright");
    assert.equal(header.specimens, 6, "specimen gallery should render six TeX examples");
    assert.equal(header.specimenTabs, 0, "specimen gallery should not repeat identical renders behind input tabs");
    assert.deepEqual(header.specimenBadges, ["TeX", "TeX", "TeX", "TeX", "TeX", "TeX"]);
    assert.equal(header.specimenSpotlights, 0, "specimen gallery must not run an automatic spotlight");
    assert.ok(header.specimenHighlightTokens > 0, "specimen TeX source should be syntax highlighted");
    assert.deepEqual(header.heroFormats, ["TeX", "Typst"]);
    assert.deepEqual(header.nav, ["Home", "Docs", "Demos", "Playground"]);
    assert.deepEqual(header.tabs.map((tab) => tab.text), ["EN", "RU"]);
    assert.equal(header.tabs[0].current, "page");
    assert.equal(rightmost(header.tools).cls, "mw-gh-link", "GitHub must be the rightmost header control");
    assert.equal(header.examplesHref, `${base}demos/`);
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
    assert.equal(
      await page.locator("#specimens .mw-specimen").count(),
      6,
      "specimen gallery should show one set of six rendered cards",
    );
    assert.equal(await page.locator("[data-pipeline]").count(), 0, "pipeline diagram belongs to the architecture docs, not the landing");

    const cta = page.locator(".mw-actions .mw-btn--primary");
    assert.equal(await cta.count(), 1, "landing should expose one primary Playground CTA");
    const ctaRest = await cta.evaluate((el) => getComputedStyle(el).boxShadow);
    assert.equal(ctaRest, "rgb(17, 16, 13) 4px 4px 0px 0px", "primary CTA should carry a 4px ink shadow");
    await cta.hover();
    await page.waitForTimeout(260);
    const ctaHover = await cta.evaluate((el) => {
      const style = getComputedStyle(el);
      return {
        background: style.backgroundColor,
        color: style.color,
        border: style.borderColor,
        shadow: style.boxShadow,
        transform: style.transform,
      };
    });
    assert.equal(ctaHover.background, "rgb(27, 75, 196)", "primary CTA hover should use the darker cobalt accent");
    assert.equal(ctaHover.color, "rgb(255, 255, 255)", "primary CTA should keep white text on hover");
    assert.equal(ctaHover.border, "rgb(27, 75, 196)");
    assert.equal(ctaHover.shadow, "rgb(17, 16, 13) 6px 6px 0px 0px", "hover shadow should step up to 6px ink");
    assert.equal(ctaHover.transform, "matrix(1, 0, 0, 1, -2, -2)");

    const secondaryCta = page.locator(".mw-actions .mw-btn:not(.mw-btn--primary)");
    assert.equal(await secondaryCta.count(), 1, "landing should expose one secondary docs CTA");
    const secondaryRest = await secondaryCta.evaluate((el) => getComputedStyle(el).boxShadow);
    assert.equal(secondaryRest, "rgba(45, 74, 70, 0.4) 3px 3px 0px 0px", "secondary CTA should carry a 3px muted teal shadow");
    await secondaryCta.hover();
    await page.waitForTimeout(260);
    const secondaryHover = await secondaryCta.evaluate((el) => {
      const style = getComputedStyle(el);
      return {
        background: style.backgroundColor,
        color: style.color,
        shadow: style.boxShadow,
        transform: style.transform,
      };
    });
    assert.equal(secondaryHover.background, "rgb(17, 16, 13)", "secondary CTA hover should fill with ink");
    assert.equal(secondaryHover.color, "rgb(244, 242, 236)", "secondary CTA hover should use page ink contrast");
    assert.equal(secondaryHover.shadow, "rgb(17, 16, 13) 4px 4px 0px 0px");
    assert.equal(secondaryHover.transform, "matrix(1, 0, 0, 1, -2, -2)");

    const copyButton = page.locator("#quick-tabs [data-code-copy]");
    const copyInfo = await copyButton.evaluate((el) => ({
      inBody: el.parentElement?.classList.contains("mw-code__body") ?? false,
      inBar: Boolean(el.closest(".mw-code__bar")),
      iconVisible: getComputedStyle(el.querySelector(".mw-code__copy-icon-copy")).display !== "none",
      label: el.textContent?.trim() ?? "",
    }));
    assert.equal(copyInfo.inBody, true, "copy button should live inside the code body");
    assert.equal(copyInfo.inBar, false, "copy button should not be a tab-bar control");
    assert.equal(copyInfo.iconVisible, true, "copy button should show its icon");
    assert.match(copyInfo.label, /Copy/i);

    await page.locator("#quick-tabs [data-code-tab][aria-selected='true']").focus();
    for (let step = 0; step < 4; step += 1) {
      if (await copyButton.evaluate((el) => document.activeElement === el)) break;
      await page.keyboard.press("Tab");
    }
    const copyFocus = await copyButton.evaluate((el) => ({
      active: document.activeElement === el,
      visible: el.matches(":focus-visible"),
      outline: getComputedStyle(el).outlineStyle,
    }));
    assert.equal(copyFocus.active, true, "keyboard Tab should reach the copy button");
    assert.equal(copyFocus.visible, true, "copy button should expose keyboard focus");
    assert.notEqual(copyFocus.outline, "none", "copy button should show a focus outline");

    await copyButton.click();
    await page.waitForFunction(() => document.querySelector("#quick-tabs [data-code-copy]")?.dataset.copied === "true");
    const copyState = await copyButton.evaluate((el) => ({
      label: el.textContent?.trim() ?? "",
      aria: el.getAttribute("aria-label"),
      title: el.getAttribute("title"),
      checkVisible: getComputedStyle(el.querySelector(".mw-code__copy-icon-check")).display !== "none",
      copyVisible: getComputedStyle(el.querySelector(".mw-code__copy-icon-copy")).display !== "none",
    }));
    assert.match(copyState.label, /Copied/i);
    assert.equal(copyState.aria, "Copied");
    assert.equal(copyState.title, "Copied");
    assert.equal(copyState.checkVisible, true);
    assert.equal(copyState.copyVisible, false);

    await page.waitForFunction(() => !document.querySelector("#quick-tabs [data-code-copy]")?.dataset.copied, null, { timeout: 2500 });
    const copyReset = await copyButton.evaluate((el) => ({
      label: el.textContent?.trim() ?? "",
      aria: el.getAttribute("aria-label"),
      title: el.getAttribute("title"),
    }));
    assert.match(copyReset.label, /Copy/i);
    assert.equal(copyReset.aria, "Copy");
    assert.equal(copyReset.title, "Copy");

    await page.locator("#quick-tabs [data-code-tab]").first().click();
    await page.waitForTimeout(420);
    const shortCodeFrame = await page.evaluate(() => {
      const group = document.querySelector("#quick-tabs");
      const frame = group?.querySelector(".mw-code__frame");
      return {
        groupHeight: group?.getBoundingClientRect().height ?? 0,
        frameHeight: frame?.getBoundingClientRect().height ?? 0,
      };
    });
    await page.locator("#quick-tabs [data-code-tab]").nth(3).click();
    await page.waitForTimeout(420);
    const tallCodeFrame = await page.evaluate(() => {
      const group = document.querySelector("#quick-tabs");
      const frame = group?.querySelector(".mw-code__frame");
      return {
        groupHeight: group?.getBoundingClientRect().height ?? 0,
        frameHeight: frame?.getBoundingClientRect().height ?? 0,
      };
    });
    assert.equal(shortCodeFrame.groupHeight, tallCodeFrame.groupHeight, "code tabs should reserve the tallest panel height");
    assert.ok(shortCodeFrame.frameHeight < shortCodeFrame.groupHeight, "short code panel should animate inside the virtual container");
    assert.equal(tallCodeFrame.frameHeight, tallCodeFrame.groupHeight, "tallest code panel should fill the virtual container");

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
      { text: "Demos", current: null },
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
      const readingRect = document.querySelector(".content-panel .sl-container")?.getBoundingClientRect();
      return {
        paneWidth: Math.round(paneRect.width),
        readingWidth: Math.round(readingRect?.width ?? 0),
        paneHeight: Math.round(paneRect.height),
        padStart: Number.parseFloat(getComputedStyle(frame).paddingInlineStart),
        expanded: button?.getAttribute("aria-expanded"),
        label: button?.getAttribute("aria-label"),
        listed: document.querySelectorAll("#starlight__sidebar .sidebar-content a").length,
        buttonWidth: Math.round(buttonRect?.width ?? 0),
        buttonHeight: Math.round(buttonRect?.height ?? 0),
        iconBottom: iconRect ? Math.round(iconRect.bottom) : 0,
        railLabelTop: railLabelRect ? Math.round(railLabelRect.top) : 0,
        navVisibility: getComputedStyle(nav).visibility,
        railVisibility: getComputedStyle(railLabel).visibility,
        rightVisibility: getComputedStyle(right).visibility,
      };
    });
    const expandedSidebar = await sidebarState();
    assert.ok(expandedSidebar.paneWidth >= 280, "desktop sidebar should start expanded");
    assert.equal(expandedSidebar.expanded, "true");
    assert.equal(expandedSidebar.label, "Collapse navigation");
    assert.equal(expandedSidebar.navVisibility, "visible");
    assert.equal(expandedSidebar.railVisibility, "hidden");
    assert.equal(expandedSidebar.rightVisibility, "visible");

    await page.click("[data-mw-sidebar-toggle]");
    await page.waitForFunction(() => document.documentElement.classList.contains("mw-sidebar-collapsed"));
    await page.waitForTimeout(400);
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
    assert.equal(collapsedSidebar.railVisibility, "visible");
    assert.equal(collapsedSidebar.rightVisibility, "hidden");
    assert.ok(
      collapsedSidebar.readingWidth > expandedSidebar.readingWidth,
      "hiding navigation should widen the reading column",
    );
    assert.equal(await page.evaluate(() => localStorage.getItem("mw-sidebar-collapsed")), "1");

    await assertNoOverflow(page, "/docs/");
    const railBox = await page.locator("#starlight__sidebar").boundingBox();
    assert.ok(railBox, "collapsed rail should have a bounding box");
    await page.mouse.click(railBox.x + railBox.width / 2, railBox.y + railBox.height - 40);
    await page.waitForFunction(() => !document.documentElement.classList.contains("mw-sidebar-collapsed"));
    await page.waitForTimeout(400);
    const restoredSidebar = await sidebarState();
    assert.ok(restoredSidebar.paneWidth >= 280, "expanded sidebar should return to full width");
    assert.equal(restoredSidebar.expanded, "true");
    assert.equal(restoredSidebar.navVisibility, "visible");
    assert.equal(restoredSidebar.railVisibility, "hidden");
    assert.equal(restoredSidebar.rightVisibility, "visible");
    assert.equal(
      restoredSidebar.readingWidth,
      expandedSidebar.readingWidth,
      "opening navigation should return the reading column to its normal width",
    );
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

    const focusState = () => page.evaluate(() => ({
      outline: getComputedStyle(document.querySelector(".right-sidebar-container")).visibility,
      outlineLinks: document.querySelectorAll(".right-sidebar-container a[href^='#']").length,
      label: document.querySelector(".mw-sidebar-rail-label")?.textContent?.trim(),
      labelVisibility: getComputedStyle(document.querySelector(".mw-sidebar-rail-label")).visibility,
      headLabel: document.querySelector(".mw-sidebar-head-label")?.textContent?.trim(),
      headLabelOpacity: getComputedStyle(document.querySelector(".mw-sidebar-head-label")).opacity,
      mainWidth: Math.round(document.querySelector(".main-pane").getBoundingClientRect().width),
    }));
    const expandedFocus = await focusState();
    assert.equal(expandedFocus.outline, "visible", "expanded docs should show the outline");
    assert.ok(expandedFocus.outlineLinks >= 3, "expanded docs outline should list headings");
    assert.equal(expandedFocus.label, "Navigation");
    assert.equal(expandedFocus.labelVisibility, "hidden");
    assert.equal(expandedFocus.headLabel, "Navigation");
    assert.equal(expandedFocus.headLabelOpacity, "1");
    await page.click("[data-mw-sidebar-toggle]");
    await page.waitForFunction(() => document.documentElement.classList.contains("mw-sidebar-collapsed"));
    await page.waitForTimeout(400);
    const collapsedFocus = await focusState();
    assert.equal(collapsedFocus.outline, "hidden", "collapsed navigation should hide the outline");
    assert.equal(collapsedFocus.labelVisibility, "visible", "collapsed rail should show its vertical label");
    assert.equal(collapsedFocus.headLabelOpacity, "0", "collapsed rail should hide the horizontal header label");
    assert.ok(collapsedFocus.mainWidth > expandedFocus.mainWidth, "collapsed navigation should widen the reading pane");
    await assertNoOverflow(page, "/docs/how-to/use-the-cli/");
    await page.click("[data-mw-sidebar-toggle]");
    await page.waitForFunction(() => !document.documentElement.classList.contains("mw-sidebar-collapsed"));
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

  await pageCheck(desktop, "/docs/how-to/use-web-component/", async (page) => {
    await page.waitForFunction(() => {
      const elements = Array.from(document.querySelectorAll(".mw-element-demo mathwright-formula"));
      return elements.length === 6 && elements.every((element) => element.shadowRoot?.querySelector("svg"));
    });
    const demo = await page.evaluate(() => {
      const elements = Array.from(document.querySelectorAll(".mw-element-demo mathwright-formula"));
      const display = elements.find((element) => element.hasAttribute("display"));
      return {
        count: elements.length,
        rendered: elements.filter((element) => element.shadowRoot?.querySelector("svg")).length,
        displaySvgCount: display?.shadowRoot?.querySelectorAll("svg").length ?? 0,
        hasCurrentColor: elements.some((element) => element.shadowRoot?.querySelector("svg")?.innerHTML.includes("currentColor")),
      };
    });
    assert.equal(demo.count, 6, "web component docs page should show six element examples");
    assert.equal(demo.rendered, 6, "every docs element example should render an SVG");
    assert.equal(demo.displaySvgCount, 1, "display example should contain one SVG");
    assert.equal(demo.hasCurrentColor, true, "docs component demo should inherit theme color");
    await assertNoOverflow(page, "/docs/how-to/use-web-component/");
  });

  await pageCheck(desktop, "/ru/docs/how-to/use-web-component/", async (page) => {
    await page.waitForFunction(() => {
      const elements = Array.from(document.querySelectorAll(".mw-element-demo mathwright-formula"));
      return elements.length === 6 && elements.every((element) => element.shadowRoot?.querySelector("svg"));
    });
    await assertNoOverflow(page, "/ru/docs/how-to/use-web-component/");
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
    const presetGeometry = await page.evaluate(() =>
      Array.from(document.querySelectorAll(".mw-ext-demo__preset")).map((button) => {
        const rect = button.getBoundingClientRect();
        return {
          height: rect.height,
          marginTop: getComputedStyle(button).marginTop,
        };
      }),
    );
    assert.ok(presetGeometry.length >= 4, "extension presets should be present");
    assert.ok(
      presetGeometry.every((item) => Math.abs(item.height - presetGeometry[0].height) < 0.5),
      `extension preset buttons should share one height: ${JSON.stringify(presetGeometry)}`,
    );
    assert.ok(
      presetGeometry.every((item) => item.marginTop === "0px"),
      "markdown content spacing must not add margins to preset buttons",
    );
    const buttons = await page.$$(".mw-ext-demo__preset");
    const extTokens = await page.evaluate(() => ({
      commands: Array.from(document.querySelectorAll("[data-ext-highlight] .tok-command")).map((el) => el.textContent),
      text: document.querySelector("[data-ext-highlight]")?.textContent,
      value: document.querySelector("[data-ext-source]")?.value,
    }));
    assert.ok(extTokens.commands.includes("\\coloneqq"), "extension playground source should highlight TeX commands");
    assert.equal(extTokens.text, extTokens.value, "extension playground highlight should match its textarea");
    let previous = await page.inputValue("[data-ext-source]");
    let previousSvg = await page.evaluate(() => document.querySelector("[data-ext-render] svg")?.innerHTML ?? "");
    for (let index = 0; index < buttons.length; index += 1) {
      await buttons[index].click();
      if (index > 0) {
        await page.waitForFunction(
          (previousMarkup) => {
            const root = document.querySelector("[data-ext-demo]");
            const status = root?.querySelector("[data-ext-status]")?.dataset.state;
            const markup = root?.querySelector("[data-ext-render] svg")?.innerHTML;
            return status === "ready" && Boolean(markup) && markup !== previousMarkup;
          },
          previousSvg,
          { timeout: 20000 },
        );
      }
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
      const presetBounds = await page.evaluate(() => {
        const svg = document.querySelector("[data-ext-render] svg");
        const box = svg.getBBox();
        const view = svg.viewBox.baseVal;
        return {
          left: box.x - view.x,
          top: box.y - view.y,
          right: view.x + view.width - (box.x + box.width),
          bottom: view.y + view.height - (box.y + box.height),
        };
      });
      assert.ok(
        Object.values(presetBounds).every((margin) => margin >= -0.02),
        `preset ${index} preview is clipped by its viewBox: ${JSON.stringify(presetBounds)}`,
      );
      previousSvg = await page.evaluate(() => document.querySelector("[data-ext-render] svg")?.innerHTML ?? "");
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
      { text: "Demos", current: null },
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
      asciimathCommands: document.querySelectorAll("#samples-content .sample-code--asciimath .tok-command").length,
      markupTags: document.querySelectorAll("#samples-content .sample-code--mathml .tok-tag").length,
      jsonKeys: document.querySelectorAll("#samples-content .sample-code--ast-json .tok-attr").length,
    }));
    assert.ok(sampleTokens.commands > 0 && sampleTokens.numbers > 0 && sampleTokens.braces > 0, "Playground TeX samples should be syntax highlighted");
    const sampleGroups = await page.evaluate(() => ({
      titles: Array.from(document.querySelectorAll("#samples-content .sample-group > h3")).map((el) => el.textContent?.trim()),
      badges: document.querySelectorAll("#samples-content .badge").length,
      text: document.querySelector("#samples-content")?.textContent ?? "",
    }));
    assert.deepEqual(sampleGroups.titles, ["TeX", "Typst math", "UnicodeMath", "AsciiMath", "MathML", "OMML", "AST JSON"]);
    assert.equal(sampleGroups.badges, 0, "sample groups should not repeat the format as a badge");
    assert.doesNotMatch(sampleGroups.text, /Primary/, "sample groups should not show a Primary badge");
    assert.ok(sampleTokens.typstCommands > 0 && sampleTokens.asciimathCommands > 0 && sampleTokens.markupTags > 0 && sampleTokens.jsonKeys > 0, "Playground examples should highlight every input format");
    await page.waitForFunction(() => {
      const slots = Array.from(document.querySelectorAll("#samples-content .sample-preview"));
      return slots.length > 0 && slots.every((slot) => slot.querySelector("svg") || slot.querySelector(".sample-error"));
    }, null, { timeout: 30000 });
    const samplePreviews = await page.evaluate(() => {
      const slots = Array.from(document.querySelectorAll("#samples-content .sample-preview"));
      const errors = [];
      const badGeometry = [];
      let rendered = 0;
      for (const slot of slots) {
        const id = slot.dataset.preview;
        const svg = slot.querySelector("svg");
        const error = slot.querySelector(".sample-error");
        if (error) {
          const card = slot.closest(".sample-card");
          errors.push({
            id,
            label: card?.querySelector(".sample-label")?.textContent?.trim(),
            code: card?.querySelector(".sample-code")?.textContent?.trim(),
          });
        }
        if (svg) {
          rendered += 1;
          const rect = svg.getBoundingClientRect();
          const geometry = svg.querySelectorAll("path, rect, circle, ellipse, line, polyline, polygon, use, text").length;
          if (rect.width <= 0 || rect.height <= 0 || geometry === 0) {
            badGeometry.push({ id, width: rect.width, height: rect.height, geometry });
          }
        }
      }
      return { slots: slots.length, rendered, errors, badGeometry };
    });
    assert.equal(samplePreviews.slots, 44, "Playground should expose all 44 examples");
    assert.equal(samplePreviews.rendered, 43, "every valid Playground example should render a preview");
    assert.deepEqual(samplePreviews.badGeometry, [], "every valid sample preview should have a positive-size SVG with geometry");
    assert.deepEqual(samplePreviews.errors.map((error) => error.id), ["tex-error"], "only the intentional invalid TeX example should fail");
    assert.equal(samplePreviews.errors[0].label, "Invalid input");
    assert.equal(samplePreviews.errors[0].code, "\\frac{");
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

  await pageCheck(desktop, "/playground/", async (page) => {
    await page.waitForSelector(".mw-head");
    await page.waitForSelector("#source");
    await page.waitForSelector(".stage svg", { timeout: 20000 });
    const initial = await page.evaluate(() => ({
      checked: document.getElementById("partial")?.checked,
      label: document.querySelector(".check-partial .check-label")?.textContent?.trim(),
      pdfTextChecked: document.getElementById("pdf-text")?.checked,
      pdfTextLabel: document.querySelector(".check-pdf-text .check-label")?.textContent?.trim(),
      copyTexDisabled: document.getElementById("copy-tex")?.disabled,
      copyTexLabel: document.getElementById("copy-tex")?.textContent?.trim(),
      tag: document.querySelector(".experimental-tag"),
      modeLabel: document.querySelector('#modes [data-mode="render"]')?.textContent?.trim(),
      renderButton: document.getElementById("render"),
      liveToggle: document.getElementById("live"),
      toolbar: document.querySelector(".toolbar"),
      formatInSource: Boolean(document.querySelector(".input-panel #format")),
      partialInSource: Boolean(document.querySelector(".input-panel #partial")),
      examplesInSource: Boolean(document.querySelector(".input-panel #open-samples")),
      fontInOutput: Boolean(document.querySelector(".output-panel #font")),
      sizeInOutput: Boolean(document.querySelector(".output-panel #size")),
      displayInOutput: Boolean(document.querySelector(".output-panel #display")),
      pdfTextInActions: Boolean(document.querySelector(".actions #pdf-text")),
      layoutToggle: document.getElementById("layout-toggle"),
    }));
    assert.equal(initial.checked, false, "partial should be off by default");
    assert.equal(initial.label, "Partial");
    assert.equal(initial.pdfTextChecked, false, "PDF text should be off by default");
    assert.equal(initial.pdfTextLabel, "PDF text");
    assert.equal(initial.copyTexDisabled, false, "Copy TeX should be enabled after a valid render");
    assert.equal(initial.copyTexLabel, "Copy TeX");
    assert.equal(initial.tag, null);
    assert.equal(initial.modeLabel, "Preview");
    assert.equal(initial.renderButton, null, "Playground should not render a global Render button");
    assert.equal(initial.liveToggle, null, "Playground should not render a Live toggle");
    assert.equal(initial.toolbar, null, "Playground should not render a global toolbar");
    assert.equal(initial.formatInSource, true, "format control should sit in the source panel");
    assert.equal(initial.partialInSource, true, "partial toggle should sit in the source panel");
    assert.equal(initial.examplesInSource, true, "examples button should sit in the source panel");
    assert.equal(initial.fontInOutput, true, "font control should sit in the output panel");
    assert.equal(initial.sizeInOutput, true, "size control should sit in the output panel");
    assert.equal(initial.displayInOutput, true, "display toggle should sit in the output panel");
    assert.equal(initial.pdfTextInActions, true, "PDF text toggle should sit beside the PDF action");
    assert.equal(initial.layoutToggle, null, "Playground should rely on responsive layout instead of a layout toggle");

    await page.fill("#source", "\\frac{a}{");
    await page.waitForFunction(
      () => document.getElementById("error")?.textContent?.trim().length > 0,
      null,
      { timeout: 20000 },
    );
    assert.equal(
      await page.isChecked("#partial"),
      false,
      "strict mode should keep the partial toggle unchecked",
    );

    await page.check("#partial");
    await page.waitForFunction(
      () => {
        const badge = document.getElementById("stage-badge");
        const svg = document.querySelector(".stage.svg-stage svg");
        return (
          badge &&
          !badge.classList.contains("hidden") &&
          badge.textContent.includes("Partial preview") &&
          svg &&
          svg.querySelectorAll("path").length > 0
        );
      },
      null,
      { timeout: 20000 },
    );
    const partial = await page.evaluate(() => ({
      error: document.getElementById("error")?.textContent?.trim(),
      badge: document.getElementById("stage-badge")?.textContent?.trim(),
      svgPaths: document.querySelectorAll(".stage.svg-stage svg path").length,
      metrics: document.getElementById("metrics")?.textContent?.trim() ?? "",
      pngDisabled: document.getElementById("download-png")?.disabled,
      pdfDisabled: document.getElementById("download-pdf")?.disabled,
      copyTexDisabled: document.getElementById("copy-tex")?.disabled,
    }));
    assert.equal(partial.error, "", "partial preview should clear the strict parse error");
    assert.ok(partial.badge.includes("Partial preview"));
    assert.ok(partial.metrics.includes("em"), "partial preview should show layout metrics");
    assert.ok(partial.svgPaths > 0, "partial preview should render SVG paths");
    assert.equal(partial.pngDisabled, true, "partial preview should disable PNG download");
    assert.equal(partial.pdfDisabled, true, "partial preview should disable PDF download");
    assert.equal(partial.copyTexDisabled, true, "partial preview should disable Copy TeX");

    await page.click('#tabs [data-tab="canvas"]');
    await page.waitForFunction(
      () => document.querySelector(".stage .stage-message")?.textContent?.includes("SVG only"),
      null,
      { timeout: 20000 },
    );

    await page.click('#tabs [data-tab="svg"]');
    await page.uncheck("#partial");
    await page.waitForFunction(
      () => {
        const error = document.getElementById("error")?.textContent?.trim() ?? "";
        const badge = document.getElementById("stage-badge");
        return error.length > 0 && badge && !badge.classList.contains("hidden");
      },
      null,
      { timeout: 20000 },
    );
    await assertNoOverflow(page, "/playground/ partial");
  });

  await pageCheck(
    desktop,
    "/playground/?source=%5Cfrac%7Ba%2Bb%7D%7Bc%7D&format=tex&display=0&size=40",
    async (page) => {
      await page.waitForSelector("#source");
      await page.waitForSelector(".stage svg", { timeout: 20000 });
      const restored = await page.evaluate(() => ({
        source: document.getElementById("source")?.value,
        format: document.getElementById("format")?.value,
        display: document.getElementById("display")?.checked,
        size: document.getElementById("size")?.value,
      }));
      assert.equal(restored.source, "\\frac{a+b}{c}");
      assert.equal(restored.format, "tex");
      assert.equal(restored.display, false, "share link should restore display=false");
      assert.equal(restored.size, "40", "share link should restore explicit size");

      const specialSource = "\\text{a&b#c+d}";
      await page.fill("#source", specialSource);
      await page.waitForTimeout(400);
      const syncedParams = await page.evaluate(() => {
        const params = new URL(window.location.href).searchParams;
        return {
          source: params.get("source"),
          format: params.get("format"),
          display: params.get("display"),
        };
      });
      assert.equal(syncedParams.source, specialSource, "live URL should encode special characters");
      assert.equal(syncedParams.format, "tex");
      assert.equal(syncedParams.display, "0");

      await page.evaluate(() => {
        Object.defineProperty(navigator, "share", { value: undefined, configurable: true });
      });
      await page.click("#share-link");
      await page.waitForFunction(() => document.getElementById("share-link")?.dataset.flashing === "1");
      const sharedUrl = await page.evaluate(() => navigator.clipboard.readText());
      const sharedParams = new URLSearchParams(new URL(sharedUrl).search);
      assert.equal(sharedParams.get("source"), specialSource, "shared link should preserve source");
      assert.equal(sharedParams.get("display"), "0");
      assert.equal(sharedParams.get("size"), "40");

      await page.goto(sharedUrl);
      await page.waitForSelector("#source");
      const reopened = await page.evaluate(() => ({
        source: document.getElementById("source")?.value,
        display: document.getElementById("display")?.checked,
        size: document.getElementById("size")?.value,
      }));
      assert.equal(reopened.source, specialSource, "opening a shared link should restore source");
      assert.equal(reopened.display, false);
      assert.equal(reopened.size, "40");
    },
  );

  await pageCheck(desktop, "/ru/playground/", async (page) => {
    await page.waitForSelector(".mw-head");
    await page.waitForSelector("#source");
    await page.waitForSelector(".stage svg", { timeout: 20000 });
    const info = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      nav: Array.from(document.querySelectorAll(".mw-nav a")).map((a) => a.textContent?.trim()),
      active: document.querySelector(".mw-head .mw-lang-tabs a[aria-current='page']")?.textContent?.trim(),
      renderButton: document.getElementById("render"),
      modeLabel: document.querySelector('#modes [data-mode="render"]')?.textContent?.trim(),
      sourceHeading: document.getElementById("input-heading")?.textContent?.trim(),
      examples: document.getElementById("open-samples")?.textContent?.trim(),
      formatLabel: document.getElementById("format")?.closest("label")?.querySelector(":scope > span")?.textContent?.trim(),
      formatValue: document.getElementById("format")?.selectedOptions?.[0]?.textContent?.trim(),
      partialLabel: document.querySelector(".check-partial .check-label")?.textContent?.trim(),
      pdfTextLabel: document.querySelector(".check-pdf-text .check-label")?.textContent?.trim(),
      displayLabel: document.querySelector(".check-display .check-label")?.textContent?.trim(),
      copyTexLabel: document.getElementById("copy-tex")?.textContent?.trim(),
      experimentalTag: document.querySelector(".experimental-tag"),
    }));
    assert.equal(info.lang, "ru");
    assert.deepEqual(info.nav, ["Главная", "Документация", "Демо", "Playground"]);
    assert.equal(info.active, "RU");
    assert.equal(info.renderButton, null, "Playground should not render a global Render button");
    assert.equal(info.modeLabel, "Просмотр");
    assert.equal(info.sourceHeading, "Исходник");
    assert.equal(info.examples, "Примеры");
    assert.equal(info.formatLabel, "Формат");
    assert.equal(info.formatValue, "TeX");
    assert.equal(info.partialLabel, "Частичный");
    assert.equal(info.pdfTextLabel, "Текст PDF");
    assert.equal(info.displayLabel, "Отдельной строкой");
    assert.equal(info.copyTexLabel, "Копировать TeX");
    assert.equal(info.experimentalTag, null);
    await assertNoOverflow(page, "/ru/playground/");
  });

  for (const route of [
    "/demos/",
    "/ru/demos/",
    "/demos/article/",
    "/ru/demos/article/",
    "/demos/formulas/",
    "/ru/demos/formulas/",
    "/demos/explorer/",
    "/ru/demos/explorer/",
    "/demos/stream/",
    "/ru/demos/stream/",
    "/demos/notes/",
    "/ru/demos/notes/",
    "/demos/text/",
    "/ru/demos/text/",
    "/demos/sync/",
    "/ru/demos/sync/",
    "/demos/mathml/",
    "/ru/demos/mathml/",
    "/demos/formats/",
    "/ru/demos/formats/",
    "/demos/overflow/",
    "/ru/demos/overflow/",
  ]) {
    await pageCheck(desktop, route, async (page) => {
      await page.waitForSelector(".mw-head");
      await page.waitForFunction(() => {
        const elements = Array.from(document.querySelectorAll("mathwright-formula"));
        return elements.length > 0 && elements.every((element) => element.shadowRoot?.querySelector("svg"));
      }, null, { timeout: 20000 });
      const state = await page.evaluate(() => ({
        active: document.querySelector(".mw-head .mw-nav a[aria-current='page']")?.textContent?.trim(),
        errors: Array.from(document.querySelectorAll("mathwright-formula")).filter((element) =>
          element.hasAttribute("data-error"),
        ).length,
        formulas: document.querySelectorAll("mathwright-formula").length,
      }));
      assert.equal(state.active, route.startsWith("/ru/") ? "Демо" : "Demos");
      assert.equal(state.errors, 0, "public examples must render without formula errors");
      assert.ok(state.formulas > 0);
      await assertNoOverflow(page, route);
    });
  }

  await pageCheck(desktop, "/demos/", async (page) => {
    await page.waitForFunction(() => document.querySelectorAll(".ex-card").length === 11);
    const gallery = await page.evaluate(() => ({
      heading: document.querySelector("h1")?.textContent?.trim(),
      cards: Array.from(document.querySelectorAll(".ex-card")).map((card) => ({
        title: card.querySelector("h2")?.textContent?.trim(),
        tag: card.tagName,
        href: card.getAttribute("href"),
        nestedLinks: card.querySelectorAll("a").length,
      })),
      footerLinks: Array.from(document.querySelectorAll(".ex-footer__links a")).map((link) => link.getAttribute("href")),
    }));
    assert.match(gallery.heading ?? "", /Full demos/);
    assert.deepEqual(gallery.cards.map((card) => card.href), [
      `${base}demos/article/`,
      `${base}demos/formulas/`,
      `${base}demos/explorer/`,
      `${base}demos/stream/`,
      `${base}demos/notes/`,
      `${base}demos/text/`,
      `${base}demos/sync/`,
      `${base}demos/mathml/`,
      `${base}demos/formats/`,
      `${base}demos/overflow/`,
      `${base}demos/inline-fragments/`,
    ]);
    assert.ok(gallery.cards.every((card) => card.tag === "A"), "whole demo card should be a link");
    assert.ok(gallery.cards.every((card) => card.nestedLinks === 0), "cards should not nest links");
    assert.deepEqual(gallery.footerLinks, [
      `${base}playground/`,
      `${base}docs/`,
      `${base}docs/how-to/use-web-component/`,
    ]);

    const card = page.locator('[data-demo-slug="article"]');
    await card.locator("h2").click();
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === true);
    assert.ok(page.url().endsWith("/demos/#demo-article"), "opening a demo should update the hash without navigation");
    const frame = page.frameLocator("#demo-modal iframe");
    await frame.locator(".ex-equation").first().waitFor();
    const frameState = await frame.locator("html").evaluate((html) => ({
      embed: html.dataset.embed,
      headerDisplay: getComputedStyle(document.querySelector(".mw-head")).display,
      title: document.querySelector(".ex-paper h1")?.textContent?.trim(),
    }));
    assert.equal(frameState.embed, "true");
    assert.equal(frameState.headerDisplay, "none");
    assert.equal(frameState.title, "The Gaussian integral, by squaring");
    const modal = await page.evaluate(() => {
      const dialog = document.getElementById("demo-modal");
      const rect = dialog?.getBoundingClientRect();
      const styles = getComputedStyle(dialog);
      return {
        title: document.querySelector("[data-demo-modal-title]")?.textContent?.trim(),
        pageHref: document.querySelector("[data-demo-page]")?.getAttribute("href"),
        frameTitle: document.querySelector("[data-demo-frame]")?.getAttribute("title"),
        width: rect?.width ?? 0,
        height: rect?.height ?? 0,
        display: styles.display,
      };
    });
    assert.equal(modal.title, "A short scientific note");
    assert.equal(new URL(modal.pageHref).pathname, `${base}demos/article/`);
    assert.equal(modal.frameTitle, "A short scientific note");
    assert.equal(modal.display, "flex");
    assert.ok(modal.width > 900 && modal.height > 600, "demo modal should be large");
    await page.click("[data-demo-close]");
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === false);
    assert.ok(!page.url().includes("#demo-article"), "closing a demo should restore the catalog URL");

    await page.locator('[data-demo-slug="notes"] .ex-card__stage').click();
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === true);
    const notesFrame = page.frameLocator("#demo-modal iframe");
    await notesFrame.locator("[data-notes-preview] mathwright-formula").first().waitFor();
    assert.ok(page.url().endsWith("/demos/#demo-notes"));
    await notesFrame.locator("#notes-source").click();
    await page.keyboard.press("Escape");
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === false);
    assert.ok(!page.url().includes("#demo-notes"), "Escape from the iframe should close the modal and clear the hash");

    await page.locator('[data-demo-slug="mathml"] .ex-card__stage').click();
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === true);
    assert.ok(page.url().endsWith("/demos/#demo-mathml"));
    const mathmlFrame = page.frameLocator("#demo-modal iframe");
    await mathmlFrame.locator("[data-mathml-native] math").waitFor();
    const mathmlModal = await mathmlFrame.locator("html").evaluate((html) => ({
      embed: html.dataset.embed,
      title: document.querySelector(".ex-title")?.textContent?.trim(),
      native: document.querySelector("[data-mathml-native] math")?.tagName,
    }));
    assert.equal(mathmlModal.embed, "true");
    assert.equal(mathmlModal.title, "MathML beside the render");
    assert.equal(mathmlModal.native, "math");
    await page.click("[data-demo-close]");
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === false);
    assert.ok(!page.url().includes("#demo-mathml"), "closing the MathML demo should restore the catalog URL");

    await page.locator('[data-demo-slug="formats"] .ex-card__stage').click();
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === true);
    assert.ok(page.url().endsWith("/demos/#demo-formats"));
    const formatsFrame = page.frameLocator("#demo-modal iframe");
    await formatsFrame.locator('[data-formats-badge="omml"][data-loss-count]').waitFor();
    const formatsModal = await formatsFrame.locator("html").evaluate(() => ({
      embed: document.documentElement.dataset.embed,
      title: document.querySelector(".ex-title")?.textContent?.trim(),
      outputs: Array.from(document.querySelectorAll("[data-formats-output]")).map(
        (node) => node.textContent?.trim() ?? "",
      ),
    }));
    assert.equal(formatsModal.embed, "true");
    assert.equal(formatsModal.title, "One formula, many formats");
    assert.equal(formatsModal.outputs.length, 4);
    assert.ok(formatsModal.outputs.every((text) => text.length > 0 && text !== "…"));
    await page.click("[data-demo-close]");
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === false);
    assert.ok(!page.url().includes("#demo-formats"), "closing the formats demo should restore the catalog URL");
  });

  await pageCheck(desktop, "/demos/#demo-explorer", async (page) => {
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === true);
    const title = await page.locator("[data-demo-modal-title]").textContent();
    assert.equal(title?.trim(), "Quadratic explorer");
    const explorerFrame = page.frameLocator("#demo-modal iframe");
    await explorerFrame.locator("#quad-plot .ex-plot__curve").waitFor();
    const assertFits = async (label) => {
      await explorerFrame.locator("html").evaluate(
        () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))),
      );
      const fit = await explorerFrame.locator("html").evaluate(() => ({
        scrollHeight: document.documentElement.scrollHeight,
        innerHeight: window.innerHeight,
      }));
      assert.ok(
        fit.scrollHeight <= fit.innerHeight + 1,
        `explorer modal should fit ${label}: ${fit.scrollHeight} > ${fit.innerHeight}`,
      );
    };
    await assertFits("1440x900");
    await page.setViewportSize({ width: 1280, height: 720 });
    await assertFits("1280x720");
    await page.click("[data-demo-close]");
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === false);
    assert.ok(!page.url().includes("#demo-explorer"));
  });

  await pageCheck(desktop, "/ru/demos/", async (page) => {
    const heading = await page.locator("h1").textContent();
    assert.match(heading ?? "", /Полноценные демо/);
    assert.equal(await page.locator(".ex-card").count(), 11);
    const zoom = await page.locator('[data-demo-slug="text"]').getAttribute("href");
    assert.equal(zoom, `${base}ru/demos/text/`);
    const formats = await page.locator('[data-demo-slug="formats"]').getAttribute("href");
    assert.equal(formats, `${base}ru/demos/formats/`);
    const overflow = await page.locator('[data-demo-slug="overflow"]').getAttribute("href");
    assert.equal(overflow, `${base}ru/demos/overflow/`);
    const inlineFragments = await page.locator('[data-demo-slug="inline-fragments"]').getAttribute("href");
    assert.equal(inlineFragments, `${base}ru/demos/inline-fragments/`);
  });

  await pageCheck(desktop, "/demos/overflow/", async (page) => {
    await page.waitForFunction(() => {
      const formula = document.querySelector("#overflow-formula");
      const natural = document.querySelector("#overflow-natural")?.textContent ?? "";
      return Boolean(formula?.shadowRoot?.querySelector("svg")) && natural !== "—" && natural.length > 0;
    }, null, { timeout: 20000 });
    const initial = await page.evaluate(() => {
      const formula = document.querySelector("#overflow-formula");
      const svg = formula?.shadowRoot?.querySelector("svg");
      const host = formula?.getBoundingClientRect();
      return {
        fitAttribute: formula?.getAttribute("fit"),
        overflowX: formula ? getComputedStyle(formula).overflowX : "",
        svgWidth: svg?.getBoundingClientRect().width ?? 0,
        svgHeight: svg?.getBoundingClientRect().height ?? 0,
        hostWidth: host?.width ?? 0,
        scrollWidth: formula?.scrollWidth ?? 0,
        clientWidth: formula?.clientWidth ?? 0,
        badge: document.querySelector("#overflow-badge")?.textContent?.trim() ?? "",
        scale: document.querySelector("#overflow-scale")?.textContent?.trim() ?? "",
        summary: document.querySelector("#overflow-summary")?.textContent?.trim() ?? "",
        snippet: document.querySelector("#overflow-snippet")?.textContent?.trim() ?? "",
      };
    });
    assert.equal(initial.fitAttribute, null, "overflow demo starts with default scroll fit");
    assert.equal(initial.overflowX, "auto", "overflow demo scrolls the display formula by default");
    assert.ok(initial.svgWidth > initial.hostWidth, "default display formula keeps its natural width");
    assert.ok(initial.scrollWidth > initial.clientWidth, "default display formula is horizontally scrollable");
    assert.equal(initial.badge, "Scroll");
    assert.equal(initial.scale, "100%");
    assert.match(initial.summary, /wider than the column/);
    assert.equal(initial.snippet, "<mathwright-formula display>");

    const scrollLeft = await page.evaluate(() => {
      const formula = document.querySelector("#overflow-formula");
      if (!formula) return 0;
      formula.scrollLeft = 64;
      return formula.scrollLeft;
    });
    assert.ok(scrollLeft > 0, "wide display formula can be scrolled horizontally");

    await page.click('[data-overflow-fit="scale"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("#overflow-formula");
      const badge = document.querySelector("#overflow-badge")?.textContent ?? "";
      return Boolean(formula && formula.getAttribute("fit") === "scale" && badge.startsWith("Scale "));
    });
    const scaled = await page.evaluate(() => {
      const formula = document.querySelector("#overflow-formula");
      const svg = formula?.shadowRoot?.querySelector("svg");
      return {
        fitAttribute: formula?.getAttribute("fit"),
        fitProperty: formula?.fit,
        overflowX: formula ? getComputedStyle(formula).overflowX : "",
        svgWidth: svg?.getBoundingClientRect().width ?? 0,
        hostWidth: formula?.getBoundingClientRect().width ?? 0,
        badge: document.querySelector("#overflow-badge")?.textContent?.trim() ?? "",
        scale: Number.parseInt(document.querySelector("#overflow-scale")?.textContent?.trim() ?? "100", 10),
        summary: document.querySelector("#overflow-summary")?.textContent?.trim() ?? "",
        snippet: document.querySelector("#overflow-snippet")?.textContent?.trim() ?? "",
      };
    });
    assert.equal(scaled.fitAttribute, "scale");
    assert.equal(scaled.fitProperty, "scale");
    assert.equal(scaled.overflowX, "hidden", "scale mode removes horizontal scrolling");
    assert.ok(scaled.svgWidth <= scaled.hostWidth + 1, "scale mode fits the formula into the column");
    assert.ok(scaled.scale < 100, "scale mode reports a scaled ratio");
    assert.match(scaled.badge, /^Scale \d+%$/);
    assert.match(scaled.summary, /shrinks to \d+% of its natural width/);
    assert.equal(scaled.snippet, '<mathwright-formula display fit="scale">');

    await page.click('[data-overflow-width="260"]');
    await page.waitForFunction(() => document.querySelector("#overflow-width-value")?.textContent?.trim() === "260 px");
    const narrower = await page.evaluate(() => {
      const formula = document.querySelector("#overflow-formula");
      return {
        hostWidth: formula?.getBoundingClientRect().width ?? 0,
        svgWidth: formula?.shadowRoot?.querySelector("svg")?.getBoundingClientRect().width ?? 0,
        widthOutput: document.querySelector("#overflow-width-value")?.textContent?.trim() ?? "",
        snippet: document.querySelector("#overflow-snippet")?.textContent?.trim() ?? "",
      };
    });
    assert.equal(narrower.widthOutput, "260 px");
    assert.ok(narrower.hostWidth <= 261, "preset narrows the column");
    assert.ok(narrower.svgWidth <= narrower.hostWidth + 1, "scaled formula follows the narrower column");

    await page.click('[data-overflow-fit="scroll"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("#overflow-formula");
      const badge = document.querySelector("#overflow-badge")?.textContent ?? "";
      return Boolean(formula && !formula.hasAttribute("fit") && badge === "Scroll");
    });
    const restored = await page.evaluate(() => {
      const formula = document.querySelector("#overflow-formula");
      return {
        overflowX: formula ? getComputedStyle(formula).overflowX : "",
        svgWidth: formula?.shadowRoot?.querySelector("svg")?.getBoundingClientRect().width ?? 0,
        hostWidth: formula?.getBoundingClientRect().width ?? 0,
        badge: document.querySelector("#overflow-badge")?.textContent?.trim() ?? "",
      };
    });
    assert.equal(restored.overflowX, "auto");
    assert.ok(restored.svgWidth > restored.hostWidth, "returning to scroll restores natural width");
    assert.equal(restored.badge, "Scroll");

    await page.click('[data-overflow-fit="break"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("#overflow-formula");
      const badge = document.querySelector("#overflow-badge")?.textContent ?? "";
      return Boolean(formula?.getAttribute("wrap-width") && badge === "Break");
    });
    await page.waitForFunction(() => document.querySelector("#overflow-scale")?.textContent?.trim() === "—");
    const broken = await page.evaluate(() => {
      const formula = document.querySelector("#overflow-formula");
      const svg = formula?.shadowRoot?.querySelector("svg");
      return {
        wrapWidth: formula?.getAttribute("wrap-width"),
        fitAttribute: formula?.getAttribute("fit"),
        overflowX: formula ? getComputedStyle(formula).overflowX : "",
        svgWidth: svg?.getBoundingClientRect().width ?? 0,
        svgHeight: svg?.getBoundingClientRect().height ?? 0,
        hostWidth: formula?.getBoundingClientRect().width ?? 0,
        scrollWidth: formula?.scrollWidth ?? 0,
        clientWidth: formula?.clientWidth ?? 0,
        badge: document.querySelector("#overflow-badge")?.textContent?.trim() ?? "",
        scale: document.querySelector("#overflow-scale")?.textContent?.trim() ?? "",
        summary: document.querySelector("#overflow-summary")?.textContent?.trim() ?? "",
        snippet: document.querySelector("#overflow-snippet")?.textContent?.trim() ?? "",
        alignHidden: document.querySelector("#overflow-align-controls")?.hidden ?? true,
        svgMarkup: svg?.outerHTML ?? "",
      };
    });
    assert.equal(broken.fitAttribute, null, "break mode clears fit");
    assert.ok(broken.wrapWidth && Number(broken.wrapWidth) > 0, "break mode sets a positive wrap width");
    assert.equal(broken.overflowX, "auto", "residual overflow remains scrollable");
    assert.ok(broken.svgWidth <= broken.hostWidth + 1, "wrapped formula fits the column width");
    assert.ok(broken.svgHeight > initial.svgHeight + 8, "wrapped formula adds lines");
    assert.ok(broken.scrollWidth <= broken.clientWidth + 1, "wrapped formula does not overflow horizontally");
    assert.equal(broken.badge, "Break");
    assert.equal(broken.scale, "—");
    assert.match(broken.summary, /wraps into lines/);
    assert.match(
      broken.snippet,
      /^<mathwright-formula display wrap-width="[0-9.]+" wrap-align="center">$/,
    );
    assert.equal(broken.alignHidden, false, "break mode shows line alignment controls");

    await page.click('[data-overflow-align="left"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("#overflow-formula");
      const snippet = document.querySelector("#overflow-snippet")?.textContent ?? "";
      return Boolean(formula?.getAttribute("wrap-align") === "left" && snippet.includes('wrap-align="left"'));
    });
    const leftAligned = await page.evaluate(() => {
      const formula = document.querySelector("#overflow-formula");
      const svg = formula?.shadowRoot?.querySelector("svg");
      return {
        align: formula?.getAttribute("wrap-align"),
        svgMarkup: svg?.outerHTML ?? "",
      };
    });
    assert.equal(leftAligned.align, "left");
    assert.notEqual(leftAligned.svgMarkup, broken.svgMarkup, "left alignment changes line positions");

    await page.click('[data-overflow-width="680"]');
    await page.waitForFunction(() => {
      const badge = document.querySelector("#overflow-badge")?.textContent?.trim();
      return badge === "Fits";
    });
    const fitting = await page.evaluate(() => {
      const formula = document.querySelector("#overflow-formula");
      const svg = formula?.shadowRoot?.querySelector("svg");
      return {
        badge: document.querySelector("#overflow-badge")?.textContent?.trim(),
        summary: document.querySelector("#overflow-summary")?.textContent?.trim() ?? "",
        wrapWidth: formula?.getAttribute("wrap-width"),
        svgWidth: svg?.getBoundingClientRect().width ?? 0,
        hostWidth: formula?.getBoundingClientRect().width ?? 0,
      };
    });
    assert.equal(fitting.badge, "Fits");
    assert.match(fitting.summary, /already fits the column/);
    assert.ok(fitting.wrapWidth && Number(fitting.wrapWidth) > 0);
    assert.ok(fitting.svgWidth <= fitting.hostWidth + 1);
  });

  for (const route of ["/demos/inline-fragments/", "/ru/demos/inline-fragments/"]) {
    await pageCheck(desktop, route, async (page) => {
      await page.waitForFunction(() => {
        const root = document.querySelector("#inline-fragments-root");
        return root?.getAttribute("data-state") === "ready" && document.querySelectorAll(".ex-inline-fragment").length > 0;
      }, null, { timeout: 20000 });
      const initial = await page.evaluate(() => ({
        fragments: Number(document.querySelector("#fragments-count")?.textContent ?? "0"),
        lines: Number(document.querySelector("#fragments-lines-count")?.textContent ?? "0"),
        dropped: Number(document.querySelector("#fragments-dropped")?.textContent ?? "0"),
        summary: document.querySelector("#fragments-summary")?.textContent ?? "",
        lineBoxes: document.querySelectorAll(".ex-inline-line").length,
        fragmentBoxes: document.querySelectorAll(".ex-inline-fragment").length,
      }));
      assert.ok(initial.fragments > 5, "inline fragments split the formula");
      assert.ok(initial.lines > 1, "host paragraph engine breaks the formula across lines");
      assert.equal(initial.lineBoxes, initial.lines);
      assert.equal(initial.fragmentBoxes, initial.fragments);
      assert.match(initial.summary, /\d+ px/);
      await page.click('[data-fragments-width="280"]');
      await page.waitForFunction((previous) => {
        const current = Number(document.querySelector("#fragments-lines-count")?.textContent ?? "0");
        return current > previous;
      }, initial.lines);
      const narrower = await page.evaluate(() => ({
        width: document.querySelector("#fragments-width-value")?.textContent?.trim() ?? "",
        lines: Number(document.querySelector("#fragments-lines-count")?.textContent ?? "0"),
        dropped: Number(document.querySelector("#fragments-dropped")?.textContent ?? "0"),
      }));
      assert.equal(narrower.width, "280 px");
      assert.ok(narrower.lines > initial.lines);
      assert.ok(narrower.dropped > 0);
      await page.click('[data-fragments-policy="priority"]');
      await page.waitForFunction(() =>
        document.querySelector('[data-fragments-policy="priority"]')?.getAttribute("aria-pressed") === "true",
      );
      const boundaries = await page.evaluate(() =>
        Array.from(document.querySelectorAll(".ex-inline-line")).map((line) =>
          line.querySelector(".ex-inline-fragment")?.getAttribute("data-line-start-gap"),
        ),
      );
      assert.ok(
        boundaries.every((value) => !value || value !== "forbidden"),
        `host policy must never break at a forbidden gap: ${boundaries.join(",")}`,
      );
      await assertNoOverflow(page, `desktop ${route}`);
    });
  }

  await pageCheck(desktop, "/demos/article/", async (page) => {
    await page.waitForFunction(() => document.querySelectorAll(".ex-equation").length === 3);
    await page.waitForFunction(() => {
      const formulas = Array.from(document.querySelectorAll(".ex-paper mathwright-formula"));
      return formulas.length >= 9 && formulas.every((formula) =>
        formula.hasAttribute("selectable") &&
        Boolean(formula.shadowRoot?.querySelector(".mw-text-layer")?.textContent)
      );
    });
    const article = await page.evaluate(() => ({
      title: document.querySelector(".ex-paper h1")?.textContent?.trim(),
      equations: document.querySelectorAll(".ex-equation").length,
      inline: document.querySelectorAll(".ex-paper p mathwright-formula").length,
      snippet: document.querySelector(".ex-snippet code")?.textContent ?? "",
    }));
    assert.equal(article.title, "The Gaussian integral, by squaring");
    assert.equal(article.equations, 3);
    assert.ok(article.inline >= 6, "article should include inline formulas inside prose");
    assert.ok(article.snippet.includes("<mathwright-formula display"));
    const expectedFormulaTex = await page.evaluate(() => {
      const paragraph = Array.from(document.querySelectorAll(".ex-paper p")).find((node) =>
        node.textContent?.includes("Nothing changes")
      );
      if (!paragraph) throw new Error("article paragraph with inline formulas not found");
      const range = document.createRange();
      range.selectNodeContents(paragraph);
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      return Array.from(paragraph.querySelectorAll("mathwright-formula")).map((formula) =>
        formula.shadowRoot?.querySelector(".mw-text-layer")?.textContent ?? ""
      );
    });
    assert.equal(expectedFormulaTex.length, 2);
    await page.keyboard.press("Control+C");
    const copiedArticle = await page.evaluate(() => navigator.clipboard.readText());
    assert.ok(copiedArticle.includes("Nothing changes"));
    for (const tex of expectedFormulaTex) {
      assert.ok(copiedArticle.includes(tex), `copied prose should include inline formula ${tex}`);
    }
    const exponentFormulaTex = await page.evaluate(() => {
      const paragraph = Array.from(document.querySelectorAll(".ex-paper p")).find((node) =>
        node.textContent?.includes("An antiderivative")
      );
      if (!paragraph) throw new Error("article paragraph with exponent formula not found");
      const range = document.createRange();
      range.selectNodeContents(paragraph);
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      const formula = paragraph.querySelector("mathwright-formula");
      return formula?.shadowRoot?.querySelector(".mw-text-layer")?.textContent ?? "";
    });
    await page.keyboard.press("Control+C");
    const copiedExponent = await page.evaluate(() => navigator.clipboard.readText());
    assert.equal(exponentFormulaTex, "e^{-x^2}");
    assert.ok(copiedExponent.includes(exponentFormulaTex));
    assert.ok(!copiedExponent.includes("\\mathord"));
  });

  const noJsLightContext = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    colorScheme: "light",
    javaScriptEnabled: false,
  });
  const noJsLightPage = await noJsLightContext.newPage();
  await noJsLightPage.goto(urlFor("/demos/article/"), { waitUntil: "load" });
  const noJsLight = await noJsLightPage.evaluate(() => {
    const formulas = Array.from(document.querySelectorAll(".ex-paper mathwright-formula"));
    const first = formulas[0];
    const svg = first?.shadowRoot?.querySelector("svg");
    return {
      count: formulas.length,
      withSvg: formulas.filter((formula) => formula.shadowRoot?.querySelector("svg")).length,
      withLayer: formulas.filter((formula) => formula.shadowRoot?.querySelector(".mw-text-layer")?.textContent).length,
      width: Math.round(first?.getBoundingClientRect().width ?? 0),
      height: Math.round(first?.getBoundingClientRect().height ?? 0),
      theme: document.documentElement.dataset.theme,
      color: first ? getComputedStyle(first).color : "",
      fill: svg?.querySelector("path")?.getAttribute("fill") ?? null,
      title: document.querySelector(".ex-paper h1")?.textContent?.trim(),
    };
  });
  assert.ok(noJsLight.count >= 9, "article SSR should contain all formulas without JavaScript");
  assert.equal(noJsLight.withSvg, noJsLight.count, "every SSR formula should expose its SVG without JavaScript");
  assert.equal(noJsLight.withLayer, noJsLight.count, "every SSR selectable formula should expose its text layer");
  assert.ok(noJsLight.width > 0 && noJsLight.height > 0, "SSR formulas should have layout without JavaScript");
  assert.equal(noJsLight.theme, "light");
  assert.equal(noJsLight.fill, "currentColor");
  assert.equal(noJsLight.title, "The Gaussian integral, by squaring");
  const noJsMathMlPage = await noJsLightContext.newPage();
  await noJsMathMlPage.goto(urlFor("/demos/mathml/"), { waitUntil: "load" });
  const noJsMathMl = await noJsMathMlPage.evaluate(() => {
    const formula = document.querySelector("#mathml-formula");
    const native = document.querySelector("[data-mathml-native]");
    return {
      svg: Boolean(formula?.shadowRoot?.querySelector("svg")),
      nativeTag: native?.querySelector("math")?.tagName ?? "",
      nativeFraction: native?.querySelector("mfrac")?.tagName ?? "",
      code: document.querySelector("[data-mathml-code]")?.textContent ?? "",
    };
  });
  assert.equal(noJsMathMl.svg, true, "MathML demo should render SVG without JavaScript");
  assert.equal(noJsMathMl.nativeTag, "math", "MathML demo should ship native MathML without JavaScript");
  assert.equal(noJsMathMl.nativeFraction, "mfrac");
  assert.ok(noJsMathMl.code.startsWith("<math"));
  const noJsFormatsPage = await noJsLightContext.newPage();
  await noJsFormatsPage.goto(urlFor("/demos/formats/"), { waitUntil: "load" });
  const noJsFormats = await noJsFormatsPage.evaluate(() => {
    const formula = document.querySelector("#formats-formula");
    return {
      svg: Boolean(formula?.shadowRoot?.querySelector("svg")),
      tex: document.querySelector('[data-formats-output="tex"]')?.textContent ?? "",
      mathml: document.querySelector('[data-formats-output="mathml"]')?.textContent ?? "",
      summary: document.querySelector("[data-formats-summary]")?.textContent?.trim() ?? "",
    };
  });
  assert.equal(noJsFormats.svg, true, "formats demo should render SVG without JavaScript");
  assert.ok(noJsFormats.tex.includes("e^{i \\pi}"));
  assert.ok(noJsFormats.mathml.startsWith("<math"));
  assert.match(noJsFormats.summary, /computed in the browser/);
  await noJsLightContext.close();

  const noJsDarkContext = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    colorScheme: "dark",
  });
  const noJsDarkPage = await noJsDarkContext.newPage();
  await noJsDarkPage.route("**/element.js", (route) => route.abort());
  await noJsDarkPage.goto(urlFor("/demos/article/"), { waitUntil: "load" });
  const noJsDark = await noJsDarkPage.evaluate(() => {
    const first = document.querySelector(".ex-paper mathwright-formula");
    const svg = first?.shadowRoot?.querySelector("svg");
    return {
      withSvg: Array.from(document.querySelectorAll(".ex-paper mathwright-formula")).every((formula) =>
        Boolean(formula.shadowRoot?.querySelector("svg")),
      ),
      theme: document.documentElement.dataset.theme,
      color: first ? getComputedStyle(first).color : "",
      fill: svg?.querySelector("path")?.getAttribute("fill") ?? null,
    };
  });
  assert.equal(noJsDark.theme, "dark");
  assert.equal(noJsDark.withSvg, true, "dark theme article should still show SSR SVGs");
  assert.equal(noJsDark.fill, "currentColor");
  assert.notEqual(noJsDark.color, noJsLight.color, "dark theme should inherit a distinct currentColor");
  await noJsDarkContext.close();

  const hydrationPage = await desktop.newPage();
  const hydrationErrors = [];
  const hydrationRequests = [];
  hydrationPage.on("pageerror", (error) => hydrationErrors.push(error.message));
  hydrationPage.on("console", (message) => {
    if (message.type() === "error") hydrationErrors.push(message.text());
  });
  hydrationPage.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname.endsWith(".wasm") || url.pathname.endsWith("latinmodern-math.otf")) {
      hydrationRequests.push(url.pathname);
    }
  });
  await hydrationPage.addInitScript(() => {
    window.__mwRenderEvents = [];
    document.addEventListener("mathwright-render", () => window.__mwRenderEvents.push(1), true);
  });
  await hydrationPage.goto(urlFor("/demos/article/"), { waitUntil: "load" });
  await hydrationPage.waitForFunction(() => {
    const first = document.querySelector(".ex-paper mathwright-formula");
    return customElements.get("mathwright-formula") && first?._ssrHydrated === true;
  });
  await hydrationPage.waitForTimeout(250);
  const hydrated = await hydrationPage.evaluate(() => {
    const formulas = Array.from(document.querySelectorAll(".ex-paper mathwright-formula"));
    const first = formulas[0];
    return {
      count: formulas.length,
      width: Math.round(first?.getBoundingClientRect().width ?? 0),
      height: Math.round(first?.getBoundingClientRect().height ?? 0),
      withSvg: formulas.every((formula) => Boolean(formula.shadowRoot?.querySelector("svg"))),
      renderEvents: window.__mwRenderEvents.length,
    };
  });
  assert.equal(hydrationErrors.length, 0, "SSR article hydration should not log errors");
  assert.equal(hydrated.withSvg, true);
  assert.equal(hydrationRequests.length, 0, "SSR article hydration should not request WASM or the math font");
  assert.equal(hydrated.renderEvents, 0, "SSR article hydration should not emit render events");
  assert.ok(Math.abs(hydrated.width - noJsLight.width) <= 1 && Math.abs(hydrated.height - noJsLight.height) <= 1);
  await hydrationPage.evaluate(() => {
    document.querySelector(".ex-paper mathwright-formula")?.setAttribute("source", "x^2+1");
  });
  await hydrationPage.waitForFunction(() => {
    const first = document.querySelector(".ex-paper mathwright-formula");
    return (
      first?.getAttribute("source") === "x^2+1" &&
      !first.hasAttribute("data-mathwright-ssr") &&
      first.shadowRoot?.querySelector("svg") &&
      first.shadowRoot?.querySelector(".mw-text-layer")?.textContent === "x^2 + 1"
    );
  });
  assert.ok(
    hydrationRequests.some((path) => path.endsWith(".wasm")),
    "mutating an SSR formula should switch to the client WASM render path",
  );
  await hydrationPage.close();
  checks += 1;
  console.log("ok /demos/article/ SSR no-JS and hydration");

  await pageCheck(desktop, "/demos/formulas/", async (page) => {
    await page.waitForFunction(() => document.querySelectorAll(".ex-formula-card").length === 6);
    await page.click('[data-notation-format="typst-math"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("[data-notation-formula]");
      return formula?.getAttribute("format") === "typst-math" &&
        formula?.getAttribute("source") === "frac(a+b, c)" &&
        document.querySelector("[data-notation-code]")?.textContent === "frac(a+b, c)" &&
        Boolean(formula?.shadowRoot?.querySelector("svg"));
    });
    await page.click('[data-notation-format="unicodemath"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("[data-notation-formula]");
      const mathml = formula?.getMathML?.() ?? "";
      return formula?.getAttribute("format") === "unicodemath" &&
        document.querySelector("[data-notation-code]")?.textContent === "(a+b)/c" &&
        mathml.includes("<mfrac>") &&
        !mathml.includes("<mo>(</mo>");
    });
    await page.click('[data-notation-format="mathml"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("[data-notation-formula]");
      return formula?.getAttribute("format") === "mathml" &&
        (document.querySelector("[data-notation-code]")?.textContent ?? "").startsWith("<math") &&
        Boolean(formula?.shadowRoot?.querySelector("svg"));
    });
    const gallery = await page.evaluate(() => ({
      pressed: Array.from(document.querySelectorAll("[data-notation-format]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-notation-format")),
      formulas: document.querySelectorAll(".ex-formula-card mathwright-formula").length,
      code: document.querySelector("[data-notation-code]")?.textContent ?? "",
    }));
    assert.deepEqual(gallery.pressed, ["mathml"]);
    assert.equal(gallery.formulas, 6);
    assert.ok(gallery.code.startsWith("<math"));
  });

  await pageCheck(desktop, "/demos/explorer/", async (page) => {
    await page.waitForFunction(() => {
      const note = document.querySelector("#quad-roots-note")?.textContent ?? "";
      const approx = document.querySelector("#quad-roots-note-formula");
      return note.includes("Two real roots") &&
        Boolean(approx?.shadowRoot?.querySelector("svg")) &&
        document.querySelectorAll("#quad-plot .ex-plot__root").length === 2;
    });
    const initial = await page.evaluate(() => ({
      equation: document.querySelector("#quad-equation")?.getAttribute("source"),
      discriminant: document.querySelector("#quad-discriminant")?.getAttribute("source"),
      curve: document.querySelector("#quad-plot .ex-plot__curve")?.getAttribute("d")?.length ?? 0,
      approx: document.querySelector("#quad-roots-note-formula")?.getAttribute("source"),
    }));
    assert.equal(initial.equation, "x^2 - 3x + 2 = 0");
    assert.ok(initial.discriminant.includes("= 1"));
    assert.equal(initial.approx, "x_1 \\approx 1,\\quad x_2 \\approx 2");
    assert.ok(initial.curve > 100, "parabola curve should be drawn");
    await page.click('[data-quad-preset="double"]');
    await page.waitForFunction(() => {
      const note = document.querySelector("#quad-roots-note")?.textContent ?? "";
      const approx = document.querySelector("#quad-roots-note-formula")?.getAttribute("source") ?? "";
      return note.includes("One double root") &&
        approx === "x \\approx 1" &&
        document.querySelectorAll("#quad-plot .ex-plot__root").length === 1;
    });
    await page.click('[data-quad-preset="complex"]');
    await page.waitForFunction(() => {
      const note = document.querySelector("#quad-roots-note")?.textContent ?? "";
      const roots = document.querySelector("#quad-roots")?.getAttribute("source") ?? "";
      const approx = document.querySelector("#quad-roots-note-formula")?.getAttribute("source") ?? "";
      return note.includes("Complex conjugate roots") &&
        roots.includes("i\\sqrt") &&
        approx.includes("x \\approx 0 \\pm 1i") &&
        document.querySelectorAll("#quad-plot .ex-plot__root").length === 0;
    });
    const complex = await page.evaluate(() => ({
      equation: document.querySelector("#quad-equation")?.getAttribute("source"),
      discriminant: document.querySelector("#quad-discriminant")?.getAttribute("source"),
      note: document.querySelector("#quad-roots-note")?.textContent,
      approx: document.querySelector("#quad-roots-note-formula")?.getAttribute("source"),
    }));
    assert.equal(complex.equation, "x^2 + 1 = 0");
    assert.ok(complex.discriminant.includes("= -4"));
    assert.match(complex.note ?? "", /Complex conjugate roots/);
    assert.equal(complex.approx, "x \\approx 0 \\pm 1i");
  });

  await pageCheck(desktop, "/demos/stream/", async (page) => {
    await page.waitForFunction(() => {
      const formula = document.querySelector("#stream-formula");
      return Boolean(formula?.shadowRoot?.querySelector("svg"));
    });
    const initial = await page.evaluate(() => ({
      state: document.querySelector("[data-stream-root]")?.getAttribute("data-stream-state"),
      status: document.querySelector("[data-stream-status]")?.textContent?.trim(),
      source: document.querySelector("#stream-formula")?.getAttribute("source"),
      pressed: Array.from(document.querySelectorAll("[data-stream-preset]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-stream-preset")),
      count: document.querySelector("[data-stream-count]")?.textContent?.trim(),
    }));
    assert.equal(initial.state, "ready");
    assert.equal(initial.status, "Ready to stream");
    assert.equal(initial.source, "\\int_{-\\infty}^{\\infty} e^{-x^2}\\,dx = \\sqrt{\\pi}");
    assert.deepEqual(initial.pressed, ["gauss"]);
    assert.match(initial.count ?? "", /^0 \/ 7 chunks$/);
    await page.click("#stream-run");
    await page.waitForFunction(() => document.querySelector("[data-stream-root]")?.getAttribute("data-stream-state") === "streaming");
    const during = await page.evaluate(() => ({
      disabled: document.querySelector("#stream-run")?.hasAttribute("disabled"),
      status: document.querySelector("[data-stream-status]")?.textContent?.trim(),
    }));
    assert.equal(during.disabled, true);
    assert.equal(during.status, "Streaming");
    await page.waitForFunction(() => document.querySelector("[data-stream-root]")?.getAttribute("data-stream-state") === "complete", null, { timeout: 15000 });
    const done = await page.evaluate(() => {
      const formula = document.querySelector("#stream-formula");
      return {
        state: document.querySelector("[data-stream-root]")?.getAttribute("data-stream-state"),
        status: document.querySelector("[data-stream-status]")?.textContent?.trim(),
        metrics: document.querySelector("[data-stream-metrics]")?.textContent?.trim(),
        count: document.querySelector("[data-stream-count]")?.textContent?.trim(),
        source: formula?.getAttribute("source"),
        code: document.querySelector("[data-stream-code]")?.textContent,
        error: formula?.getAttribute("data-error"),
        tex: formula?.getTeX?.() ?? null,
        mathml: formula?.getMathML?.() ?? null,
        svg: Boolean(formula?.shadowRoot?.querySelector("svg")),
        disabled: document.querySelector("#stream-run")?.hasAttribute("disabled"),
      };
    });
    assert.equal(done.state, "complete");
    assert.equal(done.status, "Complete");
    assert.equal(done.metrics, "MathML and TeX are ready");
    assert.match(done.count ?? "", /^7 \/ 7 chunks$/);
    assert.equal(done.source, "\\int_{-\\infty}^{\\infty} e^{-x^2}\\,dx = \\sqrt{\\pi}");
    assert.equal(done.code, done.source);
    assert.equal(done.error, null);
    assert.ok(done.svg, "streaming demo should keep an SVG after finishing");
    assert.ok(done.tex?.includes("\\int"), "finished stream should expose canonical TeX");
    assert.ok(done.mathml?.includes("<math"), "finished stream should expose MathML");
    assert.equal(done.disabled, false);
    await page.click('[data-stream-preset="typst"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("#stream-formula");
      return formula?.getAttribute("format") === "typst-math" &&
        formula?.getAttribute("source") === "frac(a+b, c)" &&
        document.querySelector("[data-stream-root]")?.getAttribute("data-stream-state") === "ready";
    });
    const typst = await page.evaluate(() => ({
      pressed: Array.from(document.querySelectorAll("[data-stream-preset]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-stream-preset")),
      format: document.querySelector("[data-stream-format]")?.textContent?.trim(),
      code: document.querySelector("[data-stream-code]")?.textContent,
    }));
    assert.deepEqual(typst.pressed, ["typst"]);
    assert.equal(typst.format, "typst-math");
    assert.equal(typst.code, "frac(a+b, c)");
  });

  await pageCheck(desktop, "/demos/notes/", async (page) => {
    await page.waitForFunction(() => {
      const formulas = Array.from(document.querySelectorAll("[data-notes-preview] mathwright-formula"));
      return formulas.length === 5 && formulas.every((formula) => formula.shadowRoot?.querySelector("svg"));
    });
    const initial = await page.evaluate(() => ({
      status: document.querySelector("[data-notes-status]")?.textContent?.trim(),
      heading: document.querySelector("[data-notes-preview] h3")?.textContent?.trim(),
      display: document.querySelectorAll("[data-notes-preview] mathwright-formula[display]").length,
      inline: document.querySelectorAll("[data-notes-preview] mathwright-formula:not([display])").length,
      selectable: document.querySelectorAll("[data-notes-preview] mathwright-formula[selectable]").length,
    }));
    assert.equal(initial.status, "Formulas in preview: 5");
    assert.equal(initial.heading, "Bayes in one page");
    assert.equal(initial.display, 1);
    assert.equal(initial.inline, 4);
    assert.equal(initial.selectable, 5);
    await page.click('[data-notes-sample="gauss"]');
    await page.waitForFunction(() => {
      const formulas = Array.from(document.querySelectorAll("[data-notes-preview] mathwright-formula"));
      return document.querySelector("[data-notes-preview] h4")?.textContent?.trim() === "The Gaussian integral" &&
        formulas.length === 3 &&
        formulas.every((formula) => formula.shadowRoot?.querySelector("svg")) &&
        document.querySelector("[data-notes-status]")?.textContent?.trim() === "Formulas in preview: 3";
    });
    await page.fill("#notes-source", "Inline $x^2$ works.\n\n$$\\int_0^1 x\\,dx = \\frac{1}{2}$$");
    await page.waitForFunction(() => {
      const formulas = Array.from(document.querySelectorAll("[data-notes-preview] mathwright-formula"));
      return formulas.length === 2 &&
        formulas.every((formula) => formula.shadowRoot?.querySelector("svg")) &&
        document.querySelector("[data-notes-preview] p")?.textContent?.includes("Inline") &&
        document.querySelector("[data-notes-status]")?.textContent?.trim() === "Formulas in preview: 2";
    });
    const edited = await page.evaluate(() => ({
      pressed: Array.from(document.querySelectorAll("[data-notes-sample]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-notes-sample")),
      display: document.querySelectorAll("[data-notes-preview] mathwright-formula[display]").length,
      errors: document.querySelectorAll("[data-notes-preview] mathwright-formula[data-error]").length,
    }));
    assert.deepEqual(edited.pressed, ["gauss"]);
    assert.equal(edited.display, 1);
    assert.equal(edited.errors, 0);
  });

  await pageCheck(desktop, "/demos/text/", async (page) => {
    await page.waitForFunction(() => {
      const formula = document.querySelector("#text-formula");
      return Boolean(formula?.shadowRoot?.querySelector("svg")) &&
        Boolean(formula?.shadowRoot?.querySelector(".mw-text-layer")) &&
        document.querySelector("[data-text-pdf-tounicode]")?.textContent?.trim() === "all glyphs" &&
        !document.querySelector("[data-text-pdf-open]")?.disabled;
    });
    const initial = await page.evaluate(() => ({
      pathSize: document.querySelector("[data-text-pdf-path-size]")?.textContent?.trim(),
      textSize: document.querySelector("[data-text-pdf-text-size]")?.textContent?.trim(),
      toUnicode: document.querySelector("[data-text-pdf-tounicode]")?.textContent?.trim(),
      status: document.querySelector("[data-text-pdf-status]")?.textContent?.trim(),
      code: document.querySelector("[data-text-code]")?.textContent ?? "",
      label: document.querySelector("#text-formula")?.shadowRoot?.querySelector("svg")?.getAttribute("aria-label"),
      selectable: document.querySelector("#text-formula")?.shadowRoot?.querySelector(".mw-text-layer")?.textContent ?? "",
      previewSrc: document.querySelector("[data-text-pdf-frame]")?.getAttribute("src") ?? "",
      previewHidden: Boolean(document.querySelector("[data-text-pdf-frame]")?.hidden),
      input: document.querySelector("#text-label")?.value,
      pressed: Array.from(document.querySelectorAll("[data-text-preset]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-text-preset")),
    }));
    assert.match(initial.pathSize ?? "", /\d[\d,]* B$/);
    assert.match(initial.textSize ?? "", /\d[\d,]* B$/);
    assert.equal(initial.toUnicode, "all glyphs");
    assert.equal(initial.status, "PDFs ready");
    assert.ok(initial.code.includes("\\sqrt"));
    assert.ok(initial.label?.includes("quadratic formula"));
    assert.ok(initial.selectable.includes("\\frac"), "live page selection layer carries canonical TeX");
    assert.ok(initial.previewSrc.startsWith("blob:"), "selectable PDF preview is embedded from a blob URL");
    assert.equal(initial.previewHidden, false, "embedded selectable PDF preview is visible");
    assert.equal(initial.input, initial.label);
    assert.deepEqual(initial.pressed, ["quadratic"]);

    const formulaBox = await page.evaluate(() => {
      const formula = document.querySelector("#text-formula");
      const layer = formula?.shadowRoot?.querySelector(".mw-text-layer");
      const rect = layer?.getBoundingClientRect();
      return rect ? { x: rect.x, y: rect.y, width: rect.width, height: rect.height } : null;
    });
    assert.ok(formulaBox && formulaBox.width > 0 && formulaBox.height > 0);
    const dragY = formulaBox.y + 8;
    await page.mouse.move(formulaBox.x + 2, dragY);
    await page.mouse.down();
    await page.mouse.move(formulaBox.x + formulaBox.width - 2, formulaBox.y + formulaBox.height - 8, { steps: 10 });
    await page.mouse.move(formulaBox.x + formulaBox.width - 2, formulaBox.y + formulaBox.height - 2, { steps: 5 });
    await page.mouse.up();
    const dragged = await page.evaluate(() => window.getSelection()?.toString() ?? "");
    assert.ok(dragged.includes("\\frac"), "mouse drag selects canonical TeX from the live formula");
    await page.evaluate(() => window.getSelection()?.removeAllRanges());

    const openedPdf = await page.evaluate(async () => {
      const button = document.querySelector("[data-text-pdf-open]");
      if (!button || button.disabled) throw new Error("PDF button is not ready");
      const original = window.open;
      let opened = "";
      window.open = (url) => {
        opened = String(url ?? "");
        return null;
      };
      button.click();
      window.open = original;
      const bytes = new Uint8Array(await (await fetch(opened)).arrayBuffer());
      const head = String.fromCharCode(...bytes.subarray(0, 8));
      const text = String.fromCharCode(...bytes);
      return {
        opened,
        head,
        size: bytes.length,
        hasToUnicode: text.includes("/ToUnicode"),
        hasActualText: text.includes("/ActualText"),
      };
    });
    assert.ok(openedPdf.opened.startsWith("blob:"), "selectable PDF should open from a blob URL");
    assert.ok(openedPdf.head.startsWith("%PDF-1."), "opened artifact should be a PDF document");
    assert.ok(openedPdf.size > 500);
    assert.equal(openedPdf.hasToUnicode, true, "selectable PDF has ToUnicode");
    assert.equal(openedPdf.hasActualText, false, "selectable PDF omits root ActualText");

    await page.click('[data-text-tab="mathml"]');
    await page.waitForFunction(() => (document.querySelector("[data-text-code]")?.textContent ?? "").startsWith("<math"));
    const mathml = await page.evaluate(() => ({
      code: document.querySelector("[data-text-code]")?.textContent ?? "",
      pressed: Array.from(document.querySelectorAll("[data-text-tab]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-text-tab")),
    }));
    assert.ok(mathml.code.includes("<mfrac>"), "MathML tab should expose the fraction markup");
    assert.deepEqual(mathml.pressed, ["mathml"]);

    await page.fill("#text-label", "The quadratic formula, read aloud.");
    await page.waitForFunction(() => {
      const svg = document.querySelector("#text-formula")?.shadowRoot?.querySelector("svg");
      return svg?.getAttribute("aria-label") === "The quadratic formula, read aloud.";
    });

    await page.click('[data-text-preset="euler"]');
    const eulerSource = String.raw`e^{i\pi} + 1 = 0`;
    await page.waitForFunction((source) => {
      const formula = document.querySelector("#text-formula");
      return formula?.getAttribute("source") === source &&
        formula?.shadowRoot?.querySelector("svg")?.getAttribute("aria-label") === "e to the i pi plus one equals zero." &&
        document.querySelector("[data-text-pdf-tounicode]")?.textContent?.trim() === "all glyphs" &&
        !document.querySelector("[data-text-pdf-open]")?.disabled;
    }, eulerSource);
    await page.click('[data-text-tab="tex"]');
    await page.waitForFunction(() => {
      const text = document.querySelector("[data-text-code]")?.textContent ?? "";
      return text.includes("\\pi") && text.includes("= 0");
    });
    const euler = await page.evaluate(() => ({
      pressed: Array.from(document.querySelectorAll("[data-text-preset]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-text-preset")),
      tab: Array.from(document.querySelectorAll("[data-text-tab]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-text-tab")),
      errors: document.querySelector("#text-formula")?.getAttribute("data-error"),
    }));
    assert.deepEqual(euler.pressed, ["euler"]);
    assert.deepEqual(euler.tab, ["tex"]);
    assert.equal(euler.errors, null);
  });

  await pageCheck(desktop, "/demos/sync/", async (page) => {
    await page.waitForFunction(() => {
      const formula = document.querySelector("#sync-formula");
      return Boolean(formula?.shadowRoot?.querySelector(".mw-source-overlay")) &&
        formula?.getSourceRegions?.().length > 0;
    });
    const initial = await page.evaluate(() => {
      const formula = document.querySelector("#sync-formula");
      return {
        source: formula.source,
        regions: formula.getSourceRegions().length,
        overlay: Boolean(formula.shadowRoot.querySelector(".mw-source-overlay")),
        status: document.querySelector("[data-sync-status]")?.textContent?.trim(),
        badge: document.querySelector("[data-sync-badge]")?.textContent?.trim(),
        mark: document.querySelector("[data-sync-mark]")?.textContent ?? "",
        errors: formula.getAttribute("data-error"),
      };
    });
    assert.equal(initial.source, "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}");
    assert.ok(initial.regions > 0);
    assert.equal(initial.overlay, true);
    assert.equal(initial.status, "Hover a symbol or select source text");
    assert.equal(initial.badge, "source-sync");
    assert.equal(initial.mark, "");
    assert.equal(initial.errors, null);

    const target = await page.evaluate(async () => {
      const formula = document.querySelector("#sync-formula");
      const svg = formula.shadowRoot.querySelector("svg");
      const regions = formula.getSourceRegions();
      const region = regions.find((item) => item.role === "atom" && item.span.end > item.span.start);
      if (!region) throw new Error("source-sync atom region not found");
      const metrics = await formula.measure();
      const point = svg.createSVGPoint();
      point.x = ((region.bounds.left + region.bounds.right) / 2) * 16;
      point.y = (metrics.ascent - (region.bounds.top + region.bounds.bottom) / 2) * 16;
      const client = point.matrixTransform(svg.getScreenCTM());
      return { clientX: client.x, clientY: client.y, span: region.span };
    });

    await page.mouse.move(target.clientX, target.clientY);
    await page.waitForFunction(() => (document.querySelector("[data-sync-status]")?.textContent ?? "").includes("hover"));
    const hover = await page.evaluate((span) => {
      const formula = document.querySelector("#sync-formula");
      return {
        mark: document.querySelector("[data-sync-mark]")?.textContent ?? "",
        expected: formula.source.slice(span.start, span.end),
        status: document.querySelector("[data-sync-status]")?.textContent?.trim(),
        badge: document.querySelector("[data-sync-badge]")?.textContent?.trim(),
        path: formula.shadowRoot.querySelector(".mw-source-hover")?.getAttribute("d") ?? "",
      };
    }, target.span);
    assert.equal(hover.mark, hover.expected, "hovering the formula highlights the matching TeX substring");
    assert.ok(hover.status.includes("hover"), "hover status names the interaction");
    assert.ok(hover.badge.includes("span"), "hover updates the span badge");
    assert.ok(hover.path.length > 0, "hover draws a formula region");

    await page.mouse.click(target.clientX, target.clientY);
    await page.mouse.move(2, 2);
    await page.waitForFunction(() => (document.querySelector("[data-sync-status]")?.textContent ?? "").includes("pick"));
    const picked = await page.evaluate(() => {
      const formula = document.querySelector("#sync-formula");
      return {
        status: document.querySelector("[data-sync-status]")?.textContent?.trim(),
        mark: document.querySelector("[data-sync-mark]")?.textContent ?? "",
        path: formula.shadowRoot.querySelector(".mw-source-highlight")?.getAttribute("d") ?? "",
      };
    });
    assert.ok(picked.status.includes("pick"), "click pins the picked region");
    assert.ok(picked.mark.length > 0);
    assert.ok(picked.path.length > 0, "picked region stays highlighted after the pointer leaves");

    await page.evaluate(() => {
      const textarea = document.querySelector("#sync-source");
      textarea.focus();
      textarea.setSelectionRange(0, 1);
      textarea.dispatchEvent(new Event("select", { bubbles: true }));
    });
    const selected = await page.evaluate(() => ({
      status: document.querySelector("[data-sync-status]")?.textContent?.trim(),
      mark: document.querySelector("[data-sync-mark]")?.textContent ?? "",
      badge: document.querySelector("[data-sync-badge]")?.textContent?.trim(),
      path: document.querySelector("#sync-formula")?.shadowRoot?.querySelector(".mw-source-highlight")?.getAttribute("d") ?? "",
    }));
    assert.ok(selected.status.includes("selection"), "source selection updates the readout");
    assert.equal(selected.mark, "x");
    assert.equal(selected.badge, "span 0..1");
    assert.ok(selected.path.length > 0, "source selection highlights the formula");

    await page.fill("#sync-source", "\\sqrt{y}");
    await page.waitForFunction(() => {
      const formula = document.querySelector("#sync-formula");
      return formula?.getAttribute("source") === "\\sqrt{y}" &&
        formula?.getSourceRegions?.().length > 0 &&
        document.querySelector("[data-sync-status]")?.textContent?.trim() === "Hover a symbol or select source text";
    });
    const edited = await page.evaluate(() => {
      const formula = document.querySelector("#sync-formula");
      return {
        source: formula.source,
        mark: document.querySelector("[data-sync-mark]")?.textContent ?? "",
        overlay: Boolean(formula.shadowRoot.querySelector(".mw-source-overlay")),
        regions: formula.getSourceRegions().length,
        error: formula.getAttribute("data-error"),
      };
    });
    assert.equal(edited.source, "\\sqrt{y}");
    assert.equal(edited.mark, "");
    assert.equal(edited.overlay, true);
    assert.ok(edited.regions > 0);
    assert.equal(edited.error, null);
  });

  await pageCheck(desktop, "/demos/mathml/", async (page) => {
    await page.waitForFunction(() => {
      const formula = document.querySelector("#mathml-formula");
      const native = document.querySelector("[data-mathml-native]");
      const code = document.querySelector("[data-mathml-code]");
      return Boolean(formula?.shadowRoot?.querySelector("svg")) &&
        Boolean(native?.querySelector("math mfrac")) &&
        (code?.textContent ?? "").includes("<mfrac>");
    });
    const initial = await page.evaluate(() => {
      const formula = document.querySelector("#mathml-formula");
      const native = document.querySelector("[data-mathml-native]");
      return {
        svg: Boolean(formula?.shadowRoot?.querySelector("svg")),
        nativeTag: native?.querySelector("math")?.tagName ?? "",
        nativeDisplay: native?.querySelector("math")?.getAttribute("display"),
        nativeFont: getComputedStyle(native.querySelector("math")).fontFamily,
        fontRequested: performance.getEntriesByType("resource").some((entry) =>
          entry.name.endsWith("/assets/fonts/latinmodern-math.otf"),
        ),
        fontLoaded: document.fonts.check('16px "Mathwright Latin Modern Math"'),
        code: document.querySelector("[data-mathml-code]")?.textContent ?? "",
        source: document.querySelector("#mathml-source")?.value,
        pressed: Array.from(document.querySelectorAll("[data-mathml-preset]"))
          .filter((button) => button.getAttribute("aria-pressed") === "true")
          .map((button) => button.getAttribute("data-mathml-preset")),
      };
    });
    assert.equal(initial.svg, true);
    assert.equal(initial.nativeTag, "math");
    assert.equal(initial.nativeDisplay, "block");
    assert.match(initial.nativeFont, /Mathwright Latin Modern Math/);
    assert.equal(initial.fontRequested, true, "native MathML should use the bundled webfont");
    assert.equal(initial.fontLoaded, true, "native MathML should load the bundled webfont");
    assert.ok(initial.code.includes("<mfrac>"));
    assert.ok(initial.source?.includes("\\frac"));
    assert.deepEqual(initial.pressed, ["quadratic"]);

    await page.click('[data-mathml-preset="gauss"]');
    await page.waitForFunction(() => {
      const formula = document.querySelector("#mathml-formula");
      const native = document.querySelector("[data-mathml-native]");
      return Boolean(formula?.shadowRoot?.querySelector("svg")) &&
        formula?.getAttribute("source")?.includes("\\int") &&
        native?.textContent?.includes("∫") &&
        (document.querySelector("[data-mathml-code]")?.textContent ?? "").includes("<msubsup>");
    });
    const gauss = await page.evaluate(() => ({
      pressed: Array.from(document.querySelectorAll("[data-mathml-preset]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-mathml-preset")),
      source: document.querySelector("#mathml-source")?.value,
      ariaLabel: document.querySelector("#mathml-formula")?.shadowRoot?.querySelector("svg")?.getAttribute("aria-label"),
    }));
    assert.deepEqual(gauss.pressed, ["gauss"]);
    assert.ok(gauss.source?.includes("\\int"));
    assert.ok(gauss.ariaLabel?.includes("integral"));

    await page.fill("#mathml-source", "\\sqrt{y}");
    await page.waitForFunction(() => {
      const formula = document.querySelector("#mathml-formula");
      const native = document.querySelector("[data-mathml-native]");
      return Boolean(formula?.shadowRoot?.querySelector("svg")) &&
        Boolean(native?.querySelector("math msqrt")) &&
        (document.querySelector("[data-mathml-code]")?.textContent ?? "").includes("<msqrt>");
    });
    const edited = await page.evaluate(() => ({
      pressed: Array.from(document.querySelectorAll("[data-mathml-preset]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-mathml-preset")),
      ariaLabel: document.querySelector("#mathml-formula")?.shadowRoot?.querySelector("svg")?.getAttribute("aria-label"),
    }));
    assert.deepEqual(edited.pressed, []);
    assert.equal(edited.ariaLabel, "\\sqrt{y}");

    await page.fill("#mathml-source", "\\frac{a}{");
    await page.waitForFunction(() => document.querySelector("#mathml-formula")?.hasAttribute("data-error") === true);
    const invalid = await page.evaluate(() => ({
      native: document.querySelector("[data-mathml-native]")?.textContent?.trim(),
      code: document.querySelector("[data-mathml-code]")?.textContent?.trim(),
    }));
    assert.match(invalid.native ?? "", /Fix the TeX source/);
    assert.equal(invalid.code, "…");
  });

  await pageCheck(desktop, "/demos/formats/", async (page) => {
    await page.waitForFunction(() => {
      const root = document.querySelector("[data-formats-root]");
      const outputs = ["tex", "unicodemath", "omml", "mathml"].map(
        (key) => document.querySelector(`[data-formats-output="${key}"]`)?.textContent?.trim() ?? "",
      );
      return root?.getAttribute("data-state") === "ready" &&
        outputs.every((text) => text.length > 0 && text !== "…") &&
        Boolean(document.querySelector("#formats-formula")?.shadowRoot?.querySelector("svg")) &&
        document.querySelectorAll("[data-formats-diagnostic]").length === 0;
    });
    const initial = await page.evaluate(() => {
      const output = (key) => document.querySelector(`[data-formats-output="${key}"]`)?.textContent ?? "";
      const loss = (key) => document.querySelector(`[data-formats-badge="${key}"]`)?.getAttribute("data-loss-count");
      return {
        source: document.querySelector("#formats-source")?.value ?? "",
        pressed: Array.from(document.querySelectorAll("[data-formats-preset]"))
          .filter((button) => button.getAttribute("aria-pressed") === "true")
          .map((button) => button.getAttribute("data-formats-preset")),
        tex: output("tex"),
        unicodemath: output("unicodemath"),
        omml: output("omml"),
        mathml: output("mathml"),
        losses: { tex: loss("tex"), unicodemath: loss("unicodemath"), omml: loss("omml") },
        summary: document.querySelector("[data-formats-summary]")?.textContent?.trim(),
        status: document.querySelector("[data-formats-status]")?.textContent?.trim(),
      };
    });
    assert.deepEqual(initial.pressed, ["euler"]);
    assert.ok(initial.source.includes("e^{i\\pi}"));
    assert.ok(initial.tex.includes("e^{i \\pi}"));
    assert.ok(initial.unicodemath.includes("e^{i π}") && !initial.unicodemath.includes("\\frac"));
    assert.ok(initial.omml.startsWith("<m:oMathPara") && initial.omml.includes("<m:oMath>") && initial.omml.includes("<m:sSup>"));
    assert.ok(initial.mathml.startsWith("<math") && initial.mathml.includes("<msup>"));
    assert.deepEqual(initial.losses, { tex: "0", unicodemath: "0", omml: "0" });
    assert.equal(initial.summary, "No losses or warnings for this formula.");
    assert.equal(initial.status, "Formats ready");

    await page.click('[data-formats-preset="mean"]');
    await page.waitForFunction(() => {
      const root = document.querySelector("[data-formats-root]");
      const diagnostics = Array.from(document.querySelectorAll("[data-formats-diagnostic]"));
      return root?.getAttribute("data-state") === "ready" &&
        document.querySelector("#formats-source")?.value.includes("\\bar{x}") &&
        document.querySelector('[data-formats-output="tex"]')?.textContent.includes("\\bar{x}") &&
        document.querySelector('[data-formats-output="unicodemath"]')?.textContent.includes("bar{") &&
        document.querySelector('[data-formats-output="omml"]')?.textContent.includes("<m:bar>") &&
        document.querySelector('[data-formats-badge="unicodemath"]')?.getAttribute("data-loss-count") === "1" &&
        document.querySelector('[data-formats-badge="omml"]')?.getAttribute("data-loss-count") === "1" &&
        diagnostics.some((item) => item.dataset.format === "unicodemath" && item.textContent.includes("accent_as_notation")) &&
        diagnostics.some((item) => item.dataset.format === "omml" && item.textContent.includes("accent_approx"));
    });
    const mean = await page.evaluate(() => ({
      pressed: Array.from(document.querySelectorAll("[data-formats-preset]"))
        .filter((button) => button.getAttribute("aria-pressed") === "true")
        .map((button) => button.getAttribute("data-formats-preset")),
      diagnostics: document.querySelectorAll("[data-formats-diagnostic]").length,
      summary: document.querySelector("[data-formats-summary]")?.textContent?.trim(),
      source: document.querySelector("#formats-source")?.value ?? "",
    }));
    assert.deepEqual(mean.pressed, ["mean"]);
    assert.ok(mean.source.includes("\\bar{x}"));
    assert.ok(mean.diagnostics >= 2);
    assert.match(mean.summary ?? "", /Losses: 2/);

    await page.click('[data-formats-preset="cases"]');
    await page.waitForFunction(() => {
      const diagnostics = Array.from(document.querySelectorAll("[data-formats-diagnostic]"));
      return document.querySelector("#formats-source")?.value.includes("\\begin{cases}") &&
        Number(document.querySelector('[data-formats-badge="unicodemath"]')?.getAttribute("data-loss-count")) >= 1 &&
        Number(document.querySelector('[data-formats-badge="omml"]')?.getAttribute("data-loss-count")) >= 1 &&
        diagnostics.some((item) => item.dataset.format === "unicodemath" && item.textContent.includes("grid_kind_approx")) &&
        diagnostics.some((item) => item.dataset.format === "omml" && item.textContent.includes("grid_kind_approx"));
    });

    await page.fill("#formats-source", "\\sqrt{y}");
    await page.waitForFunction(() => {
      const root = document.querySelector("[data-formats-root]");
      return root?.getAttribute("data-state") === "ready" &&
        document.querySelector('[data-formats-output="tex"]')?.textContent.trim() === "\\sqrt{y}" &&
        document.querySelector('[data-formats-output="mathml"]')?.textContent.includes("<msqrt>") &&
        document.querySelectorAll("[data-formats-diagnostic]").length === 0 &&
        Array.from(document.querySelectorAll("[data-formats-preset]")).every(
          (button) => button.getAttribute("aria-pressed") === "false",
        );
    });
    const edited = await page.evaluate(() => ({
      tex: document.querySelector('[data-formats-output="tex"]')?.textContent?.trim(),
      unicodemath: document.querySelector('[data-formats-output="unicodemath"]')?.textContent?.trim(),
      omml: document.querySelector('[data-formats-output="omml"]')?.textContent?.trim(),
      mathml: document.querySelector('[data-formats-output="mathml"]')?.textContent?.trim(),
      ariaLabel: document.querySelector("#formats-formula")?.shadowRoot?.querySelector("svg")?.getAttribute("aria-label"),
    }));
    assert.equal(edited.tex, "\\sqrt{y}");
    assert.ok(edited.unicodemath?.includes("√"));
    assert.ok(edited.omml?.startsWith("<m:oMathPara") && edited.omml?.includes("<m:rad>"));
    assert.ok(edited.mathml?.includes("<msqrt>"));
    assert.equal(edited.ariaLabel, "\\sqrt{y}");

    await page.fill("#formats-source", "\\frac{a}{");
    await page.waitForFunction(() => {
      const root = document.querySelector("[data-formats-root]");
      const error = document.querySelector('[data-formats-diagnostic][data-kind="error"]');
      return root?.getAttribute("data-state") === "error" &&
        document.querySelector("#formats-formula")?.hasAttribute("data-error") === true &&
        Boolean(error) &&
        document.querySelector('[data-formats-output="tex"]')?.textContent?.trim() === "…" &&
        document.querySelector("[data-formats-status]")?.textContent?.trim() === "TeX error";
    });
    const invalid = await page.evaluate(() => ({
      summary: document.querySelector("[data-formats-summary]")?.textContent?.trim(),
      errorCode: document.querySelector('[data-formats-diagnostic][data-kind="error"] code')?.textContent ?? "",
      outputs: Array.from(document.querySelectorAll("[data-formats-output]")).map(
        (node) => node.textContent?.trim() ?? "",
      ),
    }));
    assert.match(invalid.summary ?? "", /Fix the TeX source/);
    assert.ok(invalid.errorCode.length > 0);
    assert.ok(invalid.outputs.every((text) => text === "…"));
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
    const mobileCopyButton = page.locator("#quick-tabs [data-code-copy]");
    const mobileCopy = await mobileCopyButton.evaluate((el) => ({
      inBody: el.parentElement?.classList.contains("mw-code__body") ?? false,
      iconVisible: getComputedStyle(el.querySelector(".mw-code__copy-icon-copy")).display !== "none",
    }));
    assert.equal(mobileCopy.inBody, true);
    assert.equal(mobileCopy.iconVisible, true);
    await mobileCopyButton.click();
    await page.waitForFunction(() => document.querySelector("#quick-tabs [data-code-copy]")?.dataset.copied === "true");
    const mobileCopied = await mobileCopyButton.evaluate((el) => ({
      checkVisible: getComputedStyle(el.querySelector(".mw-code__copy-icon-check")).display !== "none",
      copyVisible: getComputedStyle(el.querySelector(".mw-code__copy-icon-copy")).display !== "none",
      aria: el.getAttribute("aria-label"),
    }));
    assert.equal(mobileCopied.checkVisible, true);
    assert.equal(mobileCopied.copyVisible, false);
    assert.equal(mobileCopied.aria, "Copied");
    const mobileCodeFrame = await page.evaluate(() => {
      const group = document.querySelector("#quick-tabs");
      const frame = group?.querySelector(".mw-code__frame");
      return {
        groupHeight: group?.getBoundingClientRect().height ?? 0,
        frameHeight: frame?.getBoundingClientRect().height ?? 0,
      };
    });
    assert.equal(mobileCodeFrame.frameHeight, mobileCodeFrame.groupHeight, "mobile code card should fit the active panel without reserved blank height");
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
    assert.deepEqual(nav.labels, ["Главная", "Документация", "Демо", "Playground"]);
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

  for (const route of [
    "/demos/",
    "/ru/demos/",
    "/demos/article/",
    "/demos/explorer/",
    "/demos/stream/",
    "/demos/notes/",
    "/demos/text/",
    "/demos/sync/",
    "/demos/mathml/",
    "/demos/formats/",
    "/ru/demos/formats/",
    "/demos/overflow/",
    "/ru/demos/overflow/",
  ]) {
    await pageCheck(mobile, route, async (page) => {
      await page.waitForSelector(".mw-head");
      await page.waitForFunction(() => {
        const elements = Array.from(document.querySelectorAll("mathwright-formula"));
        return elements.length > 0 && elements.every((element) => element.shadowRoot?.querySelector("svg"));
      }, null, { timeout: 20000 });
      await assertNoOverflow(page, `mobile ${route}`);
    });
  }

  for (const route of ["/demos/inline-fragments/", "/ru/demos/inline-fragments/"]) {
    await pageCheck(mobile, route, async (page) => {
      await page.waitForFunction(() => {
        const root = document.querySelector("#inline-fragments-root");
        return root?.getAttribute("data-state") === "ready" && document.querySelectorAll(".ex-inline-fragment").length > 0;
      }, null, { timeout: 20000 });
      const lineCount = await page.evaluate(() =>
        Number(document.querySelector("#fragments-lines-count")?.textContent ?? "0"),
      );
      assert.ok(lineCount > 1);
      await assertNoOverflow(page, `mobile ${route}`);
    });
  }

  await pageCheck(mobile, "/demos/", async (page) => {
    await page.waitForFunction(() => document.querySelectorAll(".ex-card").length === 11);
    await page.locator('[data-demo-slug="text"] .ex-card__stage').click();
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === true);
    await page.frameLocator("#demo-modal iframe").locator("#text-formula").waitFor();
    const bounds = await page.evaluate(() => {
      const rect = document.getElementById("demo-modal")?.getBoundingClientRect();
      return {
        left: rect?.left ?? 0,
        right: rect?.right ?? 0,
        top: rect?.top ?? 0,
        bottom: rect?.bottom ?? 0,
        width: window.innerWidth,
        height: window.innerHeight,
      };
    });
    assert.ok(bounds.left >= 0 && bounds.right <= bounds.width + 0.5, "mobile modal should fit horizontally");
    assert.ok(bounds.top >= 0 && bounds.bottom <= bounds.height + 0.5, "mobile modal should fit vertically");
    await assertNoOverflow(page, "mobile /demos/ modal");
    await page.click("[data-demo-close]");
    await page.waitForFunction(() => document.getElementById("demo-modal")?.open === false);
  });

  await mobile.close();
  await desktop.close();
  console.log(`browser checks ok: ${checks} pages`);
} finally {
  await browser.close();
  await new Promise((resolveClose) => server.close(resolveClose));
}
