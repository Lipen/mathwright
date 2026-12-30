#!/usr/bin/env node
// Stage the published npm packages without changing the workspace version.
//
//   node tools/stage-npm.mjs core <dest> [--release]
//   node tools/stage-npm.mjs platform <platform-id> <node-file> <dest>
//   node tools/stage-npm.mjs wasm <wasm-pkg-dir> <wasm-slim-pkg-dir> <dest>
//
// Core staging copies only the files from package.json files. Release staging
// injects the five optionalDependencies with the exact workspace version.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { WASM_PACKAGE_FILES } from "./npm-wasm-files.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const PLATFORMS = {
  "linux-x64-gnu": {
    rustTarget: "x86_64-unknown-linux-gnu",
    os: "linux",
    cpu: "x64",
    libc: "glibc",
  },
  "linux-arm64-gnu": {
    rustTarget: "aarch64-unknown-linux-gnu",
    os: "linux",
    cpu: "arm64",
    libc: "glibc",
  },
  "darwin-x64": {
    rustTarget: "x86_64-apple-darwin",
    os: "darwin",
    cpu: "x64",
  },
  "darwin-arm64": {
    rustTarget: "aarch64-apple-darwin",
    os: "darwin",
    cpu: "arm64",
  },
  "win32-x64-msvc": {
    rustTarget: "x86_64-pc-windows-msvc",
    os: "win32",
    cpu: "x64",
  },
};

const PLATFORM_IDS = Object.keys(PLATFORMS);

function wasmSourceFile(file, pkgDir, slimPkgDir) {
  if (file === "README.md") {
    return path.join(root, "crates", "mathwright-wasm", "README.md");
  }
  if (file === "LICENSE-APACHE" || file === "LICENSE-MIT") {
    return path.join(root, file);
  }
  if (["element.js", "element.d.ts", "element-shared.js", "ssr.js", "ssr.d.ts"].includes(file)) {
    return path.join(root, "crates", "mathwright-wasm", file);
  }
  if (file.startsWith("fonts/")) {
    return path.join(root, file);
  }
  if (file.startsWith("slim/")) {
    return path.join(slimPkgDir, file.slice("slim/".length));
  }
  return path.join(pkgDir, file);
}

function usage() {
  console.error("usage: stage-npm.mjs core <dest> [--release]");
  console.error("       stage-npm.mjs platform <platform-id> <node-file> <dest>");
  console.error("       stage-npm.mjs wasm <wasm-pkg-dir> <wasm-slim-pkg-dir> <dest>");
  process.exit(2);
}

function readJson(file) {
  return JSON.parse(fs.readFileSync(file, "utf8"));
}

function writeJson(file, value) {
  fs.writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`);
}

function workspaceVersion() {
  const cargo = fs.readFileSync(path.join(root, "Cargo.toml"), "utf8");
  const match = cargo.match(/\[workspace\.package\][\s\S]*?\bversion\s*=\s*"([^"]+)"/);
  if (!match) {
    throw new Error("cannot read [workspace.package] version from Cargo.toml");
  }
  return match[1];
}

function resetDirectory(dest) {
  fs.rmSync(dest, { recursive: true, force: true });
  fs.mkdirSync(dest, { recursive: true });
}

function copyFile(source, dest) {
  fs.mkdirSync(path.dirname(dest), { recursive: true });
  fs.copyFileSync(source, dest);
}

const SITE_ASSET_BASE = "https://lipen.github.io/mathwright/assets/";

function rewriteReadmeAssets(text) {
  return text.replace(/(?:\.\.\/)*website\/assets\/([^"')\s,]+)/g, `${SITE_ASSET_BASE}$1`);
}

function copyReadme(source, dest) {
  fs.mkdirSync(path.dirname(dest), { recursive: true });
  const text = fs.readFileSync(source, "utf8");
  fs.writeFileSync(dest, rewriteReadmeAssets(text));
}

function stageCore(args) {
  if (args.length < 1 || args.length > 2) {
    usage();
  }
  const release = args.includes("--release");
  const positional = args.filter((arg) => arg !== "--release");
  if (positional.length !== 1) {
    usage();
  }
  const dest = path.resolve(positional[0]);
  const sourceDir = path.join(root, "crates", "mathwright-node");
  const manifest = readJson(path.join(sourceDir, "package.json"));
  const version = workspaceVersion();
  if (manifest.name !== "@mathwright/core" || manifest.version !== version) {
    throw new Error(
      `@mathwright/core manifest is ${manifest.name}@${manifest.version}, expected @mathwright/core@${version}`,
    );
  }
  if (manifest.optionalDependencies && Object.keys(manifest.optionalDependencies).length > 0) {
    throw new Error("@mathwright/core dev manifest must not declare optionalDependencies");
  }
  resetDirectory(dest);
  for (const file of manifest.files) {
    const source = path.join(sourceDir, file);
    if (!fs.existsSync(source)) {
      throw new Error(`@mathwright/core is missing required file ${file}`);
    }
    if (file === "README.md") {
      copyReadme(source, path.join(dest, file));
    } else {
      copyFile(source, path.join(dest, file));
    }
  }
  const staged = { ...manifest };
  if (release) {
    staged.optionalDependencies = Object.fromEntries(
      PLATFORM_IDS.map((id) => [`@mathwright/core-${id}`, version]),
    );
  }
  writeJson(path.join(dest, "package.json"), staged);
  console.log(`staged @mathwright/core@${version} -> ${dest}${release ? " (release)" : ""}`);
}

function stagePlatform(args) {
  if (args.length !== 3) {
    usage();
  }
  const [id, nodeFile, destArg] = args;
  const platform = PLATFORMS[id];
  if (!platform) {
    throw new Error(`unsupported platform ${id}; expected one of ${PLATFORM_IDS.join(", ")}`);
  }
  const source = path.resolve(nodeFile);
  if (!fs.existsSync(source)) {
    throw new Error(`native addon not found: ${source}`);
  }
  const dest = path.resolve(destArg);
  resetDirectory(dest);
  copyFile(source, path.join(dest, "index.node"));
  const version = workspaceVersion();
  const manifest = {
    name: `@mathwright/core-${id}`,
    version,
    description: `Prebuilt Mathwright native addon for ${id}`,
    license: "MIT OR Apache-2.0",
    homepage: "https://lipen.github.io/mathwright/",
    repository: {
      type: "git",
      url: "https://github.com/Lipen/mathwright.git",
      directory: "crates/mathwright-node",
    },
    os: [platform.os],
    cpu: [platform.cpu],
    main: "index.node",
    files: ["index.node"],
    publishConfig: { access: "public" },
  };
  if (platform.libc) {
    manifest.libc = [platform.libc];
  }
  writeJson(path.join(dest, "package.json"), manifest);
  console.log(`staged ${manifest.name}@${version} -> ${dest}`);
}

function stageWasm(args) {
  if (args.length !== 3) {
    usage();
  }
  const [pkgDirArg, slimPkgDirArg, destArg] = args;
  const pkgDir = path.resolve(pkgDirArg);
  const slimPkgDir = path.resolve(slimPkgDirArg);
  const dest = path.resolve(destArg);
  for (const file of WASM_PACKAGE_FILES) {
    const source = wasmSourceFile(file, pkgDir, slimPkgDir);
    if (!fs.existsSync(source)) {
      throw new Error(`@mathwright/wasm is missing required file ${file} from ${path.dirname(source)}`);
    }
  }
  resetDirectory(dest);
  for (const file of WASM_PACKAGE_FILES) {
    if (file === "package.json") continue;
    const source = wasmSourceFile(file, pkgDir, slimPkgDir);
    if (file === "README.md") {
      copyReadme(source, path.join(dest, file));
    } else {
      copyFile(source, path.join(dest, file));
    }
  }
  const version = workspaceVersion();
  const manifest = {
    name: "@mathwright/wasm",
    version,
    type: "module",
    description: "Deterministic math layout and interchange runtime for the browser",
    keywords: [
      "math",
      "latex",
      "tex",
      "mathml",
      "typst",
      "typesetting",
      "wasm",
      "web-component",
    ],
    license: "MIT OR Apache-2.0",
    homepage: "https://lipen.github.io/mathwright/",
    repository: {
      type: "git",
      url: "https://github.com/Lipen/mathwright.git",
      directory: "crates/mathwright-wasm",
    },
    files: WASM_PACKAGE_FILES.filter((file) => file !== "package.json"),
    main: "mathwright_wasm.js",
    types: "mathwright_wasm.d.ts",
    exports: {
      ".": {
        types: "./mathwright_wasm.d.ts",
        import: "./mathwright_wasm.js",
      },
      "./slim": {
        types: "./slim/mathwright_wasm.d.ts",
        import: "./slim/mathwright_wasm.js",
      },
      "./element": {
        types: "./element.d.ts",
        import: "./element.js",
      },
      "./ssr": {
        types: "./ssr.d.ts",
        import: "./ssr.js",
      },
    },
    sideEffects: ["./snippets/*", "./element.js"],
    publishConfig: { access: "public" },
  };
  writeJson(path.join(dest, "package.json"), manifest);
  console.log(`staged @mathwright/wasm@${version} -> ${dest}`);
}

const [command, ...args] = process.argv.slice(2);
try {
  switch (command) {
    case "core":
      stageCore(args);
      break;
    case "platform":
      stagePlatform(args);
      break;
    case "wasm":
      stageWasm(args);
      break;
    default:
      usage();
  }
} catch (error) {
  console.error(`stage-npm: ${error instanceof Error ? error.message : String(error)}`);
  process.exit(1);
}
