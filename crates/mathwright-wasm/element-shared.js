// Pure helpers shared by <mathwright-formula> and the Node SSR helper.
// This module must not touch DOM globals or Node-only modules.

export const DEFAULT_FORMAT = "tex";
export const DEFAULT_PX_PER_EM = 16;
export const SSR_SCHEMA = 1;
export const OBSERVED_ATTRIBUTES = [
  "source",
  "format",
  "display",
  "fit",
  "wrap-width",
  "wrap-align",
  "color",
  "font-url",
  "text-font-url",
  "preamble",
  "aria-label",
  "streaming",
  "selectable",
  "copy",
  "source-sync",
];

export const TEXT_LAYER_CLASS = "mw-text-layer";
export const TEXT_LAYER_CSS = ".mw-text-layer::selection{background:rgba(37,99,235,0.18);color:transparent}";
export const ELEMENT_SHADOW_CSS = `:host{display:inline-block;max-width:100%;position:relative}:host([display]){display:block;overflow-x:auto;overflow-y:hidden}svg{display:inline-block;max-width:100%;height:auto}:host([display]) svg{display:block;max-width:none;margin:0 auto}:host([display][fit="scale"]){overflow-x:hidden}:host([display][fit="scale"]) svg{max-width:100%}:host([display][fit="scale"]) .mw-text-layer{max-width:100%}svg.mw-source-svg:focus-visible{outline:2px solid currentColor;outline-offset:2px}${TEXT_LAYER_CSS}`;
export const TEXT_LAYER_STYLE = [
  "position:absolute",
  "inset:0",
  "z-index:1",
  "margin:0",
  "padding:0",
  "overflow:hidden",
  "background:transparent",
  "color:transparent",
  "font-family:monospace",
  "font-size:1em",
  "line-height:1.25",
  "white-space:pre-wrap",
  "word-break:break-word",
  "user-select:text",
  "-webkit-user-select:text",
  "cursor:text",
].join(";");

const NAMED_COLORS = Object.freeze({
  aliceblue: "#f0f8ff", antiquewhite: "#faebd7", aqua: "#00ffff", aquamarine: "#7fffd4",
  azure: "#f0ffff", beige: "#f5f5dc", bisque: "#ffe4c4", black: "#000000",
  blanchedalmond: "#ffebcd", blue: "#0000ff", blueviolet: "#8a2be2", brown: "#a52a2a",
  burlywood: "#deb887", cadetblue: "#5f9ea0", chartreuse: "#7fff00", chocolate: "#d2691e",
  coral: "#ff7f50", cornflowerblue: "#6495ed", cornsilk: "#fff8dc", crimson: "#dc143c",
  cyan: "#00ffff", darkblue: "#00008b", darkcyan: "#008b8b", darkgoldenrod: "#b8860b",
  darkgray: "#a9a9a9", darkgreen: "#006400", darkgrey: "#a9a9a9", darkkhaki: "#bdb76b",
  darkmagenta: "#8b008b", darkolivegreen: "#556b2f", darkorange: "#ff8c00", darkorchid: "#9932cc",
  darkred: "#8b0000", darksalmon: "#e9967a", darkseagreen: "#8fbc8f", darkslateblue: "#483d8b",
  darkslategray: "#2f4f4f", darkslategrey: "#2f4f4f", darkturquoise: "#00ced1", darkviolet: "#9400d3",
  deeppink: "#ff1493", deepskyblue: "#00bfff", dimgray: "#696969", dimgrey: "#696969",
  dodgerblue: "#1e90ff", firebrick: "#b22222", floralwhite: "#fffaf0", forestgreen: "#228b22",
  fuchsia: "#ff00ff", gainsboro: "#dcdcdc", ghostwhite: "#f8f8ff", gold: "#ffd700",
  goldenrod: "#daa520", gray: "#808080", green: "#008000", greenyellow: "#adff2f",
  grey: "#808080", honeydew: "#f0fff0", hotpink: "#ff69b4", indianred: "#cd5c5c",
  indigo: "#4b0082", ivory: "#fffff0", khaki: "#f0e68c", lavender: "#e6e6fa",
  lavenderblush: "#fff0f5", lawngreen: "#7cfc00", lemonchiffon: "#fffacd", lightblue: "#add8e6",
  lightcoral: "#f08080", lightcyan: "#e0ffff", lightgoldenrodyellow: "#fafad2", lightgray: "#d3d3d3",
  lightgreen: "#90ee90", lightgrey: "#d3d3d3", lightpink: "#ffb6c1", lightsalmon: "#ffa07a",
  lightseagreen: "#20b2aa", lightskyblue: "#87cefa", lightslategray: "#778899", lightslategrey: "#778899",
  lightsteelblue: "#b0c4de", lightyellow: "#ffffe0", lime: "#00ff00", limegreen: "#32cd32",
  linen: "#faf0e6", magenta: "#ff00ff", maroon: "#800000", mediumaquamarine: "#66cdaa",
  mediumblue: "#0000cd", mediumorchid: "#ba55d3", mediumpurple: "#9370db", mediumseagreen: "#3cb371",
  mediumslateblue: "#7b68ee", mediumspringgreen: "#00fa9a", mediumturquoise: "#48d1cc", mediumvioletred: "#c71585",
  midnightblue: "#191970", mintcream: "#f5fffa", mistyrose: "#ffe4e1", moccasin: "#ffe4b5",
  navajowhite: "#ffdead", navy: "#000080", oldlace: "#fdf5e6", olive: "#808000",
  olivedrab: "#6b8e23", orange: "#ffa500", orangered: "#ff4500", orchid: "#da70d6",
  palegoldenrod: "#eee8aa", palegreen: "#98fb98", paleturquoise: "#afeeee", palevioletred: "#db7093",
  papayawhip: "#ffefd5", peachpuff: "#ffdab9", peru: "#cd853f", pink: "#ffc0cb",
  plum: "#dda0dd", powderblue: "#b0e0e6", purple: "#800080", rebeccapurple: "#663399",
  red: "#ff0000", rosybrown: "#bc8f8f", royalblue: "#4169e1", saddlebrown: "#8b4513",
  salmon: "#fa8072", sandybrown: "#f4a460", seagreen: "#2e8b57", seashell: "#fff5ee",
  sienna: "#a0522d", silver: "#c0c0c0", skyblue: "#87ceeb", slateblue: "#6a5acd",
  slategray: "#708090", slategrey: "#708090", snow: "#fffafa", springgreen: "#00ff7f",
  steelblue: "#4682b4", tan: "#d2b48c", teal: "#008080", thistle: "#d8bfd8",
  tomato: "#ff6347", turquoise: "#40e0d0", violet: "#ee82ee", wheat: "#f5deb3",
  white: "#ffffff", whitesmoke: "#f5f5f5", yellow: "#ffff00", yellowgreen: "#9acd32",
});

export function errorMessage(error) {
  if (error && typeof error === "object" && typeof error.message === "string" && error.message.length > 0) {
    return error.message;
  }
  return String(error);
}

export function elementError(message, { code = "internal", kind = "internal", stage = "host", status = 9 } = {}) {
  const error = new Error(message);
  error.name = "MathwrightError";
  error.code = code;
  error.kind = kind;
  error.stage = stage;
  error.status = status;
  error.offset = null;
  error.span = null;
  error.byte_span = null;
  error.line = null;
  error.column = null;
  error.format = null;
  error.path = null;
  error.details = null;
  return error;
}

export function assetError(message, cause) {
  const error = elementError(message, { code: "asset_load_failed", kind: "internal", stage: "host", status: 9 });
  if (cause !== undefined) error.cause = cause;
  return error;
}

export function invalidArgumentError(message) {
  return elementError(message, { code: "invalid_argument", kind: "invalid_argument", stage: "render", status: 1 });
}

export function normalizeError(error) {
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

function byteToHex(value) {
  const clamped = Math.max(0, Math.min(255, Math.round(value)));
  return clamped.toString(16).padStart(2, "0");
}

function parseAlpha(value) {
  if (value === undefined || value === null || value === "") return 1;
  const text = String(value).trim();
  let alpha;
  if (text.endsWith("%")) {
    alpha = Number(text.slice(0, -1)) / 100;
  } else {
    alpha = Number(text);
  }
  if (!Number.isFinite(alpha) || alpha < 0 || alpha > 1) {
    throw invalidArgumentError(`invalid color alpha ${JSON.stringify(value)}`);
  }
  return alpha;
}

function splitCssColorArgs(body) {
  const trimmed = body.trim();
  if (trimmed.includes(",")) {
    const parts = trimmed.split(",").map((part) => part.trim());
    return { components: parts.slice(0, 3), alpha: parts[3] };
  }
  const slash = trimmed.indexOf("/");
  const main = slash >= 0 ? trimmed.slice(0, slash).trim() : trimmed;
  const alpha = slash >= 0 ? trimmed.slice(slash + 1).trim() : undefined;
  const parts = main.split(/\s+/).filter(Boolean);
  return { components: parts.slice(0, 3), alpha: parts[3] ?? alpha };
}

function parseRgbChannel(value) {
  const text = String(value).trim();
  if (text.endsWith("%")) {
    const percent = Number(text.slice(0, -1));
    if (!Number.isFinite(percent) || percent < 0 || percent > 100) {
      throw invalidArgumentError(`invalid rgb percentage ${JSON.stringify(value)}`);
    }
    return (percent / 100) * 255;
  }
  const channel = Number(text);
  if (!Number.isFinite(channel) || channel < 0 || channel > 255) {
    throw invalidArgumentError(`invalid rgb channel ${JSON.stringify(value)}`);
  }
  return channel;
}

function hslToRgb(hue, saturation, lightness) {
  const h = (((hue % 360) + 360) % 360) / 360;
  const s = Math.max(0, Math.min(1, saturation));
  const l = Math.max(0, Math.min(1, lightness));
  if (s === 0) return [l * 255, l * 255, l * 255];
  const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
  const p = 2 * l - q;
  const hueToRgb = (t) => {
    let value = t;
    if (value < 0) value += 1;
    if (value > 1) value -= 1;
    if (value < 1 / 6) return p + (q - p) * 6 * value;
    if (value < 1 / 2) return q;
    if (value < 2 / 3) return p + (q - p) * (2 / 3 - value) * 6;
    return p;
  };
  return [hueToRgb(h + 1 / 3) * 255, hueToRgb(h) * 255, hueToRgb(h - 1 / 3) * 255];
}

function parseHslAngle(value) {
  const text = String(value).trim().toLowerCase();
  let number;
  if (text.endsWith("deg")) {
    number = Number(text.slice(0, -3));
  } else if (text.endsWith("turn")) {
    number = Number(text.slice(0, -4)) * 360;
  } else if (text.endsWith("grad")) {
    number = Number(text.slice(0, -4)) * 0.9;
  } else if (text.endsWith("rad")) {
    number = (Number(text.slice(0, -3)) * 180) / Math.PI;
  } else {
    number = Number(text);
  }
  if (!Number.isFinite(number)) {
    throw invalidArgumentError(`invalid hsl hue ${JSON.stringify(value)}`);
  }
  return number;
}

function parsePercent(value, label) {
  const text = String(value).trim();
  if (!text.endsWith("%")) {
    throw invalidArgumentError(`invalid ${label} percentage ${JSON.stringify(value)}`);
  }
  const number = Number(text.slice(0, -1));
  if (!Number.isFinite(number) || number < 0 || number > 100) {
    throw invalidArgumentError(`invalid ${label} percentage ${JSON.stringify(value)}`);
  }
  return number / 100;
}

export function normalizeColor(value) {
  if (value === null || value === undefined) return null;
  const raw = String(value).trim();
  if (raw.length === 0 || raw.toLowerCase() === "currentcolor") return null;
  const lower = raw.toLowerCase();
  if (lower === "transparent") {
    throw invalidArgumentError('color must be opaque, got "transparent"');
  }
  const hex = lower.match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/);
  if (hex) {
    if (hex[1].length === 3) {
      return `#${[...hex[1]].map((part) => `${part}${part}`).join("")}`;
    }
    return lower;
  }
  if (Object.hasOwn(NAMED_COLORS, lower)) return NAMED_COLORS[lower];
  const rgb = lower.match(/^rgba?\((.*)\)$/);
  if (rgb) {
    const { components, alpha } = splitCssColorArgs(rgb[1]);
    if (components.length !== 3 || components.some((part) => part === "")) {
      throw invalidArgumentError(`invalid rgb color ${JSON.stringify(raw)}`);
    }
    if (parseAlpha(alpha) < 1) {
      throw invalidArgumentError(`color must be opaque, got ${JSON.stringify(raw)}`);
    }
    return `#${components.map((part) => byteToHex(parseRgbChannel(part))).join("")}`;
  }
  const hsl = lower.match(/^hsla?\((.*)\)$/);
  if (hsl) {
    const { components, alpha } = splitCssColorArgs(hsl[1]);
    if (components.length !== 3 || components.some((part) => part === "")) {
      throw invalidArgumentError(`invalid hsl color ${JSON.stringify(raw)}`);
    }
    if (parseAlpha(alpha) < 1) {
      throw invalidArgumentError(`color must be opaque, got ${JSON.stringify(raw)}`);
    }
    const hue = parseHslAngle(components[0]);
    const [r, g, b] = hslToRgb(hue, parsePercent(components[1], "saturation"), parsePercent(components[2], "lightness"));
    return `#${byteToHex(r)}${byteToHex(g)}${byteToHex(b)}`;
  }
  throw invalidArgumentError(`invalid color ${JSON.stringify(raw)}`);
}

export function trimEm(value) {
  return Number(value.toFixed(4)).toString();
}

export function escapeHtmlAttribute(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

export function escapeHtmlText(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

export function textLayerMarkup(text, width = null) {
  const style =
    typeof width === "number" && Number.isFinite(width) && width > 0
      ? `${TEXT_LAYER_STYLE};width:${trimEm(width)}em`
      : TEXT_LAYER_STYLE;
  return `<span class="${TEXT_LAYER_CLASS}" aria-hidden="true" style="${style}">${escapeHtmlText(text)}</span>`;
}

export function normalizeWrapWidth(value) {
  if (value === null || value === undefined) return null;
  const raw = String(value).trim().toLowerCase().replace(/em$/, "").trim();
  if (raw.length === 0) return null;
  const numeric = Number(raw);
  if (!Number.isFinite(numeric) || numeric <= 0) {
    throw invalidArgumentError(`wrap-width must be a positive number of em, got ${JSON.stringify(value)}`);
  }
  const hundredths = Math.round(numeric * 100);
  if (!Number.isSafeInteger(hundredths) || hundredths < 1 || hundredths > 4_294_967_295) {
    throw invalidArgumentError(`wrap-width is out of range: ${JSON.stringify(value)}`);
  }
  return hundredths / 100;
}

export function normalizeWrapAlign(value) {
  if (value === null || value === undefined) return null;
  const raw = String(value).trim().toLowerCase();
  if (raw.length === 0) return null;
  if (raw === "left" || raw === "center") return raw;
  throw invalidArgumentError(`wrap-align must be left or center, got ${JSON.stringify(value)}`);
}

export function normalizeFit(value) {
  if (value === null || value === undefined) return "scroll";
  const raw = String(value).trim().toLowerCase();
  if (raw.length === 0 || raw === "scroll") return "scroll";
  if (raw === "scale") return "scale";
  throw invalidArgumentError(`fit must be scroll or scale, got ${JSON.stringify(value)}`);
}

export function normalizeCopyMode(value) {
  if (value === null || value === undefined) return "tex";
  const raw = String(value).trim().toLowerCase();
  if (raw.length === 0 || raw === "tex") return "tex";
  if (raw === "source" || raw === "unicodemath") return raw;
  throw invalidArgumentError(`copy must be tex, source or unicodemath, got ${JSON.stringify(value)}`);
}

export function normalizeTextFontUrls(value) {
  if (value === null || value === undefined) return [];
  const raw = String(value).trim();
  if (raw.length === 0) return [];
  const urls = raw.split(/\s+/);
  const seen = new Set();
  for (const url of urls) {
    if (seen.has(url)) {
      throw invalidArgumentError(`duplicate text-font-url ${JSON.stringify(url)}`);
    }
    seen.add(url);
  }
  return urls;
}

export function canonicalTextFontUrl(value) {
  return normalizeTextFontUrls(value).join(" ");
}

export function hashBytes(bytes) {
  let first = 0x811c9dc5;
  let second = 0x9e3779b9;
  for (let index = 0; index < bytes.length; index += 1) {
    const byte = bytes[index];
    first = Math.imul(first ^ byte, 0x01000193);
    second = Math.imul(second ^ byte, 0x85ebca6b);
  }
  return `${(first >>> 0).toString(16).padStart(8, "0")}${(second >>> 0).toString(16).padStart(8, "0")}`;
}

export function computeSsrKey(options) {
  const selectable = Boolean(options.selectable);
  const copy = selectable ? normalizeCopyMode(options.copy ?? null) : "tex";
  const fit = normalizeFit(options.fit ?? null);
  const wrapWidth = normalizeWrapWidth(options.wrapWidth ?? null);
  const wrapAlign = normalizeWrapAlign(options.wrapAlign ?? null);
  const resolvedWrapAlign = wrapWidth === null ? "" : (wrapAlign ?? "center");
  const textFontUrl = canonicalTextFontUrl(options.textFontUrl ?? "");
  const canonical = JSON.stringify([
    SSR_SCHEMA,
    options.source ?? "",
    options.format ?? DEFAULT_FORMAT,
    Boolean(options.display),
    fit,
    wrapWidth ?? "",
    resolvedWrapAlign,
    normalizeColor(options.color ?? null) ?? "",
    options.fontUrl ?? "",
    options.preamble ?? "",
    options.ariaLabel ?? "",
    ...(textFontUrl.length > 0 ? [textFontUrl] : []),
    ...(selectable ? [true, ...(copy !== "tex" ? [copy] : [])] : []),
  ]);
  let hash = 0x811c9dc5;
  for (let index = 0; index < canonical.length; index += 1) {
    hash ^= canonical.charCodeAt(index);
    hash = Math.imul(hash, 0x01000193);
  }
  return `${SSR_SCHEMA}-${(hash >>> 0).toString(16).padStart(8, "0")}`;
}

export function formatSvgMarkup(svgText, { descent = 0, ariaLabel = null, markSsr = false, display = false, fit = "scroll" } = {}) {
  if (typeof svgText !== "string" || !svgText.startsWith("<svg")) {
    throw elementError("rendered SVG could not be formatted", { stage: "render" });
  }
  const openEnd = svgText.indexOf(">");
  if (openEnd < 0) {
    throw elementError("rendered SVG has no opening tag end", { stage: "render" });
  }
  const openTag = svgText.slice(0, openEnd);
  const rest = svgText.slice(openEnd + 1);
  const attrs = new Map();
  const pattern = /\s+([A-Za-z_:][-A-Za-z0-9_:.]*)="([^"]*)"/g;
  let match;
  while ((match = pattern.exec(openTag)) !== null) {
    attrs.set(match[1], match[2]);
  }
  const viewBox = attrs.get("viewBox");
  if (viewBox) {
    const parts = viewBox.trim().split(/[ ,]+/).map(Number);
    if (parts.length === 4 && parts.every(Number.isFinite) && parts[2] > 0 && parts[3] > 0) {
      attrs.set("width", `${trimEm(parts[2] / DEFAULT_PX_PER_EM)}em`);
      attrs.set("height", `${trimEm(parts[3] / DEFAULT_PX_PER_EM)}em`);
    }
  }
  const baselineOffset = Number.isFinite(descent) && descent > 0 ? -descent : 0;
  const displayMode = display ? "block" : "inline-block";
  const maxWidth = display && fit !== "scale" ? "none" : "100%";
  const margin = display ? ";margin:0 auto" : "";
  attrs.set(
    "style",
    `display:${displayMode};max-width:${maxWidth};height:auto${margin};vertical-align:${trimEm(baselineOffset)}em`,
  );
  if (!attrs.has("role")) attrs.set("role", "img");
  if (ariaLabel !== null && ariaLabel !== undefined && String(ariaLabel).length > 0) {
    attrs.set("aria-label", escapeHtmlAttribute(String(ariaLabel)));
  }
  if (markSsr) attrs.set("data-mathwright-ssr", String(SSR_SCHEMA));
  else attrs.delete("data-mathwright-ssr");
  const order = [
    "xmlns",
    "viewBox",
    "width",
    "height",
    "style",
    "role",
    "aria-label",
    "data-mathwright-ssr",
  ];
  const extras = [...attrs.keys()].filter((key) => !order.includes(key)).sort();
  const keys = [...order.filter((key) => attrs.has(key)), ...extras];
  const opening = `<svg${keys.map((key) => ` ${key}="${attrs.get(key)}"`).join("")}>`;
  return opening + rest;
}
