#!/usr/bin/env node
// Verify the checked-in npm manifests, exact dependency pins and lockfile
// against the workspace version without installing dependencies.

import fs from "node:fs";

function fail(message) {
  console.error(`check-npm: ${message}`);
  process.exit(1);
}

const cargo = fs.readFileSync("Cargo.toml", "utf8");
const match = cargo.match(/\[workspace\.package\][\s\S]*?\bversion\s*=\s*"([^"]+)"/);
if (!match) fail("cannot read workspace version from Cargo.toml");
const version = match[1];

const corePath = "crates/mathwright-node/package.json";
const bridgePath = "packaging/npm-bridge/package.json";
const lockPath = "crates/mathwright-node/package-lock.json";
const core = JSON.parse(fs.readFileSync(corePath, "utf8"));
const bridge = JSON.parse(fs.readFileSync(bridgePath, "utf8"));
const lock = JSON.parse(fs.readFileSync(lockPath, "utf8"));

if (core.name !== "@mathwright/core") fail(`core name is ${core.name}`);
if (core.version !== version) fail(`core version ${core.version} != workspace ${version}`);
if (core.publishConfig?.access !== "public") fail("core publishConfig.access must be public");
if (core.optionalDependencies && Object.keys(core.optionalDependencies).length > 0) {
  fail("core dev manifest must not declare optionalDependencies");
}
if (core.napi?.binaryName !== "mathwright") fail("core napi.binaryName must be mathwright");
const targets = core.napi?.targets ?? [];
const expectedTargets = [
  "x86_64-unknown-linux-gnu",
  "aarch64-unknown-linux-gnu",
  "x86_64-apple-darwin",
  "aarch64-apple-darwin",
  "x86_64-pc-windows-msvc",
];
for (const target of expectedTargets) {
  if (!targets.includes(target)) fail(`core napi.targets is missing ${target}`);
}
for (const file of ["index.js", "index.d.ts", "binding.cjs", "README.md"]) {
  if (!core.files?.includes(file)) fail(`core files is missing ${file}`);
}

if (bridge.name !== "mathwright") fail(`bridge name is ${bridge.name}`);
if (bridge.version !== version) fail(`bridge version ${bridge.version} != workspace ${version}`);
if (bridge.publishConfig?.access !== "public") fail("bridge publishConfig.access must be public");
if (bridge.dependencies?.["@mathwright/core"] !== version) {
  fail("bridge must depend on the exact @mathwright/core version");
}
if (bridge.optionalDependencies) fail("bridge must not declare optionalDependencies");
if (Object.keys(bridge.dependencies).length !== 1) fail("bridge must depend only on @mathwright/core");

if (lock.name !== "@mathwright/core" || lock.version !== version) {
  fail("package-lock.json root name/version drifted from @mathwright/core");
}
const rootLock = lock.packages?.[""] ?? {};
if (rootLock.version !== version) fail("package-lock.json packages[''].version drifted");
if (rootLock.devDependencies?.["@napi-rs/cli"] !== core.devDependencies?.["@napi-rs/cli"]) {
  fail("package-lock.json @napi-rs/cli pin drifted from package.json");
}
const cliPin = core.devDependencies?.["@napi-rs/cli"];
if (!/^\d+\.\d+\.\d+$/.test(cliPin ?? "")) {
  fail("@napi-rs/cli must be pinned to an exact version");
}

console.log(`check-npm: @mathwright/core and mathwright agree on ${version}`);
