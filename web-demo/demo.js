import init, { MathWrightEngine } from "../crates/mathwright-wasm/pkg/mathwright_wasm.js";

const texInput = document.getElementById("tex");
const displayInput = document.getElementById("display");
const sizeInput = document.getElementById("size");
const preview = document.getElementById("preview");
const metrics = document.getElementById("metrics");
const errorBox = document.getElementById("error");

let engine = null;

async function ensureEngine() {
  if (engine) {
    return engine;
  }
  await init();
  const instance = new MathWrightEngine();
  const response = await fetch("../fonts/latinmodern-math.otf");
  if (!response.ok) {
    throw new Error("cannot load fonts/latinmodern-math.otf, serve the repository root over HTTP");
  }
  const font = new Uint8Array(await response.arrayBuffer());
  const id = instance.registerFont("lm-math", font);
  instance.setDefaultMathFont(id);
  engine = instance;
  return engine;
}

async function render() {
  errorBox.textContent = "";
  try {
    const current = await ensureEngine();
    const opts = { display: displayInput.checked };
    const size = Number(sizeInput.value) || 32;
    const svg = current.renderSvg(texInput.value, opts, size);
    const info = current.layout(texInput.value, opts);
    preview.innerHTML = svg;
    metrics.textContent = `width ${info.width.toFixed(3)} em, ascent ${info.ascent.toFixed(3)} em, descent ${info.descent.toFixed(3)} em`;
  } catch (error) {
    preview.innerHTML = "";
    metrics.textContent = "";
    errorBox.textContent = `${error.name || "Error"} (${error.code ?? "?"}): ${error.message}`;
  }
}

document.getElementById("render").addEventListener("click", render);
texInput.addEventListener("keydown", (event) => {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    render();
  }
});
render();
