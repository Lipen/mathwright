import init, { MathwrightEngine } from "./pkg/mathwright_wasm.js";

const assetBase = new URL(".", import.meta.url);

const sourceInput = document.getElementById("source");
const formatSelect = document.getElementById("format");
const displayInput = document.getElementById("display");
const sizeInput = document.getElementById("size");
const fontSelect = document.getElementById("font");
const stageWrap = document.getElementById("stage-wrap");
const stage = document.getElementById("stage");
const stageBadge = document.getElementById("stage-badge");
const metricsBox = document.getElementById("metrics");
const errorBox = document.getElementById("error");
const samplesBox = document.getElementById("samples");
const liveInput = document.getElementById("live");
const actionsBox = document.getElementById("actions");
const tabs = Array.from(document.querySelectorAll("#tabs button"));
const modes = Array.from(document.querySelectorAll("#modes button"));
const app = document.querySelector("main.app");
const layoutButtons = Array.from(document.querySelectorAll("#layout-switch button"));

const AST_SAMPLE = JSON.stringify(
  {
    input_schema: "ast-json/1",
    display: true,
    expression: {
      id: 0,
      kind: {
        type: "row",
        children: [
          { id: 1, kind: { type: "identifier", text: "x", variant: "italic", role: "ordinary" } },
          { id: 2, kind: { type: "operator", symbol: "+", variant: "normal", role: "binary" } },
          { id: 3, kind: { type: "number", text: "1", variant: "normal", role: "ordinary" } },
        ],
      },
    },
    metadata: { display: true },
  },
  null,
  2,
);

const SAMPLES = [
  { label: "TeX fraction", format: "tex", input: "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}" },
  { label: "TeX sum", format: "tex", input: "\\sum_{i=1}^{n} i^2 = \\frac{n(n+1)(2n+1)}{6}" },
  { label: "TeX matrix", format: "tex", input: "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}" },
  { label: "TeX limit", format: "tex", input: "\\lim_{x \\to 0} \\frac{\\sin x}{x} = 1" },
  { label: "TeX integral", format: "tex", input: "\\int_0^\\infty e^{-x^2}\\,dx = \\frac{\\sqrt{\\pi}}{2}" },
  { label: "TeX styles", format: "tex", input: "\\mathbb{R}^n \\to \\mathbb{C}, \\quad \\widehat{f} = \\vec{v}" },
  { label: "UnicodeMath root", format: "unicodemath", input: "√(x² + y²)" },
  { label: "UnicodeMath fraction", format: "unicodemath", input: "{a+b}/c = d" },
  { label: "UnicodeMath matrix", format: "unicodemath", input: "■(a&b@c&d)" },
  { label: "MathML fraction", format: "mathml", input: "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>" },
  { label: "AST JSON", format: "ast-json", input: AST_SAMPLE },
  { label: "Error sample", format: "tex", input: "\\frac{" },
];

const DATA_TABS = new Set(["parse", "inspect", "measure", "validate", "capabilities", "fonts", "exports"]);

let engine = null;
let fontIds = {};
let activeMode = "render";
let activeTab = "svg";
let last = null;
let renderSequence = 0;
let stageSequence = 0;
let liveTimer = null;
let lastGood = null;

function readLayoutPreference() {
  try {
    return window.localStorage.getItem("mw-playground-layout");
  } catch (_error) {
    return null;
  }
}

function writeLayoutPreference(layout) {
  try {
    window.localStorage.setItem("mw-playground-layout", layout);
  } catch (_error) {
    // Storage can be unavailable in private or embedded contexts.
  }
}

function setLayout(layout, persist = true) {
  const value = layout === "stack" ? "stack" : "side";
  if (app) {
    app.dataset.layout = value;
  }
  layoutButtons.forEach((button) =>
    button.setAttribute("aria-pressed", String(button.dataset.layout === value)),
  );
  if (persist) {
    writeLayoutPreference(value);
  }
}

setLayout(readLayoutPreference() === "stack" ? "stack" : "side", false);

window.addEventListener("message", (event) => {
  if (event.data && event.data.type === "mw-theme") {
    document.documentElement.dataset.theme = event.data.scheme === "dark" ? "dark" : "light";
  }
});

for (const sample of SAMPLES) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = sample.label;
  button.addEventListener("click", () => {
    formatSelect.value = sample.format;
    sourceInput.value = sample.input;
    scheduleRenderNow();
  });
  samplesBox.appendChild(button);
}

async function ensureEngine() {
  if (engine) {
    return engine;
  }
  await init();
  const instance = new MathwrightEngine();
  const fonts = [
    ["latinmodern", "LM Math", "fonts/latinmodern-math.otf"],
    ["stix", "STIX Two Math", "fonts/STIXTwoMath-Regular.otf"],
  ];
  for (const [key, name, path] of fonts) {
    const url = new URL(path, assetBase);
    const response = await fetch(url);
    if (!response.ok) {
      throw new Error(`cannot load ${url}: HTTP ${response.status}`);
    }
    const data = new Uint8Array(await response.arrayBuffer());
    fontIds[key] = instance.registerFont(name, data);
  }
  instance.setDefaultMathFont(fontIds[fontSelect.value] ?? fontIds.latinmodern);
  engine = instance;
  return engine;
}

function options() {
  return {
    display: displayInput.checked,
    format: formatSelect.value,
  };
}

function pxPerEm() {
  const value = Number(sizeInput.value);
  return Number.isFinite(value) && value > 0 ? value : 32;
}

function clearError() {
  errorBox.textContent = "";
}

function setError(error) {
  const parts = [error?.name || "Error"];
  if (error?.code !== undefined) {
    parts.push(`code ${error.code}`);
  }
  if (error?.kind !== undefined) {
    parts.push(String(error.kind));
  }
  if (error?.offset !== undefined) {
    parts.push(`offset ${error.offset}`);
  }
  errorBox.textContent = `${parts.join(", ")}: ${error?.message || String(error)}`;
}

function download(name, blob) {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function renderSvgStage(svg) {
  stage.classList.remove("json-stage", "table-stage");
  stage.innerHTML = svg;
  stage.style.color = "var(--ink)";
}

function renderCanvasStage(commands) {
  stage.classList.remove("json-stage", "table-stage");
  const canvas = document.createElement("canvas");
  const dpr = window.devicePixelRatio || 1;
  canvas.width = Math.max(1, Math.ceil(commands.width * dpr));
  canvas.height = Math.max(1, Math.ceil(commands.height * dpr));
  canvas.style.width = `${commands.width}px`;
  canvas.style.height = `${commands.height}px`;
  const ctx = canvas.getContext("2d");
  ctx.scale(dpr, dpr);
  ctx.clearRect(0, 0, commands.width, commands.height);
  for (const item of commands.items) {
    const path = new Path2D(item.d);
    if (item.fill) {
      ctx.fillStyle = item.fill;
      ctx.fill(path);
    }
    if (item.stroke) {
      ctx.strokeStyle = item.stroke;
      ctx.lineWidth = item.strokeWidth ?? 1;
      ctx.stroke(path);
    }
  }
  stage.replaceChildren(canvas);
}

function renderPngStage(image) {
  stage.classList.remove("json-stage", "table-stage");
  const canvas = document.createElement("canvas");
  canvas.width = image.width;
  canvas.height = image.height;
  const ctx = canvas.getContext("2d");
  const pixels = new Uint8ClampedArray(image.data);
  const imageData = new ImageData(pixels, image.width, image.height);
  ctx.putImageData(imageData, 0, 0);
  const img = document.createElement("img");
  img.src = canvas.toDataURL("image/png");
  img.alt = "Rasterized formula";
  stage.replaceChildren(img);
  return canvas;
}

function renderTextStage(text, json = false) {
  stage.classList.remove("table-stage");
  stage.classList.toggle("json-stage", json);
  const pre = document.createElement("pre");
  pre.textContent = text;
  stage.replaceChildren(pre);
}

function renderJsonStage(value, fallback) {
  if (value === null || value === undefined) {
    renderTextStage(fallback, true);
    return;
  }
  renderTextStage(JSON.stringify(value, null, 2), true);
}

function renderFontsStage(inspection) {
  const report = inspection?.font_metrics;
  if (!report) {
    renderTextStage("No font metrics available for this input", true);
    return;
  }
  stage.classList.remove("json-stage");
  stage.classList.add("table-stage");
  const wrap = document.createElement("div");
  wrap.className = "fonts-report";
  const summary = document.createElement("p");
  summary.textContent =
    `schema ${report.schema_version} · default math ${report.default_math_font ?? "none"} · ` +
    `default text ${report.default_text_font ?? "none"} · ${report.fonts.length} font(s)`;
  const table = document.createElement("table");
  const header = document.createElement("tr");
  for (const label of [
    "font",
    "fingerprint",
    "upem",
    "glyphs",
    "code points",
    "variants",
    "assemblies",
    "covered / requested",
  ]) {
    const th = document.createElement("th");
    th.textContent = label;
    header.appendChild(th);
  }
  table.appendChild(header);
  for (const font of report.fonts) {
    const coverage = font.coverage ?? [];
    const covered = coverage.filter((entry) => entry.covered).length;
    const row = document.createElement("tr");
    for (const value of [
      font.name,
      font.fingerprint,
      font.units_per_em,
      font.glyph_count,
      font.code_point_count,
      font.variant_count,
      font.assembly_count,
      `${covered} / ${coverage.length}`,
    ]) {
      const td = document.createElement("td");
      td.textContent = String(value);
      row.appendChild(td);
    }
    table.appendChild(row);
  }
  wrap.replaceChildren(summary, table);
  stage.replaceChildren(wrap);
}

async function sha256Hex(bytes) {
  if (!globalThis.crypto?.subtle) {
    return null;
  }
  const digest = await globalThis.crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function artifactMeta(bytes) {
  return { bytes: bytes.length, sha256: await sha256Hex(bytes) };
}

async function computeExports(result) {
  const encoder = new TextEncoder();
  const exportsData = {};
  exportsData.svg = await artifactMeta(encoder.encode(result.svg));
  exportsData.pdf = await artifactMeta(new Uint8Array(result.pdf));
  exportsData.mathml = await artifactMeta(encoder.encode(result.mathml));
  exportsData.commands = {
    items: result.commands.items.length,
    ...(await artifactMeta(encoder.encode(JSON.stringify(result.commands)))),
  };
  if (result.rgba) {
    exportsData.png = {
      width: result.rgba.width,
      height: result.rgba.height,
      bytes: result.rgba.data.byteLength ?? result.rgba.data.length ?? 0,
    };
  }
  return exportsData;
}

function scheduleRender() {
  if (!liveInput.checked) {
    return;
  }
  clearTimeout(liveTimer);
  liveTimer = setTimeout(() => {
    liveTimer = null;
    render();
  }, 180);
}

function scheduleRenderNow() {
  clearTimeout(liveTimer);
  liveTimer = null;
  render();
}

function setMode(mode) {
  activeMode = mode;
  modes.forEach((button) =>
    button.setAttribute("aria-selected", String(button.dataset.mode === mode)),
  );
  tabs.forEach((tab) => tab.classList.toggle("hidden", tab.dataset.mode !== mode));
  actionsBox.classList.toggle("hidden", mode !== "render");
  if (!tabs.some((tab) => tab.dataset.mode === mode && tab.dataset.tab === activeTab)) {
    activeTab = mode === "render" ? "svg" : "parse";
  }
  tabs.forEach((tab) =>
    tab.setAttribute("aria-selected", String(tab.dataset.tab === activeTab)),
  );
  updateStage();
}

function currentResult() {
  return last && last.error && lastGood ? lastGood : last;
}

function updateStaleIndicator() {
  const failed = Boolean(last?.error);
  stageWrap?.classList.toggle("is-stale", failed);
  if (!stageBadge) {
    return;
  }
  if (!failed) {
    stageBadge.classList.add("hidden");
    stageBadge.textContent = "";
    stageBadge.removeAttribute("title");
    return;
  }
  const rawKind = String(last.error?.kind || "Input").replace(/_/g, " ");
  const kind = rawKind.charAt(0).toUpperCase() + rawKind.slice(1);
  stageBadge.textContent = lastGood
    ? `${kind} error · showing last valid result`
    : `${kind} error · no valid result yet`;
  stageBadge.title = last.error?.message || String(last.error);
  stageBadge.classList.remove("hidden");
}

function updateMetrics(result) {
  const display = currentResult();
  if (!display) {
    metricsBox.textContent = "";
    return;
  }
  const parts = [];
  if (result?.error) {
    parts.push(lastGood ? "last valid result" : "input error");
  }
  parts.push(`format ${display.validate?.format || display.format}`);
  if (display.info) {
    parts.push(
      `width ${display.info.width.toFixed(3)} em`,
      `ascent ${display.info.ascent.toFixed(3)} em`,
      `descent ${display.info.descent.toFixed(3)} em`,
    );
  }
  if (display.commands) {
    parts.push(`${display.commands.items.length} draw commands`);
  }
  if (display.inspect?.losses?.length) {
    parts.push(`${display.inspect.losses.length} losses`);
  }
  if (display.validate?.diagnostics?.length) {
    parts.push(`${display.validate.diagnostics.length} diagnostics`);
  }
  metricsBox.textContent = parts.join(" · ");
}

async function updateStage() {
  if (!last) {
    return;
  }
  const sequence = ++stageSequence;
  const tab = activeTab;
  const result = currentResult();
  if (!result) {
    return;
  }
  if (DATA_TABS.has(tab)) {
    if (tab === "capabilities") {
      renderJsonStage(result.capabilities, "No capabilities available");
    } else if (tab === "validate") {
      renderJsonStage(result.validate, "No validation report");
    } else if (tab === "fonts") {
      renderFontsStage(result.inspect);
    } else if (tab === "exports") {
      if (!result.exports) {
        renderTextStage("Computing exports and hashes...", true);
        const exportsData = await computeExports(result);
        if (sequence === stageSequence && activeTab === "exports" && currentResult() === result) {
          result.exports = exportsData;
          renderJsonStage(exportsData, "No exports available");
        }
      } else {
        renderJsonStage(result.exports, "No exports available");
      }
    } else if (tab === "parse") {
      renderJsonStage(result.parse, "Parse did not produce IR for this input");
    } else if (tab === "inspect") {
      renderJsonStage(result.inspect, "Inspect did not produce a model for this input");
    } else if (tab === "measure") {
      renderJsonStage(result.measure, "Measure did not produce metrics for this input");
    }
    return;
  }
  if (last.error && !lastGood) {
    stage.classList.remove("json-stage", "table-stage");
    stage.replaceChildren();
    return;
  }
  if (tab === "svg") {
    renderSvgStage(result.svg);
  } else if (tab === "canvas") {
    renderCanvasStage(result.commands);
  } else if (tab === "png") {
    if (result.rgba) {
      renderPngStage(result.rgba);
    } else {
      renderTextStage("Rendering PNG...");
      const currentEngine = await ensureEngine();
      if (sequence !== stageSequence || activeTab !== "png" || currentResult() !== result) {
        return;
      }
      if (result.font && fontIds[result.font]) {
        currentEngine.setDefaultMathFont(fontIds[result.font]);
      }
      result.rgba = currentEngine.renderRgba(result.source, result.opts, result.px);
      renderPngStage(result.rgba);
    }
  } else if (tab === "pdf") {
    renderTextStage(
      `Vector PDF ready: ${result.pdf.length} bytes, ${result.pdf.length >= 1024 ? (result.pdf.length / 1024).toFixed(1) + " KiB" : result.pdf.length + " B"}.\nUse "Download PDF" to save it.`,
    );
  } else if (tab === "mathml") {
    renderTextStage(result.mathml);
  }
}

async function render() {
  clearError();
  const sequence = ++renderSequence;
  try {
    const currentEngine = await ensureEngine();
    const opts = options();
    const px = pxPerEm();
    const font = fontSelect.value;
    currentEngine.setDefaultMathFont(fontIds[font] ?? fontIds.latinmodern);
    const source = sourceInput.value;
    const format = formatSelect.value;
    const validate = currentEngine.validate(source, format);
    const capabilities = currentEngine.capabilities();
    let result = { format, validate, capabilities, error: null, source, opts, px, font };
    try {
      const info = currentEngine.layout(source, opts);
      const svg = currentEngine.renderSvg(source, opts, px);
      const commands = currentEngine.sceneToCommands(source, opts, px);
      const pdf = currentEngine.renderPdf(source, opts, px);
      const mathml = currentEngine.renderMathMl(source, opts);
      const parse = currentEngine.parse(source, format, opts);
      const inspect = currentEngine.inspect(source, format, opts);
      const measure = currentEngine.measure(source, format, opts);
      result = {
        ...result,
        info,
        svg,
        commands,
        pdf,
        mathml,
        parse,
        inspect,
        measure,
        rgba: null,
      };
    } catch (error) {
      result.error = error;
    }
    if (sequence !== renderSequence) {
      return;
    }
    last = result;
    if (!result.error) {
      lastGood = result;
    }
    updateStaleIndicator();
    updateMetrics(last);
    if (last.error) {
      setError(last.error);
    }
    await updateStage();
  } catch (error) {
    if (sequence !== renderSequence) {
      return;
    }
    last = {
      format: formatSelect.value,
      error,
      validate: null,
      capabilities: null,
      source: sourceInput.value,
      opts: options(),
      px: pxPerEm(),
      font: fontSelect.value,
    };
    updateStaleIndicator();
    updateMetrics(last);
    setError(error);
    await updateStage();
  }
}

async function ensurePng() {
  const result = currentResult();
  if (!result || result.error) {
    return null;
  }
  if (!result.rgba) {
    const currentEngine = await ensureEngine();
    if (result.font && fontIds[result.font]) {
      currentEngine.setDefaultMathFont(fontIds[result.font]);
    }
    result.rgba = currentEngine.renderRgba(result.source, result.opts, result.px);
  }
  return result.rgba;
}

function toCanvas(image) {
  const canvas = document.createElement("canvas");
  canvas.width = image.width;
  canvas.height = image.height;
  const ctx = canvas.getContext("2d");
  ctx.putImageData(new ImageData(new Uint8ClampedArray(image.data), image.width, image.height), 0, 0);
  return canvas;
}

document.getElementById("render").addEventListener("click", scheduleRenderNow);
sourceInput.addEventListener("input", scheduleRender);
sourceInput.addEventListener("keydown", (event) => {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    scheduleRenderNow();
  }
});
liveInput.addEventListener("change", () => {
  if (liveInput.checked) {
    scheduleRenderNow();
  }
});
formatSelect.addEventListener("change", scheduleRenderNow);
fontSelect.addEventListener("change", scheduleRenderNow);
displayInput.addEventListener("change", scheduleRenderNow);
sizeInput.addEventListener("change", scheduleRenderNow);
modes.forEach((button) => {
  button.addEventListener("click", () => setMode(button.dataset.mode || "render"));
});
layoutButtons.forEach((button) => {
  button.addEventListener("click", () => setLayout(button.dataset.layout || "side"));
});
tabs.forEach((button) => {
  button.addEventListener("click", () => {
    activeTab = button.dataset.tab || "svg";
    tabs.forEach((tab) => tab.setAttribute("aria-selected", String(tab === button)));
    updateStage();
  });
});

document.getElementById("download-svg").addEventListener("click", () => {
  const result = currentResult();
  if (!result || result.error || !result.svg) return;
  download("formula.svg", new Blob([result.svg], { type: "image/svg+xml" }));
});
document.getElementById("download-png").addEventListener("click", async () => {
  const result = currentResult();
  if (!result || result.error) return;
  try {
    const image = await ensurePng();
    if (!image) return;
    const canvas = toCanvas(image);
    canvas.toBlob((blob) => {
      if (blob) download("formula.png", blob);
    }, "image/png");
  } catch (error) {
    setError(error);
  }
});
document.getElementById("download-pdf").addEventListener("click", () => {
  const result = currentResult();
  if (!result || result.error || !result.pdf) return;
  download("formula.pdf", new Blob([result.pdf], { type: "application/pdf" }));
});
document.getElementById("copy-mathml").addEventListener("click", async () => {
  const result = currentResult();
  if (!result || result.error || !result.mathml) return;
  try {
    await navigator.clipboard.writeText(result.mathml);
  } catch {
    activeTab = "mathml";
    tabs.forEach((tab) => tab.setAttribute("aria-selected", String(tab.dataset.tab === "mathml")));
    updateStage();
  }
});

await render();
