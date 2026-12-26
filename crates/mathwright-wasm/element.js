// Framework-agnostic <mathwright-formula> custom element for the browser.
// The module is SSR-safe: top-level code never touches window, document, HTMLElement or customElements.

const TAG_NAME = "mathwright-formula";
const DEFAULT_FORMAT = "tex";
const DEFAULT_PX_PER_EM = 16;
const DEFAULT_FONT_URL = new URL("./fonts/latinmodern-math.otf", import.meta.url).href;
const OBSERVED_ATTRIBUTES = ["source", "format", "display", "color", "font-url", "aria-label"];

let realmPromise = null;
let sharedShadowSheet;

function getShadowSheet() {
  if (sharedShadowSheet !== undefined) return sharedShadowSheet;
  sharedShadowSheet = null;
  if (typeof CSSStyleSheet === "undefined") return null;
  try {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(
      ":host { display: inline-block; max-width: 100%; } :host([display]) { display: block; } svg { display: inline-block; max-width: 100%; height: auto; }",
    );
    sharedShadowSheet = sheet;
  } catch {
    sharedShadowSheet = null;
  }
  return sharedShadowSheet;
}

function errorMessage(error) {
  if (error && typeof error === "object" && typeof error.message === "string" && error.message.length > 0) {
    return error.message;
  }
  return String(error);
}

function elementError(message, { code = "internal", kind = "internal", stage = "host", status = 9 } = {}) {
  const error = new Error(message);
  error.name = "MathwrightError";
  error.code = code;
  error.kind = kind;
  error.stage = stage;
  error.status = status;
  error.offset = null;
  return error;
}

function assetError(message, cause) {
  const error = elementError(message, { code: "asset_load_failed", kind: "internal", stage: "host", status: 9 });
  if (cause !== undefined) error.cause = cause;
  return error;
}

function invalidArgumentError(message) {
  return elementError(message, { code: "invalid_argument", kind: "invalid_argument", stage: "render", status: 1 });
}

function normalizeError(error) {
  const source = error && typeof error === "object" ? error : {};
  const message = errorMessage(error);
  const span = source.span && typeof source.span === "object" ? source.span : null;
  let offset = null;
  if (typeof source.offset === "number" && Number.isFinite(source.offset)) {
    offset = source.offset;
  } else if (span && typeof span.start === "number" && Number.isFinite(span.start)) {
    offset = span.start;
  }
  return {
    name: "MathwrightError",
    status: typeof source.status === "number" ? source.status : 9,
    kind: typeof source.kind === "string" ? source.kind : "internal",
    code: typeof source.code === "string" ? source.code : "internal",
    stage: typeof source.stage === "string" ? source.stage : "render",
    message,
    offset,
    span,
    byte_span: source.byte_span ?? null,
    line: typeof source.line === "number" ? source.line : null,
    column: typeof source.column === "number" ? source.column : null,
    format: typeof source.format === "string" ? source.format : null,
    path: typeof source.path === "string" ? source.path : null,
    details: source.details ?? null,
  };
}

async function ensureRealm() {
  if (!realmPromise) {
    realmPromise = (async () => {
      let module;
      try {
        module = await import("./mathwright_wasm.js");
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

async function fetchFontBytes(url) {
  let response;
  try {
    response = await fetch(url);
  } catch (error) {
    throw assetError(`failed to load math font ${url}: ${errorMessage(error)}`, error);
  }
  if (!response.ok) {
    throw assetError(`failed to load math font ${url}: HTTP ${response.status}`);
  }
  try {
    return new Uint8Array(await response.arrayBuffer());
  } catch (error) {
    throw assetError(`failed to read math font ${url}: ${errorMessage(error)}`, error);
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

function enqueueRender(realm, task) {
  const run = realm.queue.then(task, task);
  realm.queue = run.then(
    () => undefined,
    () => undefined,
  );
  return run;
}

function normalizeColor(value) {
  if (value === null) return null;
  const raw = value.trim();
  if (raw.length === 0 || raw.toLowerCase() === "currentcolor") return null;
  if (typeof CSS !== "undefined" && typeof CSS.supports === "function" && !CSS.supports("color", raw)) {
    throw invalidArgumentError(`invalid color ${JSON.stringify(raw)}`);
  }
  const hex = raw.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/i);
  if (hex) {
    if (hex[1].length === 3) {
      return `#${[...hex[1]].map((part) => `${part}${part}`).join("")}`.toLowerCase();
    }
    return raw.toLowerCase();
  }
  if (typeof document !== "undefined") {
    const context = document.createElement("canvas").getContext("2d");
    if (context) {
      context.fillStyle = "#010203";
      context.fillStyle = raw;
      const resolved = String(context.fillStyle).toLowerCase();
      if (/^#[0-9a-f]{6}$/.test(resolved)) return resolved;
      const match = resolved.match(/^rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)$/);
      if (match) {
        const alpha = match[4] === undefined ? 1 : Number(match[4]);
        if (alpha >= 1) {
          return `#${[match[1], match[2], match[3]]
            .map((part) => Number(part).toString(16).padStart(2, "0"))
            .join("")}`;
        }
      }
    }
  }
  throw invalidArgumentError(`color must resolve to an opaque CSS color, got ${JSON.stringify(raw)}`);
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

function trimEm(value) {
  return Number(value.toFixed(4)).toString();
}

function applySvgSizing(svg, descent) {
  const viewBox = svg.getAttribute("viewBox");
  if (viewBox) {
    const parts = viewBox.trim().split(/[ ,]+/).map(Number);
    if (parts.length === 4 && parts.every(Number.isFinite) && parts[2] > 0 && parts[3] > 0) {
      svg.setAttribute("width", `${trimEm(parts[2] / DEFAULT_PX_PER_EM)}em`);
      svg.setAttribute("height", `${trimEm(parts[3] / DEFAULT_PX_PER_EM)}em`);
    }
  }
  const baselineOffset = Number.isFinite(descent) && descent > 0 ? -descent : 0;
  svg.setAttribute(
    "style",
    `display:inline-block;max-width:100%;height:auto;vertical-align:${trimEm(baselineOffset)}em`,
  );
}

async function renderSnapshot(element, token) {
  const sourceAttribute = element.getAttribute("source");
  const source = sourceAttribute !== null ? sourceAttribute : (element.textContent ?? "");
  const format = element.getAttribute("format") || DEFAULT_FORMAT;
  const display = element.hasAttribute("display");
  const color = normalizeColor(element.getAttribute("color"));
  const fontUrlAttribute = element.getAttribute("font-url");
  let fontUrl = DEFAULT_FONT_URL;
  if (fontUrlAttribute && fontUrlAttribute.trim().length > 0) {
    try {
      fontUrl = new URL(fontUrlAttribute.trim(), document.baseURI).href;
    } catch {
      throw invalidArgumentError(`invalid font-url ${JSON.stringify(fontUrlAttribute)}`);
    }
  }
  const realm = await ensureRealm();
  const fontId = await fontIdFor(realm, fontUrl);
  if (token !== element._renderGeneration) return null;
  const result = await enqueueRender(realm, () => {
    if (token !== element._renderGeneration) return null;
    try {
      realm.engine.setDefaultMathFont(fontId);
      const options = { format, display };
      if (color !== null) {
        options.color = color;
        options.colorMode = "resolved";
      }
      const svg = realm.engine.renderSvg(source, options, DEFAULT_PX_PER_EM);
      const metrics = realm.engine.layout(source, { format, display });
      const mathml = realm.engine.renderMathMl(source, { format, display });
      return {
        source,
        format,
        display,
        color,
        svg: svg.svg,
        mathml: mathml.mathml,
        descent: metrics.descent,
      };
    } catch (error) {
      throw normalizeError(error);
    }
  });
  if (!result || token !== element._renderGeneration) return null;
  return result;
}

function applyRendered(element, result) {
  const svg = parseSvg(result.svg);
  const ariaLabel = element.getAttribute("aria-label");
  if (ariaLabel !== null && ariaLabel.length > 0) {
    svg.setAttribute("aria-label", ariaLabel);
  }
  if (!svg.hasAttribute("role")) svg.setAttribute("role", "img");
  applySvgSizing(svg, result.descent);
  element._mathml = result.mathml;
  element._shadowRoot.replaceChildren(svg);
  if (element._errorAttributeSet) {
    element.removeAttribute("data-error");
    element._errorAttributeSet = false;
  }
  element.dispatchEvent(
    new CustomEvent("mathwright-render", {
      detail: { format: result.format, svg: result.svg, display: result.display },
      bubbles: true,
      composed: true,
    }),
  );
}

function applyError(element, source, error) {
  const fallback = document.createElement("span");
  fallback.setAttribute("data-error", error.code);
  fallback.setAttribute("role", "alert");
  fallback.textContent = source.length > 0 ? `${source} (${error.message})` : error.message;
  element._shadowRoot.replaceChildren(fallback);
  element._mathml = null;
  element.setAttribute("data-error", error.code);
  element._errorAttributeSet = true;
  element.dispatchEvent(
    new CustomEvent("mathwright-error", {
      detail: error,
      bubbles: true,
      composed: true,
    }),
  );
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
      this._shadowRoot = this.attachShadow({ mode: "open" });
      const sheet = getShadowSheet();
      if (sheet && "adoptedStyleSheets" in this._shadowRoot) {
        this._shadowRoot.adoptedStyleSheets = [sheet];
      }
      this._renderGeneration = 0;
      this._scheduled = false;
      this._scheduledToken = 0;
      this._scheduleId = 0;
      this._mathml = null;
      this._errorAttributeSet = false;
      this._observer = null;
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

    connectedCallback() {
      if (!this._observer) {
        this._observer = new MutationObserver(() => {
          if (!this.hasAttribute("source") && this.isConnected) this._scheduleRender();
        });
      }
      this._observer.observe(this, { childList: true, subtree: true, characterData: true });
      this._scheduleRender();
    }

    disconnectedCallback() {
      this._renderGeneration += 1;
      this._scheduled = false;
      this._scheduleId += 1;
      this._observer?.disconnect();
    }

    attributeChangedCallback() {
      if (!this.isConnected) return;
      this._scheduleRender();
    }

    _scheduleRender() {
      if (!this.isConnected) return;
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
      const sourceAttribute = this.getAttribute("source");
      const source = sourceAttribute !== null ? sourceAttribute : (this.textContent ?? "");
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
      this._renderGeneration += 1;
      this._scheduled = false;
      this._scheduleId += 1;
      const token = this._renderGeneration;
      return this._performRender(token).then(() => undefined);
    }

    getMathML() {
      return this._mathml;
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
