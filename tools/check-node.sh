#!/usr/bin/env bash
# Build the Node addon and run all npm checks.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

(cd crates/mathwright-node && npm ci --no-audit --no-fund && npm run build)
node tools/check-node-dts.mjs
node crates/mathwright-node/test/smoke.cjs crates/mathwright-node/mathwright.linux-x64-gnu.node fonts/latinmodern-math.otf
sh tools/check-bridge-surface.sh
node tools/check-npm.mjs
node tools/stage-npm.mjs core target/npm/core --release
node tools/stage-npm.mjs platform linux-x64-gnu crates/mathwright-node/mathwright.linux-x64-gnu.node target/npm/linux-x64-gnu
node tools/check-npm-stage.mjs --core target/npm/core --platform linux-x64-gnu=target/npm/linux-x64-gnu
node tools/check-npm-pack.mjs crates/mathwright-node index.js,index.d.ts,binding.cjs,README.md,package.json
node tools/check-npm-pack.mjs target/npm/core index.js,index.d.ts,binding.cjs,README.md,package.json
node tools/check-npm-pack.mjs target/npm/linux-x64-gnu index.node,package.json
node tools/check-npm-pack.mjs packaging/npm-bridge index.js,index.d.ts,README.md,package.json
node --check crates/mathwright-node/index.js
