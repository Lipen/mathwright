import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

export interface FormulaSsrOptions {
  display?: boolean;
  ariaLabel?: string;
  selectable?: boolean;
}

export interface FormulaSsrResult {
  key: string;
  svg: string;
  mathml: string;
  tex: string;
  shadowHtml: string;
}

interface SsrModules {
  ssr: {
    renderFormulaSvg: (
      input: string,
      options: { display?: boolean; ariaLabel?: string },
    ) => Promise<{ svg: string; mathml: string; tex: string }>;
  };
  shared: {
    computeSsrKey: (options: Record<string, unknown>) => string;
    textLayerMarkup: (text: string) => string;
    TEXT_LAYER_CSS: string;
  };
}

let modulesPromise: Promise<SsrModules> | null = null;

function generatedRoot(): string {
  const candidates = [
    resolve(process.cwd(), ".generated", "mathwright-wasm"),
    resolve(process.cwd(), "website", ".generated", "mathwright-wasm"),
  ];
  for (const candidate of candidates) {
    if (existsSync(join(candidate, "ssr.js"))) return candidate;
  }
  throw new Error(
    "Mathwright SSR modules are not staged. Run `just web-build` or `npm run stage` before building the website.",
  );
}

async function loadModules(): Promise<SsrModules> {
  if (!modulesPromise) {
    modulesPromise = (async () => {
      const root = generatedRoot();
      // The generated package path is selected at build time after staging, so it cannot be a static import.
      const ssr = await import(/* @vite-ignore */ pathToFileURL(join(root, "ssr.js")).href);
      const shared = await import(/* @vite-ignore */ pathToFileURL(join(root, "element-shared.js")).href);
      return { ssr, shared } as SsrModules;
    })();
    modulesPromise.catch(() => {
      modulesPromise = null;
    });
  }
  return modulesPromise;
}

export async function renderFormulaSsr(
  tex: string,
  options: FormulaSsrOptions = {},
): Promise<FormulaSsrResult> {
  const { ssr, shared } = await loadModules();
  const display = Boolean(options.display);
  const selectable = options.selectable !== false;
  const result = await ssr.renderFormulaSvg(tex, {
    display,
    ariaLabel: options.ariaLabel,
  });
  const key = shared.computeSsrKey({
    source: tex,
    format: "tex",
    display,
    color: null,
    fontUrl: "",
    preamble: "",
    ariaLabel: options.ariaLabel ?? "",
    selectable,
  });
  const shadowHtml = selectable
    ? `<style>:host{position:relative}${shared.TEXT_LAYER_CSS}</style>${result.svg}${shared.textLayerMarkup(result.tex)}`
    : result.svg;
  return { key, svg: result.svg, mathml: result.mathml, tex: result.tex, shadowHtml };
}
