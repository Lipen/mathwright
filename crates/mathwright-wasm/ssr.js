// Node-only server rendering helper for Mathwright formulas.
// The module uses the same slim WASM binary, bundled font and pure formatting helpers as the browser element.

import { readFileSync } from "node:fs";
import {
  DEFAULT_FORMAT,
  DEFAULT_PX_PER_EM,
  SSR_SCHEMA,
  ELEMENT_SHADOW_CSS,
  assetError,
  canonicalTextFontUrl,
  computeSsrKey,
  escapeHtmlAttribute,
  escapeHtmlText,
  formatSvgMarkup,
  hashBytes,
  invalidArgumentError,
  normalizeColor,
  normalizeCopyMode,
  normalizeError,
  normalizeFit,
  normalizeWrapAlign,
  normalizeWrapWidth,
  textLayerMarkup,
} from "./element-shared.js";

const WASM_PATH = new URL("./slim/mathwright_wasm_bg.wasm", import.meta.url);
const DEFAULT_FONT_PATH = new URL("./fonts/latinmodern-math.otf", import.meta.url);

let realmPromise = null;

async function ensureRealm() {
  if (!realmPromise) {
    realmPromise = (async () => {
      let module;
      try {
        module = await import("./slim/mathwright_wasm.js");
        const wasmBytes = new Uint8Array(readFileSync(WASM_PATH));
        await module.default({ module_or_path: wasmBytes });
      } catch (error) {
        throw assetError(`failed to initialize Mathwright WASM in Node: ${String(error?.message ?? error)}`, error);
      }
      let engine;
      try {
        engine = new module.MathwrightEngine({ cacheEntries: 16 });
      } catch (error) {
        throw assetError(`failed to create Mathwright engine in Node: ${String(error?.message ?? error)}`, error);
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

function enqueueRender(realm, task) {
  const run = realm.queue.then(task, task);
  realm.queue = run.then(
    () => undefined,
    () => undefined,
  );
  return run;
}

function fontBytes(value) {
  if (value instanceof Uint8Array) return value;
  if (value instanceof ArrayBuffer) return new Uint8Array(value);
  if (ArrayBuffer.isView(value)) {
    return new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
  }
  throw invalidArgumentError("font must be a Uint8Array");
}

function defaultFontId(realm) {
  const key = "bundled:latinmodern-math";
  if (realm.fontIds.has(key)) return realm.fontIds.get(key);
  if (!realm.fontLoads.has(key)) {
    const load = (async () => {
      let bytes;
      try {
        bytes = new Uint8Array(readFileSync(DEFAULT_FONT_PATH));
      } catch (error) {
        throw assetError(`failed to read bundled math font: ${String(error?.message ?? error)}`, error);
      }
      let id;
      try {
        id = realm.engine.registerFont("latinmodern-math", bytes);
      } catch (error) {
        throw normalizeError(error);
      }
      realm.fontIds.set(key, id);
      return id;
    })();
    realm.fontLoads.set(key, load);
    load.catch(() => realm.fontLoads.delete(key));
  }
  return realm.fontLoads.get(key);
}

function customFontId(realm, bytes) {
  const hash = hashBytes(bytes);
  const key = `custom:${hash}`;
  if (realm.fontIds.has(key)) return realm.fontIds.get(key);
  if (!realm.fontLoads.has(key)) {
    const load = (async () => {
      let id;
      try {
        id = realm.engine.registerFont(`font-${hash.slice(0, 12)}`, bytes);
      } catch (error) {
        throw normalizeError(error);
      }
      realm.fontIds.set(key, id);
      return id;
    })();
    realm.fontLoads.set(key, load);
    load.catch(() => realm.fontLoads.delete(key));
  }
  return realm.fontLoads.get(key);
}

function textFontIdForBytes(realm, bytes) {
  const hash = hashBytes(bytes);
  const key = `text:${hash}`;
  if (realm.textFontIds.has(key)) return realm.textFontIds.get(key);
  if (!realm.textFontLoads.has(key)) {
    const load = (async () => {
      let id;
      try {
        id = realm.engine.registerTextFont(`text-font-${hash.slice(0, 12)}`, bytes);
      } catch (error) {
        throw normalizeError(error);
      }
      realm.textFontIds.set(key, id);
      return id;
    })();
    realm.textFontLoads.set(key, load);
    load.catch(() => realm.textFontLoads.delete(key));
  }
  return realm.textFontLoads.get(key);
}

async function textFontIdsFor(realm, textFonts) {
  const ids = [];
  for (const item of textFonts) {
    ids.push(await textFontIdForBytes(realm, item.bytes));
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

function normalizeTextFonts(value) {
  if (value === undefined || value === null) return [];
  if (!Array.isArray(value)) {
    throw invalidArgumentError("textFonts must be an array of { url, bytes }");
  }
  const out = [];
  const seen = new Set();
  for (const item of value) {
    if (item === null || typeof item !== "object") {
      throw invalidArgumentError("textFonts entries must be objects with url and bytes");
    }
    const url = item.url === undefined || item.url === null ? "" : String(item.url).trim();
    if (url.length === 0 || /\s/.test(url)) {
      throw invalidArgumentError("textFonts entries must have a single non-empty url");
    }
    if (seen.has(url)) {
      throw invalidArgumentError(`duplicate text font url ${JSON.stringify(url)}`);
    }
    seen.add(url);
    out.push({ url, bytes: fontBytes(item.bytes) });
  }
  return out;
}

function normalizeOptions(options, { html }) {
  if (options === null || typeof options !== "object") {
    throw invalidArgumentError("options must be an object");
  }
  const format = options.format === undefined || options.format === null ? DEFAULT_FORMAT : options.format;
  if (typeof format !== "string" || format.length === 0) {
    throw invalidArgumentError("format must be a non-empty string");
  }
  const display = Boolean(options.display);
  const fit = normalizeFit(options.fit ?? null);
  const wrapWidth = normalizeWrapWidth(options.wrapWidth ?? null);
  const requestedWrapAlign = normalizeWrapAlign(options.wrapAlign ?? null);
  if (requestedWrapAlign !== null && wrapWidth === null) {
    throw invalidArgumentError("wrapAlign requires wrapWidth");
  }
  const wrapAlign = wrapWidth === null ? null : (requestedWrapAlign ?? "center");
  const color = normalizeColor(options.color ?? null);
  const preamble = options.preamble === undefined || options.preamble === null ? "" : String(options.preamble);
  if (preamble.length > 0 && format !== "tex") {
    throw invalidArgumentError(`preamble is only supported with tex format, got ${JSON.stringify(format)}`);
  }
  const ariaLabel = options.ariaLabel === undefined || options.ariaLabel === null ? null : String(options.ariaLabel);
  const selectable = Boolean(options.selectable);
  const copy = html && selectable ? normalizeCopyMode(options.copy) : null;
  const fontUrl = options.fontUrl === undefined || options.fontUrl === null ? "" : String(options.fontUrl);
  const font = options.font === undefined || options.font === null ? null : fontBytes(options.font);
  if (fontUrl.length > 0 && font === null) {
    throw invalidArgumentError("fontUrl requires font bytes for server rendering");
  }
  if (html && font !== null && fontUrl.length === 0) {
    throw invalidArgumentError("fontUrl is required with font for renderFormulaHtml");
  }
  const textFonts = normalizeTextFonts(options.textFonts);
  return { format, display, fit, wrapWidth, wrapAlign, color, preamble, ariaLabel, selectable, copy, fontUrl, font, textFonts };
}

async function renderInternal(input, normalized) {
  if (typeof input !== "string") {
    throw invalidArgumentError("input must be a string");
  }
  const realm = await ensureRealm();
  const fontId = normalized.font === null ? await defaultFontId(realm) : await customFontId(realm, normalized.font);
  const textFontIds = await textFontIdsFor(realm, normalized.textFonts);
  return enqueueRender(realm, () => {
    try {
      realm.engine.setDefaultMathFont(fontId);
      applyTextFontChain(realm, textFontIds);
      const requestOptions = { format: normalized.format, display: normalized.display };
      if (normalized.preamble.length > 0) requestOptions.preamble = normalized.preamble;
      const layoutOptions = { ...requestOptions };
      if (normalized.wrapWidth !== null) {
        layoutOptions.wrapWidth = normalized.wrapWidth;
        layoutOptions.wrapAlign = normalized.wrapAlign;
      }
      const options = { ...layoutOptions };
      if (normalized.color !== null) {
        options.color = normalized.color;
        options.colorMode = "resolved";
      }
      const svgResult = realm.engine.renderSvg(input, options, DEFAULT_PX_PER_EM);
      const metrics = realm.engine.layout(input, layoutOptions);
      const measurements = realm.engine.measure(input, normalized.format, layoutOptions);
      const mathmlResult = realm.engine.renderMathMl(input, requestOptions);
      const texResult = realm.engine.exportText(input, "tex", requestOptions);
      const unicodemathResult =
        normalized.copy === "unicodemath"
          ? realm.engine.exportText(input, "unicodemath", requestOptions)
          : null;
      const copyText =
        normalized.copy === null
          ? null
          : normalized.copy === "source"
            ? input
            : normalized.copy === "unicodemath"
              ? unicodemathResult.text
              : texResult.text;
      const svg = formatSvgMarkup(svgResult.svg, {
        descent: metrics.descent,
        ariaLabel: normalized.ariaLabel,
        markSsr: true,
        display: normalized.display,
        fit: normalized.fit,
      });
      return {
        svg,
        mathml: mathmlResult.mathml,
        tex: texResult.text,
        measurements,
        ...(copyText === null ? {} : { copyText }),
        warnings: svgResult.warnings ?? [],
      };
    } catch (error) {
      throw normalizeError(error);
    }
  });
}

export async function renderFormulaSvg(input, options = {}) {
  const normalized = normalizeOptions(options, { html: false });
  return renderInternal(input, normalized);
}

export async function renderFormulaHtml(input, options = {}) {
  const normalized = normalizeOptions(options, { html: true });
  if (typeof input !== "string") {
    throw invalidArgumentError("input must be a string");
  }
  const result = await renderInternal(input, normalized);
  const textFontUrl = normalized.textFonts.map((item) => item.url).join(" ");
  const key = computeSsrKey({
    source: input,
    format: normalized.format,
    display: normalized.display,
    fit: normalized.fit,
    wrapWidth: normalized.wrapWidth,
    wrapAlign: normalized.wrapAlign,
    color: normalized.color,
    fontUrl: normalized.fontUrl,
    textFontUrl,
    preamble: normalized.preamble,
    ariaLabel: normalized.ariaLabel ?? "",
    selectable: normalized.selectable,
    copy: normalized.copy,
  });
  const attributes = [
    `source="${escapeHtmlAttribute(input)}"`,
    `format="${escapeHtmlAttribute(normalized.format)}"`,
  ];
  if (normalized.display) attributes.push('display=""');
  if (normalized.fit === "scale") attributes.push('fit="scale"');
  if (normalized.wrapWidth !== null) {
    attributes.push(`wrap-width="${escapeHtmlAttribute(String(normalized.wrapWidth))}"`);
    attributes.push(`wrap-align="${escapeHtmlAttribute(normalized.wrapAlign)}"`);
  }
  if (normalized.color !== null) attributes.push(`color="${escapeHtmlAttribute(normalized.color)}"`);
  if (normalized.fontUrl.length > 0) attributes.push(`font-url="${escapeHtmlAttribute(normalized.fontUrl)}"`);
  if (textFontUrl.length > 0) {
    attributes.push(`text-font-url="${escapeHtmlAttribute(canonicalTextFontUrl(textFontUrl))}"`);
  }
  if (normalized.preamble.length > 0) attributes.push(`preamble="${escapeHtmlAttribute(normalized.preamble)}"`);
  if (normalized.ariaLabel !== null) attributes.push(`aria-label="${escapeHtmlAttribute(normalized.ariaLabel)}"`);
  if (normalized.selectable) attributes.push('selectable=""');
  if (normalized.selectable && normalized.copy !== "tex") {
    attributes.push(`copy="${escapeHtmlAttribute(normalized.copy)}"`);
  }
  attributes.push(`data-mathwright-ssr="${escapeHtmlAttribute(key)}"`);
  const shadowStyle =
    normalized.display || normalized.selectable ? `<style>${ELEMENT_SHADOW_CSS}</style>` : "";
  const shadow = `${shadowStyle}${result.svg}${
    normalized.selectable
      ? textLayerMarkup(result.copyText ?? result.tex, normalized.display ? result.measurements.width : null)
      : ""
  }`;
  return `<mathwright-formula ${attributes.join(" ")}><template shadowrootmode="open">${shadow}</template>${escapeHtmlText(input)}</mathwright-formula>`;
}

export { SSR_SCHEMA };
