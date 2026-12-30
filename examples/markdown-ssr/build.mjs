import { existsSync } from "node:fs";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { renderMarkdownMath } from "./markdown-math.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const outputDir = join(here, "output");
const clientDir = join(outputDir, "mathwright");

function escapeHtml(text) {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function renderInline(text) {
  return text
    .split(/(`[^`]*`)/g)
    .map((chunk) => {
      if (chunk.startsWith("`") && chunk.endsWith("`") && chunk.length >= 2) {
        return `<code>${escapeHtml(chunk.slice(1, -1))}</code>`;
      }
      return escapeHtml(chunk).replaceAll("\\$", "$");
    })
    .join("");
}

// Minimal Markdown renderer for the fixture. Replace it with your site's renderer.
function renderMarkdown(source) {
  const lines = source.split("\n");
  const parts = [];
  let paragraph = [];

  const flush = () => {
    if (paragraph.length === 0) return;
    parts.push(`<p>${renderInline(paragraph.join(" ").trim())}</p>`);
    paragraph = [];
  };

  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    const trimmed = line.trim();
    const fence = /^(`{3,}|~{3,})/.exec(trimmed);

    if (fence) {
      flush();
      const marker = fence[1];
      const code = [];
      index += 1;
      while (index < lines.length && !lines[index].trim().startsWith(marker)) {
        code.push(lines[index]);
        index += 1;
      }
      parts.push(`<pre><code>${escapeHtml(code.join("\n"))}</code></pre>`);
      continue;
    }

    if (trimmed.length === 0) {
      flush();
      continue;
    }

    const heading = /^(#{1,3})\s+(.*)$/.exec(trimmed);
    if (heading) {
      flush();
      const level = heading[1].length;
      parts.push(`<h${level}>${renderInline(heading[2])}</h${level}>`);
      continue;
    }

    paragraph.push(trimmed);
  }

  flush();
  return parts.join("\n");
}

async function loadSsr() {
  if (process.env.MATHWRIGHT_WASM_DIR) {
    const dir = resolve(process.env.MATHWRIGHT_WASM_DIR);
    const entry = join(dir, "ssr.js");
    if (!existsSync(entry)) {
      throw new Error(`MATHWRIGHT_WASM_DIR does not contain ssr.js: ${dir}`);
    }
    return { module: await import(pathToFileURL(entry).href), dir };
  }

  try {
    const url = import.meta.resolve("@mathwright/wasm/ssr");
    return { module: await import(url), dir: dirname(fileURLToPath(url)) };
  } catch {
    const localDir = resolve(here, "../../crates/mathwright-wasm/pkg");
    const entry = join(localDir, "ssr.js");
    if (existsSync(entry)) {
      return { module: await import(pathToFileURL(entry).href), dir: localDir };
    }
    throw new Error(
      "Install @mathwright/wasm with `npm install`, or run `just web-build` and set MATHWRIGHT_WASM_DIR.",
    );
  }
}

const clientFiles = [
  "element.js",
  "element-shared.js",
  "slim/mathwright_wasm.js",
  "slim/mathwright_wasm_bg.wasm",
  "fonts/latinmodern-math.otf",
];

async function copyClientAssets(packageDir) {
  await mkdir(clientDir, { recursive: true });
  for (const file of clientFiles) {
    const target = join(clientDir, file);
    await mkdir(dirname(target), { recursive: true });
    await copyFile(join(packageDir, file), target);
  }
  const license = join(packageDir, "fonts/GUST-FONT-LICENSE.txt");
  if (existsSync(license)) {
    await copyFile(license, join(clientDir, "fonts/GUST-FONT-LICENSE.txt"));
  }
}

function page(body) {
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Mathwright Markdown SSR example</title>
  <style>
    :root { color-scheme: light dark; }
    body { margin: 0; font: 16px/1.6 Georgia, "Times New Roman", serif; }
    main { max-width: 46rem; margin: 0 auto; padding: 3rem 1.5rem; }
    pre { overflow-x: auto; padding: 0.75rem 1rem; border-radius: 6px; background: color-mix(in srgb, currentColor 8%, transparent); font: 0.875rem/1.5 ui-monospace, SFMono-Regular, Menlo, monospace; }
    code { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
    mathwright-formula[display] { margin: 1rem 0; text-align: center; }
  </style>
</head>
<body>
  <main>
${body}
  </main>
  <script type="module" src="./mathwright/element.js"></script>
</body>
</html>
`;
}

const ssr = await loadSsr();
const markdown = await readFile(join(here, "input.md"), "utf8");
const body = await renderMarkdownMath(markdown, {
  renderFormulaHtml: ssr.module.renderFormulaHtml,
  renderMarkdown,
});

await copyClientAssets(ssr.dir);
await mkdir(outputDir, { recursive: true });
await writeFile(join(outputDir, "index.html"), page(body));
console.log(`wrote ${join(outputDir, "index.html")}`);
