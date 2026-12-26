import { cpSync, existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const websiteRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repoRoot = resolve(websiteRoot, "..");
const assetsRoot = join(websiteRoot, "assets");
const publicRoot = join(websiteRoot, "public");
const playgroundRoot = join(publicRoot, "playground");

const wasmSource = join(repoRoot, "crates", "mathwright-wasm", "pkg");
if (!existsSync(join(wasmSource, "mathwright_wasm.js"))) {
  console.error("stage-local: crates/mathwright-wasm/pkg is missing.");
  console.error("stage-local: run `just web-build` (or wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg) first.");
  process.exit(1);
}

rmSync(join(playgroundRoot, "index.html"), { force: true });
mkdirSync(join(playgroundRoot, "pkg"), { recursive: true });
mkdirSync(join(playgroundRoot, "fonts"), { recursive: true });

for (const file of ["demo.mjs", "playground.css"]) {
  cpSync(join(repoRoot, "playground", file), join(playgroundRoot, file));
}
cpSync(wasmSource, join(playgroundRoot, "pkg"), { recursive: true });
for (const file of ["element.js", "element.d.ts", "element-shared.js"]) {
  cpSync(join(repoRoot, "crates", "mathwright-wasm", file), join(playgroundRoot, "pkg", file));
}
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
for (const folder of ["docs", "examples", "readme"]) {
  cpSync(join(assetsRoot, folder), join(assetsTarget, folder), { recursive: true });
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

console.log("stage-local: staged public/playground, public/assets and schema copies");
