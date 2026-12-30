// Files included in the published @mathwright/wasm package.

export const WASM_PACKAGE_FILES = [
  "mathwright_wasm.js",
  "mathwright_wasm_bg.wasm",
  "mathwright_wasm.d.ts",
  "mathwright_wasm_bg.wasm.d.ts",
  "README.md",
  "element.js",
  "element.d.ts",
  "element-shared.js",
  "ssr.js",
  "ssr.d.ts",
  "slim/mathwright_wasm.js",
  "slim/mathwright_wasm_bg.wasm",
  "slim/mathwright_wasm.d.ts",
  "slim/mathwright_wasm_bg.wasm.d.ts",
  "fonts/latinmodern-math.otf",
  "fonts/GUST-FONT-LICENSE.txt",
  "LICENSE-APACHE",
  "LICENSE-MIT",
  "package.json",
];

export const WASM_MANIFEST_FILES = WASM_PACKAGE_FILES.filter(
  (file) => file !== "package.json",
);
