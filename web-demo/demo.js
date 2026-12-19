import init, { MathWrightEngine } from "../crates/mathwright-wasm/pkg/mathwright_wasm.js";

const texInput = document.getElementById("tex");
const displayInput = document.getElementById("display");
const sizeInput = document.getElementById("size");
const fontSelect = document.getElementById("font");
const stage = document.getElementById("stage");
const metricsBox = document.getElementById("metrics");
const errorBox = document.getElementById("error");
const tabs = Array.from(document.querySelectorAll("#tabs button"));
const samples = Array.from(document.querySelectorAll("#samples button"));

let engine = null;
let fontIds = {};
let activeTab = "svg";
let last = null;
let renderSequence = 0;

async function ensureEngine() {
  if (engine) {
    return engine;
  }
  await init();
  const instance = new MathWrightEngine();
  const fonts = [
    ["latinmodern", "LM Math", "../fonts/latinmodern-math.otf"],
    ["stix", "STIX Two Math", "../fonts/STIXTwoMath-Regular.otf"],
  ];
  for (const [key, name, url] of fonts) {
    const response = await fetch(url);
    if (!response.ok) {
      throw new Error(`cannot load ${url}, serve the repository root over HTTP`);
    }
    const data = new Uint8Array(await response.arrayBuffer());
    fontIds[key] = instance.registerFont(name, data);
  }
  instance.setDefaultMathFont(fontIds[fontSelect.value] ?? fontIds.latinmodern);
  engine = instance;
  return engine;
}

function options() {
  return { display: displayInput.checked };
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
  stage.innerHTML = svg;
  stage.style.color = "var(--ink)";
}

function renderCanvasStage(commands) {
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

function renderTextStage(text) {
  const pre = document.createElement("pre");
  pre.textContent = text;
  stage.replaceChildren(pre);
}

async function updateStage() {
  if (!last) {
    return;
  }
  const sequence = ++renderSequence;
  const { svg, commands, rgba, pdf, mathml } = last;
  if (activeTab === "svg") {
    renderSvgStage(svg);
  } else if (activeTab === "canvas") {
    renderCanvasStage(commands);
  } else if (activeTab === "png") {
    if (rgba) {
      renderPngStage(rgba);
    } else {
      renderTextStage("Rendering PNG...");
      const engine = await ensureEngine();
      const opts = options();
      last.rgba = engine.renderRgba(texInput.value, opts, pxPerEm());
      if (sequence === renderSequence && activeTab === "png") {
        renderPngStage(last.rgba);
      }
    }
  } else if (activeTab === "pdf") {
    if (pdf) {
      renderTextStage(
        `Vector PDF ready: ${pdf.length} bytes, ${pdf.length >= 1024 ? (pdf.length / 1024).toFixed(1) + " KiB" : pdf.length + " B"}.\nUse "Download PDF" to save it.`,
      );
    }
  } else if (activeTab === "mathml") {
    renderTextStage(mathml);
  }
}

async function render() {
  clearError();
  const sequence = ++renderSequence;
  try {
    const engine = await ensureEngine();
    const opts = options();
    const px = pxPerEm();
    engine.setDefaultMathFont(fontIds[fontSelect.value] ?? fontIds.latinmodern);
    const tex = texInput.value;
    const info = engine.layout(tex, opts);
    const svg = engine.renderSvg(tex, opts, px);
    const commands = engine.sceneToCommands(tex, opts, px);
    const pdf = engine.renderPdf(tex, opts, px);
    const mathml = engine.renderMathMl(tex, opts);
    if (sequence !== renderSequence) {
      return;
    }
    last = { svg, commands, pdf, mathml, rgba: null };
    metricsBox.textContent =
      `width ${info.width.toFixed(3)} em · ascent ${info.ascent.toFixed(3)} em · ` +
      `descent ${info.descent.toFixed(3)} em · ${commands.items.length} draw commands`;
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
  if (!last) {
    return null;
  }
  if (!last.rgba) {
    const engine = await ensureEngine();
    last.rgba = engine.renderRgba(texInput.value, options(), pxPerEm());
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
texInput.addEventListener("keydown", (event) => {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    render();
  }
});
fontSelect.addEventListener("change", render);
displayInput.addEventListener("change", render);
sizeInput.addEventListener("change", render);
samples.forEach((button) => {
  button.addEventListener("click", () => {
    texInput.value = button.dataset.tex || "";
    render();
  });
});
tabs.forEach((button) => {
  button.addEventListener("click", () => {
    activeTab = button.dataset.tab || "svg";
    tabs.forEach((tab) => tab.setAttribute("aria-selected", String(tab === button)));
    updateStage();
  });
});

document.getElementById("download-svg").addEventListener("click", () => {
  if (!last) return;
  download("formula.svg", new Blob([last.svg], { type: "image/svg+xml" }));
});
document.getElementById("download-png").addEventListener("click", async () => {
  if (!last) return;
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
  if (!last) return;
  download("formula.pdf", new Blob([last.pdf], { type: "application/pdf" }));
});
document.getElementById("copy-mathml").addEventListener("click", async () => {
  if (!last) return;
  try {
    await navigator.clipboard.writeText(last.mathml);
  } catch {
    renderTextStage(last.mathml);
    activeTab = "mathml";
    tabs.forEach((tab) => tab.setAttribute("aria-selected", String(tab.dataset.tab === "mathml")));
  }
});

render();
