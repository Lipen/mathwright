#!/usr/bin/env node
// Check that `npm pack --dry-run` includes exactly the expected files.
//
//   node tools/check-npm-pack.mjs <package-dir> <comma-separated-expected-files>

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const [dirArg, expectedArg] = process.argv.slice(2);
if (!dirArg || !expectedArg) {
  console.error("usage: check-npm-pack.mjs <package-dir> <comma-separated-files>");
  process.exit(2);
}
const dir = path.resolve(dirArg);
const expected = expectedArg.split(",").filter(Boolean).sort();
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
