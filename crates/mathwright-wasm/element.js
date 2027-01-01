// Framework-agnostic <mathwright-formula> custom element for the browser.
// The module is SSR-safe: top-level code never touches window, document, HTMLElement or customElements.

import {
  DEFAULT_FORMAT,
  DEFAULT_PX_PER_EM,
  OBSERVED_ATTRIBUTES,
  SSR_SCHEMA,
  ELEMENT_SHADOW_CSS,
  TEXT_LAYER_CLASS,
  TEXT_LAYER_STYLE,
  assetError,
  computeSsrKey,
  elementError,
  errorMessage,
  formatSvgMarkup,
  invalidArgumentError,
  normalizeColor,
  normalizeCopyMode,
  normalizeError,
  normalizeFit,
  normalizeTextFontUrls,
  normalizeWrapAlign,
  normalizeWrapWidth,
  trimEm,
} from "./element-shared.js";

const TAG_NAME = "mathwright-formula";
const DEFAULT_FONT_URL = new URL("./fonts/latinmodern-math.otf", import.meta.url).href;
const SVG_NS = "http://www.w3.org/2000/svg";
const SOURCE_OVERLAY_CLASS = "mw-source-overlay";
const SOURCE_HOVER_CLASS = "mw-source-hover";
const SOURCE_HIGHLIGHT_CLASS = "mw-source-highlight";

let realmPromise = null;
let sharedShadowSheet;

function getShadowSheet() {
  if (sharedShadowSheet !== undefined) return sharedShadowSheet;
  sharedShadowSheet = null;
  if (typeof CSSStyleSheet === "undefined") return null;
  try {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(ELEMENT_SHADOW_CSS);
    sharedShadowSheet = sheet;
  } catch {
    sharedShadowSheet = null;
  }
  return sharedShadowSheet;
}

function ensureShadowRoot(element) {
  if (element._shadowRoot) return element._shadowRoot;
  let root = element.shadowRoot;
  if (!root) {
    try {
      root = element.attachShadow({ mode: "open" });
    } catch {
      root = null;
    }
  }
  element._shadowRoot = root;
  if (root) {
    const sheet = getShadowSheet();
    if (sheet && "adoptedStyleSheets" in root) {
      root.adoptedStyleSheets = [sheet];
    }
  }
  return root;
}

async function ensureRealm() {
  if (!realmPromise) {
    realmPromise = (async () => {
      let module;
      try {
        module = await import("./slim/mathwright_wasm.js");
        await module.default();
      } catch (error) {
        throw assetError(`failed to initialize Mathwright WASM: ${errorMessage(error)}`, error);
      }
      let engine;
      try {
        engine = new module.MathwrightEngine({ cacheEntries: 16 });
      } catch (error) {
        throw assetError(`failed to create Mathwright engine: ${errorMessage(error)}`, error);
      }
      return {
        engine,
        fontIds: new Map(),
        fontLoads: new Map(),
        textFontIds: new Map(),
        textFontLoads: new Map(),
        queue: Promise.resolve(),
      };
    })();
    realmPromise = realmPromise.catch((error) => {
      realmPromise = null;
      throw error;
    });
  }
  return realmPromise;
}

async function fetchFontBytes(url, kind = "math") {
  let response;
  try {
    response = await fetch(url);
  } catch (error) {
    throw assetError(`failed to load ${kind} font ${url}: ${errorMessage(error)}`, error);
  }
  if (!response.ok) {
    throw assetError(`failed to load ${kind} font ${url}: HTTP ${response.status}`);
  }
  try {
    return new Uint8Array(await response.arrayBuffer());
  } catch (error) {
    throw assetError(`failed to read ${kind} font ${url}: ${errorMessage(error)}`, error);
  }
}

async function fontIdFor(realm, url) {
  if (realm.fontIds.has(url)) return realm.fontIds.get(url);
  if (!realm.fontLoads.has(url)) {
    const load = (async () => {
      const bytes = await fetchFontBytes(url);
      let id;
      try {
        const name = new URL(url).pathname.split("/").pop() || "math-font";
        id = realm.engine.registerFont(name, bytes);
      } catch (error) {
        throw normalizeError(error);
      }
      realm.fontIds.set(url, id);
      return id;
    })();
    realm.fontLoads.set(url, load);
    load.catch(() => {
      realm.fontLoads.delete(url);
    });
  }
  return realm.fontLoads.get(url);
}

async function textFontIdFor(realm, url) {
  if (realm.textFontIds.has(url)) return realm.textFontIds.get(url);
  if (!realm.textFontLoads.has(url)) {
    const load = (async () => {
      const bytes = await fetchFontBytes(url, "text");
      let id;
      try {
        const name = new URL(url).pathname.split("/").pop() || "text-font";
        id = realm.engine.registerTextFont(name, bytes);
      } catch (error) {
        throw normalizeError(error);
      }
      realm.textFontIds.set(url, id);
      return id;
    })();
    realm.textFontLoads.set(url, load);
    load.catch(() => {
      realm.textFontLoads.delete(url);
    });
  }
  return realm.textFontLoads.get(url);
}

function textFontUrlsFromElement(element) {
  const urls = normalizeTextFontUrls(element.getAttribute("text-font-url"));
  return urls.map((value) => {
    try {
      return new URL(value, document.baseURI).href;
    } catch {
      throw invalidArgumentError(`invalid text-font-url ${JSON.stringify(value)}`);
    }
  });
}

async function textFontIdsFor(realm, urls) {
  const ids = [];
  for (const url of urls) {
    ids.push(await textFontIdFor(realm, url));
  }
  return ids;
}

function applyTextFontChain(realm, ids) {
  if (ids.length === 0) {
    realm.engine.clearDefaultTextFont();
    realm.engine.clearTextFontFallbacks();
    return;
  }
  realm.engine.setDefaultTextFont(ids[0]);
  if (ids.length > 1) {
    realm.engine.setTextFontFallbacks(ids.slice(1));
  } else {
    realm.engine.clearTextFontFallbacks();
  }
}

function enqueueRender(realm, task) {
  const run = realm.queue.then(task, task);
  realm.queue = run.then(
    () => undefined,
    () => undefined,
  );
  return run;
}

function normalizeIncomplete(parts) {
  if (!Array.isArray(parts)) return [];
  return parts.map((part) => ({
    code: String(part?.code ?? "incomplete"),
    message: String(part?.message ?? ""),
    span:
      part?.span && typeof part.span === "object"
        ? { start: Number(part.span.start), end: Number(part.span.end) }
        : null,
    byte_span:
      part?.byte_span && typeof part.byte_span === "object"
        ? { start: Number(part.byte_span.start), end: Number(part.byte_span.end) }
        : null,
  }));
}

function copyIncomplete(parts) {
  return parts.map((part) => ({
    code: part.code,
    message: part.message,
    span: part.span ? { ...part.span } : null,
    byte_span: part.byte_span ? { ...part.byte_span } : null,
  }));
}

function cloneSourceRegion(region) {
  return {
    block_id: region.block_id,
    ir_node: region.ir_node,
    role: region.role,
    depth: region.depth,
    span: { ...region.span },
    byte_span: { ...region.byte_span },
    bounds: { ...region.bounds },
  };
}

function cloneSourceRegions(regions) {
  return (regions ?? []).map((region) => cloneSourceRegion(region));
}

function normalizeSourceRegions(value) {
  const list = Array.isArray(value) ? value : Array.isArray(value?.regions) ? value.regions : [];
  return list.map((region) => ({
    block_id: Number(region?.block_id ?? 0),
    ir_node:
      region?.ir_node === null || region?.ir_node === undefined ? null : Number(region.ir_node),
    role: String(region?.role ?? ""),
    depth: Number(region?.depth ?? 0),
    span: {
      start: Number(region?.span?.start ?? 0),
      end: Number(region?.span?.end ?? 0),
    },
    byte_span: {
      start: Number(region?.byte_span?.start ?? 0),
      end: Number(region?.byte_span?.end ?? 0),
    },
    bounds: {
      left: Number(region?.bounds?.left ?? 0),
      right: Number(region?.bounds?.right ?? 0),
      bottom: Number(region?.bounds?.bottom ?? 0),
      top: Number(region?.bounds?.top ?? 0),
    },
  }));
}

function normalizeHighlightSpan(value) {
  if (value === null || value === undefined) return null;
  if (typeof value !== "object") {
    throw invalidArgumentError("source highlight span must be an object or null");
  }
  const start = Number(value.start);
  const end = Number(value.end);
  if (
    !Number.isInteger(start) ||
    !Number.isInteger(end) ||
    start < 0 ||
    end < start
  ) {
    throw invalidArgumentError("source highlight span must have non-negative integer start and end");
  }
  return { start, end };
}

function formatSourceCoordinate(value) {
  if (!Number.isFinite(value)) return "0";
  return String(Number(value.toFixed(4)));
}

function sourceRectPath(region, ascent) {
  const { bounds } = region;
  const x = bounds.left * DEFAULT_PX_PER_EM;
  const y = (ascent - bounds.top) * DEFAULT_PX_PER_EM;
  const width = (bounds.right - bounds.left) * DEFAULT_PX_PER_EM;
  const height = (bounds.top - bounds.bottom) * DEFAULT_PX_PER_EM;
  if (!(width > 0) || !(height > 0)) return "";
  if (![x, y, width, height].every(Number.isFinite)) return "";
  return `M${formatSourceCoordinate(x)} ${formatSourceCoordinate(y)}H${formatSourceCoordinate(x + width)}V${formatSourceCoordinate(y + height)}H${formatSourceCoordinate(x)}Z`;
}

function sourceRegionsForSpan(regions, span) {
  if (!span || span.start === span.end) return [];
  const contained = regions.filter(
    (region) =>
      region.span.end > region.span.start &&
      region.span.start >= span.start &&
      region.span.end <= span.end,
  );
  if (contained.length > 0) return contained;
  return regions.filter(
    (region) =>
      region.span.end > region.span.start &&
      region.span.start < span.end &&
      region.span.end > span.start,
  );
}

function updateSourceOverlay(element) {
  const hoverPath = element._sourceHoverPath;
  const highlightPath = element._sourceHighlightPath;
  const ascent = element._sourceMetrics?.ascent;
  if (!hoverPath || !highlightPath || !Number.isFinite(ascent)) return;
  const setPath = (path, regions) => {
    const d = regions.map((region) => sourceRectPath(region, ascent)).join("");
    if (d.length > 0) path.setAttribute("d", d);
    else path.removeAttribute("d");
  };
  setPath(hoverPath, element._sourceHoverRegion ? [element._sourceHoverRegion] : []);
  setPath(
    highlightPath,
    element._sourceHighlightSpan
      ? sourceRegionsForSpan(element._sourceRegions ?? [], element._sourceHighlightSpan)
      : [],
  );
}

function sameSourceRegion(left, right) {
  if (left === right) return true;
  if (!left || !right) return false;
  return (
    left.block_id === right.block_id &&
    left.span.start === right.span.start &&
    left.span.end === right.span.end &&
    left.bounds.left === right.bounds.left &&
    left.bounds.right === right.bounds.right &&
    left.bounds.bottom === right.bounds.bottom &&
    left.bounds.top === right.bounds.top
  );
}

function setSourceHover(element, region) {
  if (sameSourceRegion(element._sourceHoverRegion, region)) return;
  element._sourceHoverRegion = region;
  updateSourceOverlay(element);
  element.dispatchEvent(
    new CustomEvent("mathwright-source-hover", {
      detail: region ? cloneSourceRegion(region) : null,
      bubbles: true,
      composed: true,
    }),
  );
}

function pickSourceRegion(regions, x, y) {
  let best = null;
  let bestArea = Infinity;
  for (const region of regions) {
    const bounds = region.bounds;
    if (
      !Number.isFinite(x) ||
      !Number.isFinite(y) ||
      x < bounds.left ||
      x > bounds.right ||
      y < bounds.bottom ||
      y > bounds.top
    ) {
      continue;
    }
    const area = (bounds.right - bounds.left) * (bounds.top - bounds.bottom);
    if (!best) {
      best = region;
      bestArea = area;
      continue;
    }
    const closerArea = area < bestArea - 1e-12;
    const sameArea = Math.abs(area - bestArea) <= 1e-12;
    if (
      closerArea ||
      (sameArea &&
        (region.depth > best.depth ||
          (region.depth === best.depth && region.block_id < best.block_id)))
    ) {
      best = region;
      bestArea = area;
    }
  }
  return best;
}

function sourcePointFromEvent(element, event) {
  const svg = element._sourceSvg;
  const ascent = element._sourceMetrics?.ascent;
  if (!svg || !Number.isFinite(ascent) || typeof svg.createSVGPoint !== "function") return null;
  const matrix = svg.getScreenCTM();
  if (!matrix) return null;
  let local;
  try {
    const point = svg.createSVGPoint();
    point.x = event.clientX;
    point.y = event.clientY;
    local = point.matrixTransform(matrix.inverse());
  } catch {
    return null;
  }
  return {
    x: local.x / DEFAULT_PX_PER_EM,
    y: ascent - local.y / DEFAULT_PX_PER_EM,
  };
}

function handleSourcePointerMove(element, event) {
  if (!element.hasAttribute("source-sync")) return;
  if (!element._sourceSvg || !Number.isFinite(element._sourceMetrics?.ascent)) {
    setSourceHover(element, null);
    return;
  }
  const point = sourcePointFromEvent(element, event);
  const region = point ? pickSourceRegion(element._sourceRegions ?? [], point.x, point.y) : null;
  setSourceHover(element, region);
}

function handleSourcePointerLeave(element) {
  if (element.hasAttribute("source-sync")) setSourceHover(element, null);
}

function emitSourcePick(element, region) {
  if (!region) return;
  element.dispatchEvent(
    new CustomEvent("mathwright-source-pick", {
      detail: cloneSourceRegion(region),
      bubbles: true,
      composed: true,
    }),
  );
}

function handleSourceClick(element, event) {
  if (!element.hasAttribute("source-sync")) return;
  const point = sourcePointFromEvent(element, event);
  if (!point) return;
  const region = pickSourceRegion(element._sourceRegions ?? [], point.x, point.y);
  if (region) emitSourcePick(element, region);
}

function handleSourceKeydown(element, event) {
  if (!element.hasAttribute("source-sync")) return;
  const seen = new Set();
  const regions = [];
  for (const region of element._sourceRegions ?? []) {
    const key = `${region.span.start}:${region.span.end}`;
    if (seen.has(key)) continue;
    seen.add(key);
    regions.push(region);
  }
  if (regions.length === 0) return;
  const current = element._sourceHoverRegion;
  let currentIndex = current
    ? regions.findIndex(
        (region) =>
          region.span.start === current.span.start &&
          region.span.end === current.span.end &&
          region.block_id === current.block_id,
      )
    : -1;
  if (currentIndex < 0 && current) {
    currentIndex = regions.findIndex(
      (region) =>
        region.span.start === current.span.start && region.span.end === current.span.end,
    );
  }
  switch (event.key) {
    case "ArrowRight":
    case "ArrowDown": {
      const index = currentIndex < 0 ? 0 : Math.min(currentIndex + 1, regions.length - 1);
      setSourceHover(element, regions[index]);
      event.preventDefault();
      break;
    }
    case "ArrowLeft":
    case "ArrowUp": {
      const index =
        currentIndex < 0 ? regions.length - 1 : Math.max(currentIndex - 1, 0);
      setSourceHover(element, regions[index]);
      event.preventDefault();
      break;
    }
    case "Enter":
    case " ": {
      if (current) {
        emitSourcePick(element, current);
        event.preventDefault();
      }
      break;
    }
    case "Escape": {
      setSourceHover(element, null);
      event.preventDefault();
      break;
    }
    default:
      break;
  }
}

function ensureSourceOverlay(element, svg, metrics, regions) {
  const group = document.createElementNS(SVG_NS, "g");
  group.setAttribute("class", SOURCE_OVERLAY_CLASS);
  group.setAttribute("aria-hidden", "true");
  group.setAttribute("pointer-events", "none");
  const hoverPath = document.createElementNS(SVG_NS, "path");
  hoverPath.setAttribute("class", SOURCE_HOVER_CLASS);
  hoverPath.setAttribute("fill", "currentColor");
  hoverPath.setAttribute("fill-opacity", "0.10");
  const highlightPath = document.createElementNS(SVG_NS, "path");
  highlightPath.setAttribute("class", SOURCE_HIGHLIGHT_CLASS);
  highlightPath.setAttribute("fill", "currentColor");
  highlightPath.setAttribute("fill-opacity", "0.18");
  group.appendChild(hoverPath);
  group.appendChild(highlightPath);
  svg.appendChild(group);
  svg.setAttribute("tabindex", "0");
  svg.classList.add("mw-source-svg");
  svg.addEventListener("keydown", (event) => handleSourceKeydown(element, event));
  svg.addEventListener("blur", () => {
    if (element._sourceHoverRegion) setSourceHover(element, null);
  });
  element._sourceSvg = svg;
  element._sourceMetrics = metrics;
  element._sourceRegions = regions;
  element._sourceOverlay = group;
  element._sourceHoverPath = hoverPath;
  element._sourceHighlightPath = highlightPath;
  updateSourceOverlay(element);
}

function resetSourceState(element) {
  const hadHover = Boolean(element._sourceHoverRegion);
  element._sourceSvg = null;
  element._sourceMetrics = null;
  element._sourceRegions = [];
  element._sourceOverlay = null;
  element._sourceHoverPath = null;
  element._sourceHighlightPath = null;
  element._sourceHoverRegion = null;
  element._sourceHighlightSpan = null;
  if (hadHover) {
    element.dispatchEvent(
      new CustomEvent("mathwright-source-hover", {
        detail: null,
        bubbles: true,
        composed: true,
      }),
    );
  }
}

function parseSvg(svgText) {
  const document = globalThis.document;
  const parsed = new DOMParser().parseFromString(svgText, "image/svg+xml");
  const root = parsed.documentElement;
  if (!root || root.localName !== "svg" || parsed.querySelector("parsererror")) {
    throw elementError("rendered SVG could not be parsed", { stage: "render" });
  }
  return document.importNode(root, true);
}

function createSelectableLayer(tex, width = null) {
  const layer = document.createElement("span");
  layer.className = TEXT_LAYER_CLASS;
  layer.setAttribute("aria-hidden", "true");
  layer.style.cssText = TEXT_LAYER_STYLE;
  if (typeof width === "number" && Number.isFinite(width) && width > 0) {
    layer.style.width = `${trimEm(width)}em`;
  }
  layer.textContent = tex;
  return layer;
}

function snapshotSource(element) {
  const sourceAttribute = element.getAttribute("source");
  return sourceAttribute !== null ? sourceAttribute : (element.textContent ?? "");
}

function cloneMeasurements(value) {
  const clone = { ...value };
  if (value?.ink_bounds && typeof value.ink_bounds === "object") {
    clone.ink_bounds = { ...value.ink_bounds };
  }
  return clone;
}

async function measureSnapshot(element) {
  const source = snapshotSource(element);
  const format = element.getAttribute("format") || DEFAULT_FORMAT;
  const display = element.hasAttribute("display");
  const wrapWidth = normalizeWrapWidth(element.getAttribute("wrap-width"));
  const wrapAlign = normalizeWrapAlign(element.getAttribute("wrap-align"));
  if (wrapAlign !== null && wrapWidth === null) {
    throw invalidArgumentError("wrap-align requires wrap-width");
  }
  const preambleAttribute = element.getAttribute("preamble");
  const preamble = preambleAttribute && preambleAttribute.length > 0 ? preambleAttribute : null;
  if (preamble !== null && format !== "tex") {
    throw invalidArgumentError(`preamble is only supported with tex format, got ${JSON.stringify(format)}`);
  }
  const fontUrlAttribute = element.getAttribute("font-url");
  let fontUrl = DEFAULT_FONT_URL;
  if (fontUrlAttribute && fontUrlAttribute.trim().length > 0) {
    try {
      fontUrl = new URL(fontUrlAttribute.trim(), document.baseURI).href;
    } catch {
      throw invalidArgumentError(`invalid font-url ${JSON.stringify(fontUrlAttribute)}`);
    }
  }
  const textFontUrls = textFontUrlsFromElement(element);
  const realm = await ensureRealm();
  const fontId = await fontIdFor(realm, fontUrl);
  const textFontIds = await textFontIdsFor(realm, textFontUrls);
  const cacheKey = JSON.stringify([
    source,
    format,
    display,
    wrapWidth ?? "",
    wrapWidth === null ? "" : (wrapAlign ?? "center"),
    preamble ?? "",
    fontUrl,
    fontId,
    textFontUrls,
    textFontIds,
  ]);
  if (element._measureCacheKey === cacheKey && element._measureCacheValue) {
    return cloneMeasurements(element._measureCacheValue);
  }
  const measurements = await enqueueRender(realm, () => {
    try {
      realm.engine.setDefaultMathFont(fontId);
      applyTextFontChain(realm, textFontIds);
      const options = { display };
      if (wrapWidth !== null) {
        options.wrapWidth = wrapWidth;
        options.wrapAlign = wrapAlign ?? "center";
      }
      if (preamble !== null) options.preamble = preamble;
      return realm.engine.measure(source, format, options);
    } catch (error) {
      throw normalizeError(error);
    }
  });
  element._measureCacheKey = cacheKey;
  element._measureCacheValue = measurements;
  return cloneMeasurements(measurements);
}

function canHydrateFromSsr(element) {
  if (!element._shadowRoot) return false;
  if (element.hasAttribute("source-sync")) return false;
  const marker = element.getAttribute("data-mathwright-ssr");
  if (!marker) return false;
  const selectable = element.hasAttribute("selectable");
  const children = Array.from(element._shadowRoot.children);
  const styles = children.filter((child) => child.localName === "style");
  const content = children.filter((child) => child.localName !== "style");
  if (styles.length > 1) return false;
  const svg = content.find((child) => child.localName === "svg");
  if (!svg || svg.getAttribute("data-mathwright-ssr") !== String(SSR_SCHEMA)) return false;
  const allowed = content.every((child) => {
    if (child === svg) return true;
    return selectable && child.classList.contains(TEXT_LAYER_CLASS);
  });
  if (!allowed) return false;
  if (selectable && !content.some((child) => child.classList.contains(TEXT_LAYER_CLASS))) {
    return false;
  }
  if (!selectable && content.length !== 1) return false;
  try {
    const key = computeSsrKey({
      source: snapshotSource(element),
      format: element.getAttribute("format") || DEFAULT_FORMAT,
      display: element.hasAttribute("display"),
      fit: element.getAttribute("fit"),
      wrapWidth: element.getAttribute("wrap-width"),
      wrapAlign: element.getAttribute("wrap-align"),
      color: element.getAttribute("color"),
      fontUrl: element.getAttribute("font-url") ?? "",
      textFontUrl: element.getAttribute("text-font-url") ?? "",
      preamble: element.getAttribute("preamble") ?? "",
      ariaLabel: element.getAttribute("aria-label") ?? "",
      selectable,
      copy: element.getAttribute("copy"),
    });
    return key === marker;
  } catch {
    return false;
  }
}

async function renderSnapshot(element, token) {
  const source = snapshotSource(element);
  const format = element.getAttribute("format") || DEFAULT_FORMAT;
  const display = element.hasAttribute("display");
  const fit = normalizeFit(element.getAttribute("fit"));
  const wrapWidth = normalizeWrapWidth(element.getAttribute("wrap-width"));
  const wrapAlign = normalizeWrapAlign(element.getAttribute("wrap-align"));
  if (wrapAlign !== null && wrapWidth === null) {
    throw invalidArgumentError("wrap-align requires wrap-width");
  }
  const streaming = element.hasAttribute("streaming");
  const selectable = element.hasAttribute("selectable");
  const sourceSync = element.hasAttribute("source-sync") && !streaming;
  const copy = selectable ? normalizeCopyMode(element.getAttribute("copy")) : null;
  const color = normalizeColor(element.getAttribute("color"));
  const preambleAttribute = element.getAttribute("preamble");
  const preamble = preambleAttribute && preambleAttribute.length > 0 ? preambleAttribute : null;
  if (preamble !== null && format !== "tex") {
    throw invalidArgumentError(`preamble is only supported with tex format, got ${JSON.stringify(format)}`);
  }
  const ariaLabel = element.getAttribute("aria-label");
  const fontUrlAttribute = element.getAttribute("font-url");
  let fontUrl = DEFAULT_FONT_URL;
  if (fontUrlAttribute && fontUrlAttribute.trim().length > 0) {
    try {
      fontUrl = new URL(fontUrlAttribute.trim(), document.baseURI).href;
    } catch {
      throw invalidArgumentError(`invalid font-url ${JSON.stringify(fontUrlAttribute)}`);
    }
  }
  const textFontUrls = textFontUrlsFromElement(element);
  const realm = await ensureRealm();
  const fontId = await fontIdFor(realm, fontUrl);
  const textFontIds = await textFontIdsFor(realm, textFontUrls);
  if (token !== element._renderGeneration) return null;
  const result = await enqueueRender(realm, () => {
    if (token !== element._renderGeneration) return null;
    try {
      realm.engine.setDefaultMathFont(fontId);
      applyTextFontChain(realm, textFontIds);
      const requestOptions = { format, display };
      if (preamble !== null) requestOptions.preamble = preamble;
      const layoutOptions = { ...requestOptions };
      if (wrapWidth !== null) {
        layoutOptions.wrapWidth = wrapWidth;
        layoutOptions.wrapAlign = wrapAlign ?? "center";
      }
      const options = { ...layoutOptions };
      if (color !== null) {
        options.color = color;
        options.colorMode = "resolved";
      }
      if (streaming) {
        const partial = realm.engine.renderSvgPartial(source, options, DEFAULT_PX_PER_EM);
        const svg = formatSvgMarkup(partial.svg, { descent: partial.descent, ariaLabel, display, fit });
        return {
          source,
          format,
          display,
          color,
          preamble,
          svg,
          mathml: null,
          tex: null,
          complete: Boolean(partial.complete),
          streaming: true,
          sourceSync: false,
          sourceRegions: null,
          incomplete: normalizeIncomplete(partial.incomplete),
        };
      }
      const svgResult = realm.engine.renderSvg(source, options, DEFAULT_PX_PER_EM);
      const sourceRegionsResult = sourceSync
        ? realm.engine.sourceRegions(source, layoutOptions)
        : null;
      const metrics = sourceRegionsResult ?? realm.engine.layout(source, layoutOptions);
      const mathmlResult = realm.engine.renderMathMl(source, requestOptions);
      const texResult = realm.engine.exportText(source, "tex", requestOptions);
      const copyText = selectable
        ? copy === "source"
          ? source
          : copy === "unicodemath"
            ? realm.engine.exportText(source, "unicodemath", requestOptions).text
            : texResult.text
        : null;
      const svg = formatSvgMarkup(svgResult.svg, { descent: metrics.descent, ariaLabel, display, fit });
      return {
        source,
        format,
        display,
        color,
        preamble,
        svg,
        mathml: mathmlResult.mathml,
        tex: texResult.text,
        width: metrics.width,
        copyText,
        complete: true,
        streaming: false,
        sourceSync: Boolean(sourceRegionsResult),
        sourceRegions: sourceRegionsResult,
        incomplete: [],
      };
    } catch (error) {
      throw normalizeError(error);
    }
  });
  if (!result || token !== element._renderGeneration) return null;
  return result;
}

function applyRendered(element, result) {
  if (!element._shadowRoot) {
    throw elementError("element shadow root is unavailable", {
      code: "unsupported",
      kind: "unsupported",
      stage: "render",
      status: 3,
    });
  }
  resetSourceState(element);
  const svg = parseSvg(result.svg);
  const sourceSync = Boolean(result.sourceSync);
  const sourceRegions = sourceSync ? normalizeSourceRegions(result.sourceRegions) : [];
  const sourceMetrics =
    sourceSync && result.sourceRegions
      ? {
          width: Number(result.sourceRegions.width),
          ascent: Number(result.sourceRegions.ascent),
          descent: Number(result.sourceRegions.descent),
        }
      : null;
  if (sourceSync && sourceMetrics && !result.streaming && result.complete) {
    ensureSourceOverlay(element, svg, sourceMetrics, sourceRegions);
  }
  element._mathml = result.mathml;
  element._tex = result.tex;
  element._incomplete = result.incomplete ?? [];
  const children = [svg];
  if (
    element.hasAttribute("selectable") &&
    !result.streaming &&
    result.complete &&
    typeof result.copyText === "string"
  ) {
    children.push(createSelectableLayer(result.copyText, result.display ? result.width : null));
  }
  element._shadowRoot.replaceChildren(...children);
  if (element._errorAttributeSet) {
    element.removeAttribute("data-error");
    element._errorAttributeSet = false;
  }
  if (element.hasAttribute("data-mathwright-ssr")) {
    element.removeAttribute("data-mathwright-ssr");
  }
  element._ssrHydrated = false;
  element.dispatchEvent(
    new CustomEvent("mathwright-render", {
      detail: {
        format: result.format,
        svg: result.svg,
        display: result.display,
        complete: result.complete,
        streaming: result.streaming,
        incomplete: copyIncomplete(element._incomplete),
      },
      bubbles: true,
      composed: true,
    }),
  );
}

function applyError(element, source, error) {
  resetSourceState(element);
  if (element._shadowRoot) {
    const fallback = document.createElement("span");
    fallback.setAttribute("data-error", error.code);
    fallback.setAttribute("role", "alert");
    fallback.textContent = source.length > 0 ? `${source} (${error.message})` : error.message;
    element._shadowRoot.replaceChildren(fallback);
  }
  element._mathml = null;
  element._tex = null;
  element._incomplete = [];
  element.setAttribute("data-error", error.code);
  element._errorAttributeSet = true;
  if (element.hasAttribute("data-mathwright-ssr")) {
    element.removeAttribute("data-mathwright-ssr");
  }
  element._ssrHydrated = false;
  element.dispatchEvent(
    new CustomEvent("mathwright-error", {
      detail: error,
      bubbles: true,
      composed: true,
    }),
  );
}

function shadowRootUnavailableError() {
  return normalizeError(
    elementError("element shadow root is unavailable", {
      code: "unsupported",
      kind: "unsupported",
      stage: "render",
      status: 3,
    }),
  );
}

function reportShadowRootUnavailable(element) {
  applyError(element, snapshotSource(element), shadowRootUnavailableError());
}

export function defineMathwrightElement() {
  if (typeof customElements === "undefined" || typeof HTMLElement === "undefined") {
    return undefined;
  }
  const existing = customElements.get(TAG_NAME);
  if (existing) return existing;

  class MathwrightFormulaElement extends HTMLElement {
    static get observedAttributes() {
      return OBSERVED_ATTRIBUTES;
    }

    constructor() {
      super();
      this._shadowRoot = this.shadowRoot ?? null;
      this._renderGeneration = 0;
      this._scheduled = false;
      this._scheduledToken = 0;
      this._scheduleId = 0;
      this._mathml = null;
      this._tex = null;
      this._incomplete = [];
      this._sourceSvg = null;
      this._sourceMetrics = null;
      this._sourceRegions = [];
      this._sourceOverlay = null;
      this._sourceHoverPath = null;
      this._sourceHighlightPath = null;
      this._sourceHoverRegion = null;
      this._sourceHighlightSpan = null;
      this._sourceListenersBound = false;
      this._measureCacheKey = null;
      this._measureCacheValue = null;
      this._errorAttributeSet = false;
      this._observer = null;
      this._ssrHydrated = false;
      this._connected = false;
    }

    get source() {
      return this.getAttribute("source");
    }

    set source(value) {
      if (value === null || value === undefined) this.removeAttribute("source");
      else this.setAttribute("source", String(value));
    }

    get format() {
      return this.getAttribute("format") || DEFAULT_FORMAT;
    }

    set format(value) {
      if (value === null || value === undefined) this.removeAttribute("format");
      else this.setAttribute("format", String(value));
    }

    get display() {
      return this.hasAttribute("display");
    }

    set display(value) {
      if (value) this.setAttribute("display", "");
      else this.removeAttribute("display");
    }

    get fit() {
      return normalizeFit(this.getAttribute("fit"));
    }

    set fit(value) {
      if (value === null || value === undefined || normalizeFit(value) === "scroll") {
        this.removeAttribute("fit");
      } else {
        this.setAttribute("fit", "scale");
      }
    }

    get wrapWidth() {
      return normalizeWrapWidth(this.getAttribute("wrap-width"));
    }

    set wrapWidth(value) {
      const width = normalizeWrapWidth(value);
      if (width === null) this.removeAttribute("wrap-width");
      else this.setAttribute("wrap-width", String(width));
    }

    get wrapAlign() {
      return normalizeWrapAlign(this.getAttribute("wrap-align"));
    }

    set wrapAlign(value) {
      const align = normalizeWrapAlign(value);
      if (align === null) this.removeAttribute("wrap-align");
      else this.setAttribute("wrap-align", align);
    }

    get streaming() {
      return this.hasAttribute("streaming");
    }

    set streaming(value) {
      if (value) this.setAttribute("streaming", "");
      else this.removeAttribute("streaming");
    }

    get selectable() {
      return this.hasAttribute("selectable");
    }

    set selectable(value) {
      if (value) this.setAttribute("selectable", "");
      else this.removeAttribute("selectable");
    }

    get copy() {
      return this.getAttribute("copy");
    }

    set copy(value) {
      if (value === null || value === undefined) this.removeAttribute("copy");
      else this.setAttribute("copy", String(value));
    }

    get sourceSync() {
      return this.hasAttribute("source-sync");
    }

    set sourceSync(value) {
      if (value) this.setAttribute("source-sync", "");
      else this.removeAttribute("source-sync");
    }

    get color() {
      return this.getAttribute("color");
    }

    set color(value) {
      if (value === null || value === undefined) this.removeAttribute("color");
      else this.setAttribute("color", String(value));
    }

    get fontUrl() {
      return this.getAttribute("font-url");
    }

    set fontUrl(value) {
      if (value === null || value === undefined) this.removeAttribute("font-url");
      else this.setAttribute("font-url", String(value));
    }

    get textFontUrl() {
      return this.getAttribute("text-font-url");
    }

    set textFontUrl(value) {
      if (value === null || value === undefined) this.removeAttribute("text-font-url");
      else this.setAttribute("text-font-url", String(value));
    }

    get preamble() {
      return this.getAttribute("preamble");
    }

    set preamble(value) {
      if (value === null || value === undefined) this.removeAttribute("preamble");
      else this.setAttribute("preamble", String(value));
    }

    connectedCallback() {
      this._connected = true;
      if (!ensureShadowRoot(this)) {
        reportShadowRootUnavailable(this);
        return;
      }
      if (!this._sourceListenersBound && this._shadowRoot) {
        this._sourceListenersBound = true;
        this._shadowRoot.addEventListener("pointermove", (event) =>
          handleSourcePointerMove(this, event),
        );
        this._shadowRoot.addEventListener("click", (event) => handleSourceClick(this, event));
        this.addEventListener("pointerleave", () => handleSourcePointerLeave(this));
        this.addEventListener("pointercancel", () => handleSourcePointerLeave(this));
      }
      if (!this._observer) {
        this._observer = new MutationObserver(() => {
          if (!this.hasAttribute("source") && this.isConnected) this._scheduleRender();
        });
      }
      this._observer.observe(this, { childList: true, subtree: true, characterData: true });
      if (canHydrateFromSsr(this)) {
        this._renderGeneration += 1;
        this._scheduled = false;
        this._scheduleId += 1;
        this._ssrHydrated = true;
        return;
      }
      this._ssrHydrated = false;
      this._scheduleRender();
    }

    disconnectedCallback() {
      this._connected = false;
      this._renderGeneration += 1;
      this._scheduled = false;
      this._scheduleId += 1;
      this._observer?.disconnect();
    }

    attributeChangedCallback() {
      if (!this._connected || !this.isConnected) return;
      this._scheduleRender();
    }

    _scheduleRender() {
      if (!this.isConnected || !this._shadowRoot) return;
      this._renderGeneration += 1;
      this._scheduledToken = this._renderGeneration;
      if (this._scheduled) return;
      this._scheduled = true;
      const scheduleId = ++this._scheduleId;
      queueMicrotask(() => {
        if (!this._scheduled || this._scheduleId !== scheduleId) return;
        this._scheduled = false;
        if (!this.isConnected) return;
        const token = this._scheduledToken;
        if (token !== this._renderGeneration) return;
        this._performRender(token).catch(() => {});
      });
    }

    async _performRender(token) {
      const source = snapshotSource(this);
      try {
        const result = await renderSnapshot(this, token);
        if (!result || token !== this._renderGeneration) return null;
        applyRendered(this, result);
        return result;
      } catch (error) {
        const normalized = normalizeError(error);
        if (token === this._renderGeneration) {
          applyError(this, source, normalized);
          throw normalized;
        }
        return null;
      }
    }

    render() {
      if (!ensureShadowRoot(this)) {
        return Promise.reject(shadowRootUnavailableError());
      }
      this._renderGeneration += 1;
      this._scheduled = false;
      this._scheduleId += 1;
      const token = this._renderGeneration;
      return this._performRender(token).then(() => undefined);
    }

    appendSource(chunk) {
      const text = chunk === null || chunk === undefined ? "" : String(chunk);
      this.source = (this.source ?? "") + text;
    }

    finishStreaming() {
      if (this.hasAttribute("streaming")) this.removeAttribute("streaming");
      return this.render();
    }

    getMathML() {
      return this._mathml;
    }

    getTeX() {
      return this._tex;
    }

    getIncomplete() {
      return copyIncomplete(this._incomplete);
    }

    getSourceRegions() {
      return cloneSourceRegions(this._sourceRegions);
    }

    highlightSource(span) {
      const normalized = normalizeHighlightSpan(span);
      if (!this.hasAttribute("source-sync")) return;
      this._sourceHighlightSpan = normalized;
      updateSourceOverlay(this);
    }

    measure() {
      return measureSnapshot(this).catch((error) => {
        throw normalizeError(error);
      });
    }
  }

  customElements.define(TAG_NAME, MathwrightFormulaElement);
  return MathwrightFormulaElement;
}

if (
  typeof customElements !== "undefined" &&
  typeof HTMLElement !== "undefined" &&
  globalThis.MATHWRIGHT_ELEMENT_AUTO_DEFINE !== false
) {
  defineMathwrightElement();
}
