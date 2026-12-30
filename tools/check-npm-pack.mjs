#!/usr/bin/env node
// Check that `npm pack --dry-run` includes exactly the expected files.
//
//   node tools/check-npm-pack.mjs <package-dir> <comma-separated-expected-files>
//   node tools/check-npm-pack.mjs --wasm <package-dir>

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { WASM_PACKAGE_FILES } from "./npm-wasm-files.mjs";

const args = process.argv.slice(2);
let dirArg;
let expected;
if (args[0] === "--wasm") {
  if (args.length !== 2) {
    console.error("usage: check-npm-pack.mjs --wasm <package-dir>");
    process.exit(2);
  }
  dirArg = args[1];
  expected = [...WASM_PACKAGE_FILES].sort();
} else {
  const [packageDirArg, expectedArg] = args;
  if (!packageDirArg || !expectedArg) {
    console.error("usage: check-npm-pack.mjs <package-dir> <comma-separated-files>");
    process.exit(2);
  }
  dirArg = packageDirArg;
  expected = expectedArg.split(",").filter(Boolean).sort();
}
const dir = path.resolve(dirArg);
if (!fs.existsSync(path.join(dir, "package.json"))) {
  console.error(`check-npm-pack: no package.json in ${dir}`);
  process.exit(1);
}
const raw = execFileSync("npm", ["pack", "--dry-run", "--json"], {
  cwd: dir,
  encoding: "utf8",
  stdio: ["ignore", "pipe", "pipe"],
});
const parsed = JSON.parse(raw);
const entries = Array.isArray(parsed) ? parsed : Object.values(parsed);
const pack = entries[0];
const actual = (pack.files ?? []).map((file) => file.path).sort();
if (JSON.stringify(actual) !== JSON.stringify(expected)) {
  console.error(`check-npm-pack: ${dir} contains ${actual.join(", ")}`);
  console.error(`check-npm-pack: expected ${expected.join(", ")}`);
  process.exit(1);
}
console.log(`check-npm-pack: ${pack.name}@${pack.version} contains ${actual.length} expected files`);
