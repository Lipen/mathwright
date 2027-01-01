// Remark plugin that replaces remark-math nodes with Mathwright SSR HTML.
// It keeps the formula source in the generated <mathwright-formula> host and
// leaves non-math nodes untouched.

function formulaLine(node) {
  const line = node?.position?.start?.line;
  return Number.isInteger(line) ? line : null;
}

async function replaceMath(node, renderFormulaHtml, options) {
  if (!node || typeof node !== "object") return;
  const children = node.children;
  if (!Array.isArray(children)) return;

  for (let index = 0; index < children.length; index += 1) {
    const child = children[index];
    if (!child || typeof child !== "object") continue;
    if (child.type !== "inlineMath" && child.type !== "math") {
      await replaceMath(child, renderFormulaHtml, options);
      continue;
    }

    const display = child.type === "math";
    const source = typeof child.value === "string" ? child.value : "";
    let html;
    try {
      html = await renderFormulaHtml(source, { ...options, display });
    } catch (error) {
      const message =
        error && typeof error === "object" && typeof error.message === "string"
          ? error.message
          : String(error);
      const line = formulaLine(child);
      const prefix = line === null ? "Mathwright failed" : `Mathwright failed on line ${line}`;
      throw new Error(`${prefix}: ${message}`, { cause: error });
    }

    const replacement = { type: "html", value: html };
    if (child.position) replacement.position = child.position;
    children[index] = replacement;
  }
}

/**
 * Creates a remark transformer that renders inline and display math with
 * `@mathwright/wasm/ssr`.
 *
 * The `renderFormulaHtml` option can be supplied for testing or for a custom
 * SSR wrapper. Otherwise the package subpath is imported lazily.
 */
export default function remarkMathwright(options = {}) {
  const { renderFormulaHtml, ...formulaOptions } = options;
  if (renderFormulaHtml !== undefined && typeof renderFormulaHtml !== "function") {
    throw new TypeError("renderFormulaHtml must be a function");
  }

  return async function transform(tree) {
    const render =
      renderFormulaHtml ??
      (await import("@mathwright/wasm/ssr")).renderFormulaHtml;
    if (typeof render !== "function") {
      throw new TypeError("@mathwright/wasm/ssr must export renderFormulaHtml");
    }
    await replaceMath(tree, render, formulaOptions);
  };
}

export { remarkMathwright };
