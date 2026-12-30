#!/usr/bin/env node
// Validate staged npm package directories before publishing.
//
//   node tools/check-npm-stage.mjs [--core <dir>] [--wasm <dir>] \
//     [--platform <id>=<dir> ...]

import fs from "node:fs";
import path from "node:path";
import { WASM_PACKAGE_FILES } from "./npm-wasm-files.mjs";

const PLATFORMS = {
  "linux-x64-gnu": { os: "linux", cpu: "x64", libc: "glibc" },
  "linux-arm64-gnu": { os: "linux", cpu: "arm64", libc: "glibc" },
  "darwin-x64": { os: "darwin", cpu: "x64" },
  "darwin-arm64": { os: "darwin", cpu: "arm64" },
  "win32-x64-msvc": { os: "win32", cpu: "x64" },
};

function fail(message) {
  console.error(`check-npm-stage: ${message}`);
  process.exit(1);
}

function readJson(file) {
  if (!fs.existsSync(file)) fail(`missing ${file}`);
  return JSON.parse(fs.readFileSync(file, "utf8"));
}

const cargo = fs.readFileSync("Cargo.toml", "utf8");
const versionMatch = cargo.match(/\[workspace\.package\][\s\S]*?\bversion\s*=\s*"([^"]+)"/);
if (!versionMatch) fail("cannot read workspace version from Cargo.toml");
const version = versionMatch[1];

let coreDir;
let wasmDir;
const platformDirs = new Map();
const args = process.argv.slice(2);
for (let i = 0; i < args.length; i += 1) {
  const arg = args[i];
  if (arg === "--core") {
    coreDir = args[++i];
  } else if (arg === "--wasm") {
    wasmDir = args[++i];
  } else if (arg === "--platform") {
    const value = args[++i];
    if (!value || !value.includes("=")) fail("--platform expects <id>=<dir>");
    const index = value.indexOf("=");
    platformDirs.set(value.slice(0, index), value.slice(index + 1));
  } else {
    fail(`unknown argument ${arg}`);
  }
}

if (!coreDir && !wasmDir && platformDirs.size === 0) {
  fail("pass at least one of --core, --wasm or --platform");
}

if (coreDir) {
  const core = readJson(path.join(coreDir, "package.json"));
  if (core.name !== "@mathwright/core" || core.version !== version) {
    fail(`bad staged core package ${core.name}@${core.version}`);
  }
  if (fs.readdirSync(coreDir).some((file) => file.endsWith(".node"))) {
    fail("staged @mathwright/core must not contain native .node files");
  }
  for (const file of ["index.js", "index.d.ts", "binding.cjs", "README.md", "package.json"]) {
    if (!fs.existsSync(path.join(coreDir, file))) fail(`staged core missing ${file}`);
  }
  const optional = core.optionalDependencies ?? {};
  for (const id of Object.keys(PLATFORMS)) {
    if (optional[`@mathwright/core-${id}`] !== version) {
      fail(`staged core optionalDependencies is missing @mathwright/core-${id}@${version}`);
    }
  }
  if (Object.keys(optional).length !== Object.keys(PLATFORMS).length) {
    fail("staged core optionalDependencies has unexpected entries");
  }
}

if (wasmDir) {
  const wasm = readJson(path.join(wasmDir, "package.json"));
  if (wasm.name !== "@mathwright/wasm" || wasm.version !== version) {
    fail(`bad staged wasm package ${wasm.name}@${wasm.version}`);
  }
  const expectedWasm = [
    ...new Set(
      WASM_PACKAGE_FILES.map((file) =>
        file.includes("/") ? file.slice(0, file.indexOf("/")) : file,
      ),
    ),
  ].sort();
  const actualWasm = fs.readdirSync(wasmDir).sort();
  if (JSON.stringify(actualWasm) !== JSON.stringify(expectedWasm)) {
    fail(`staged wasm files ${actualWasm.join(", ")} do not match expected ${expectedWasm.join(", ")}`);
  }
  for (const file of WASM_PACKAGE_FILES) {
    if (!fs.existsSync(path.join(wasmDir, file))) fail(`staged wasm package missing ${file}`);
  }
  const declaredFiles = new Set(wasm.files ?? []);
  for (const file of WASM_PACKAGE_FILES) {
    if (file !== "package.json" && !declaredFiles.has(file)) {
      fail(`staged wasm manifest files is missing ${file}`);
    }
  }
  if (!wasm.exports?.["./element"]) fail("staged wasm package missing ./element export");
  if (!wasm.exports?.["./slim"]) fail("staged wasm package missing ./slim export");
  if (!wasm.exports?.["./ssr"]) fail("staged wasm package missing ./ssr export");
  if (wasm.optionalDependencies) fail("staged @mathwright/wasm must not declare optionalDependencies");
}

for (const [id, dir] of platformDirs) {
  const platform = PLATFORMS[id];
  if (!platform) fail(`unknown platform ${id}`);
  const pkg = readJson(path.join(dir, "package.json"));
  if (pkg.name !== `@mathwright/core-${id}` || pkg.version !== version) {
    fail(`bad staged platform package ${pkg.name}@${pkg.version}`);
  }
  if (pkg.os?.join(",") !== platform.os || pkg.cpu?.join(",") !== platform.cpu) {
    fail(`${pkg.name} has wrong os/cpu`);
  }
  if (platform.libc) {
    if (pkg.libc?.join(",") !== platform.libc) fail(`${pkg.name} has wrong libc`);
  } else if (pkg.libc !== undefined) {
    fail(`${pkg.name} must not declare libc`);
  }
  const files = fs.readdirSync(dir).sort();
  if (JSON.stringify(files) !== JSON.stringify(["index.node", "package.json"])) {
    fail(`${pkg.name} staging contains unexpected files: ${files.join(", ")}`);
  }
}

console.log(
  `check-npm-stage: core=${coreDir ? "yes" : "no"} wasm=${wasmDir ? "yes" : "no"} platforms=${platformDirs.size} version=${version}`,
);
