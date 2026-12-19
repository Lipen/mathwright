import init, { MathwrightEngine } from "./pkg/mathwright_wasm.js";

const assetBase = new URL(".", import.meta.url);

const sourceInput = document.getElementById("source");
const formatSelect = document.getElementById("format");
const displayInput = document.getElementById("display");
const sizeInput = document.getElementById("size");
const fontSelect = document.getElementById("font");
const stage = document.getElementById("stage");
const metricsBox = document.getElementById("metrics");
const errorBox = document.getElementById("error");
const samplesBox = document.getElementById("samples");
const tabs = Array.from(document.querySelectorAll("#tabs button"));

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

const DATA_TABS = new Set(["parse", "inspect", "measure", "validate", "capabilities"]);

let engine = null;
let fontIds = {};
let activeTab = "svg";
let last = null;
let renderSequence = 0;
let stageSequence = 0;

for (const sample of SAMPLES) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = sample.label;
  button.addEventListener("click", () => {
    formatSelect.value = sample.format;
    sourceInput.value = sample.input;
    render();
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
  stage.classList.remove("json-stage");
  stage.innerHTML = svg;
  stage.style.color = "var(--ink)";
}

function renderCanvasStage(commands) {
  stage.classList.remove("json-stage");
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
  stage.classList.remove("json-stage");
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

function updateMetrics(result) {
  const parts = [`format ${result.validate?.format || result.format}`];
  if (result.info) {
    parts.push(
      `width ${result.info.width.toFixed(3)} em`,
      `ascent ${result.info.ascent.toFixed(3)} em`,
      `descent ${result.info.descent.toFixed(3)} em`,
    );
  }
  if (result.commands) {
    parts.push(`${result.commands.items.length} draw commands`);
  }
  if (result.inspect?.losses?.length) {
    parts.push(`${result.inspect.losses.length} losses`);
  }
  if (result.validate?.diagnostics?.length) {
    parts.push(`${result.validate.diagnostics.length} diagnostics`);
  }
  metricsBox.textContent = parts.join(" · ");
}

async function updateStage() {
  if (!last) {
    return;
  }
  const sequence = ++stageSequence;
  const tab = activeTab;
  if (DATA_TABS.has(tab)) {
    if (tab === "capabilities") {
      renderJsonStage(last.capabilities, "No capabilities available");
    } else if (tab === "validate") {
      renderJsonStage(last.validate, "No validation report");
    } else if (tab === "parse") {
      renderJsonStage(last.parse, "Parse did not produce IR for this input");
    } else if (tab === "inspect") {
      renderJsonStage(last.inspect, "Inspect did not produce a model for this input");
    } else if (tab === "measure") {
      renderJsonStage(last.measure, "Measure did not produce metrics for this input");
    }
    return;
  }
  if (last.error) {
    stage.classList.remove("json-stage");
    stage.replaceChildren();
    return;
  }
  if (tab === "svg") {
    renderSvgStage(last.svg);
  } else if (tab === "canvas") {
    renderCanvasStage(last.commands);
  } else if (tab === "png") {
    if (last.rgba) {
      renderPngStage(last.rgba);
    } else {
      renderTextStage("Rendering PNG...");
      const currentEngine = await ensureEngine();
      last.rgba = currentEngine.renderRgba(sourceInput.value, options(), pxPerEm());
      if (sequence === stageSequence && activeTab === "png") {
        renderPngStage(last.rgba);
      }
    }
  } else if (tab === "pdf") {
    renderTextStage(
      `Vector PDF ready: ${last.pdf.length} bytes, ${last.pdf.length >= 1024 ? (last.pdf.length / 1024).toFixed(1) + " KiB" : last.pdf.length + " B"}.\nUse "Download PDF" to save it.`,
    );
  } else if (tab === "mathml") {
    renderTextStage(last.mathml);
  }
}

async function render() {
  clearError();
  const sequence = ++renderSequence;
  try {
    const currentEngine = await ensureEngine();
    const opts = options();
    const px = pxPerEm();
    currentEngine.setDefaultMathFont(fontIds[fontSelect.value] ?? fontIds.latinmodern);
    const source = sourceInput.value;
    const format = formatSelect.value;
    const validate = currentEngine.validate(source, format);
    const capabilities = currentEngine.capabilities();
    let result = { format, validate, capabilities, error: null };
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
    updateMetrics(last);
    if (last.error) {
      setError(last.error);
    }
    await updateStage();
  } catch (error) {
    if (sequence !== renderSequence) {
      return;
    }
    last = null;
    stage.replaceChildren();
    metricsBox.textContent = "";
    setError(error);
  }
}

async function ensurePng() {
  if (!last || last.error) {
    return null;
  }
  if (!last.rgba) {
    const currentEngine = await ensureEngine();
    last.rgba = currentEngine.renderRgba(sourceInput.value, options(), pxPerEm());
  }
  return last.rgba;
}

function toCanvas(image) {
  const canvas = document.createElement("canvas");
  canvas.width = image.width;
  canvas.height = image.height;
  const ctx = canvas.getContext("2d");
  ctx.putImageData(new ImageData(new Uint8ClampedArray(image.data), image.width, image.height), 0, 0);
  return canvas;
}

document.getElementById("render").addEventListener("click", render);
sourceInput.addEventListener("keydown", (event) => {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    render();
  }
});
formatSelect.addEventListener("change", render);
fontSelect.addEventListener("change", render);
displayInput.addEventListener("change", render);
sizeInput.addEventListener("change", render);
tabs.forEach((button) => {
  button.addEventListener("click", () => {
    activeTab = button.dataset.tab || "svg";
    tabs.forEach((tab) => tab.setAttribute("aria-selected", String(tab === button)));
    updateStage();
  });
});

document.getElementById("download-svg").addEventListener("click", () => {
  if (!last || !last.svg) return;
  download("formula.svg", new Blob([last.svg], { type: "image/svg+xml" }));
});
document.getElementById("download-png").addEventListener("click", async () => {
  if (!last || last.error) return;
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
  if (!last || !last.pdf) return;
  download("formula.pdf", new Blob([last.pdf], { type: "application/pdf" }));
});
document.getElementById("copy-mathml").addEventListener("click", async () => {
  if (!last || !last.mathml) return;
  try {
    await navigator.clipboard.writeText(last.mathml);
  } catch {
    activeTab = "mathml";
    tabs.forEach((tab) => tab.setAttribute("aria-selected", String(tab.dataset.tab === "mathml")));
    updateStage();
  }
});

render();
