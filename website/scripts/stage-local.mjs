import { cpSync, existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const websiteRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repoRoot = resolve(websiteRoot, "..");
const assetsRoot = join(websiteRoot, "assets");
const publicRoot = join(websiteRoot, "public");
const playgroundRoot = join(publicRoot, "playground");

const wasmSource = join(repoRoot, "crates", "mathwright-wasm", "pkg");
if (!existsSync(join(wasmSource, "mathwright_wasm.js")) || !existsSync(join(wasmSource, "slim", "mathwright_wasm.js"))) {
  console.error("stage-local: crates/mathwright-wasm/pkg is missing.");
  console.error("stage-local: run `just web-build` first.");
  process.exit(1);
}

rmSync(join(playgroundRoot, "index.html"), { force: true });
mkdirSync(join(playgroundRoot, "pkg"), { recursive: true });
mkdirSync(join(playgroundRoot, "fonts"), { recursive: true });

for (const file of ["demo.mjs", "playground.css"]) {
  cpSync(join(repoRoot, "playground", file), join(playgroundRoot, file));
}
cpSync(wasmSource, join(playgroundRoot, "pkg"), { recursive: true });
for (const file of [
  "element.js",
  "element.d.ts",
  "element-shared.js",
  "ssr.js",
  "ssr.d.ts",
]) {
  cpSync(join(repoRoot, "crates", "mathwright-wasm", file), join(playgroundRoot, "pkg", file));
}

const generatedRoot = join(websiteRoot, ".generated", "mathwright-wasm");
rmSync(generatedRoot, { recursive: true, force: true });
mkdirSync(join(generatedRoot, "fonts"), { recursive: true });
for (const file of ["mathwright_wasm.js", "mathwright_wasm_bg.wasm"]) {
  cpSync(join(wasmSource, file), join(generatedRoot, file));
}
cpSync(join(wasmSource, "slim"), join(generatedRoot, "slim"), { recursive: true });
for (const file of ["element-shared.js", "ssr.js", "ssr.d.ts"]) {
  cpSync(join(repoRoot, "crates", "mathwright-wasm", file), join(generatedRoot, file));
}
cpSync(join(repoRoot, "fonts", "latinmodern-math.otf"), join(generatedRoot, "fonts", "latinmodern-math.otf"));
mkdirSync(join(playgroundRoot, "pkg", "fonts"), { recursive: true });
for (const file of ["latinmodern-math.otf", "GUST-FONT-LICENSE.txt"]) {
  cpSync(join(repoRoot, "fonts", file), join(playgroundRoot, "pkg", "fonts", file));
}
for (const font of ["latinmodern-math.otf", "STIXTwoMath-Regular.otf"]) {
  cpSync(join(repoRoot, "fonts", font), join(playgroundRoot, "fonts", font));
}

const assetsTarget = join(publicRoot, "assets");
rmSync(assetsTarget, { recursive: true, force: true });
mkdirSync(assetsTarget, { recursive: true });
for (const folder of ["docs", "examples", "fonts", "readme"]) {
  cpSync(join(assetsRoot, folder), join(assetsTarget, folder), { recursive: true });
}
for (const file of [
  "latinmodern-math.otf",
  "STIXTwoMath-Regular.otf",
  "GUST-FONT-LICENSE.txt",
  "OFL-STIX-Two-Math.txt",
]) {
  cpSync(join(repoRoot, "fonts", file), join(assetsTarget, "fonts", file));
}

const schemasSource = join(websiteRoot, "assets", "schemas");
for (const schemasTarget of [
  join(publicRoot, "docs", "reference", "schemas"),
  join(publicRoot, "reference", "schemas"),
]) {
  rmSync(schemasTarget, { recursive: true, force: true });
  mkdirSync(schemasTarget, { recursive: true });
  for (const file of readdirSync(schemasSource)) {
    if (file.endsWith(".json")) {
      cpSync(join(schemasSource, file), join(schemasTarget, file));
    }
  }
}

console.log("stage-local: staged public/playground, .generated/mathwright-wasm, public/assets and schema copies");
