#!/bin/sh
# Publish real 0.0.0 bootstrap packages to claim the npm name mathwright and the
# @mathwright scope. This does not change the workspace version or commit 0.0.0.
#
#   justify: npm does not reserve scopes or names without a first package.
#   The 0.0.0 packages carry the real wrappers, are tagged next (never latest),
#   and will be superseded by the 0.1.0 release.
set -eu

usage() {
  echo "usage: npm-claim.sh --yes"
  echo "  publishes @mathwright/core@0.0.0 and mathwright@0.0.0 under dist-tag next"
  echo "  run npm login first and build the Node package with just node-build"
}
usage_err() { usage >&2; exit 2; }
case "${1:-}" in
  -h|--help) usage; exit 0 ;;
  --yes) ;;
  *) usage_err ;;
esac

if [ "$#" -ne 1 ]; then
  usage_err
fi

if ! npm whoami >/dev/null 2>&1; then
  echo "npm-claim: npm is not authenticated; run npm login or refresh ~/.npmrc" >&2
  exit 2
fi

for file in crates/mathwright-node/index.js crates/mathwright-node/index.d.ts \
  crates/mathwright-node/binding.cjs crates/mathwright-node/README.md; do
  if [ ! -f "$file" ]; then
    echo "npm-claim: missing $file; run just node-build first" >&2
    exit 2
  fi
done

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/core" "$tmp/bridge"

node - "$tmp/core" "$tmp/bridge" <<'EOF'
const fs = require('node:fs');
const path = require('node:path');

const [coreDir, bridgeDir] = process.argv.slice(2);
const core = JSON.parse(fs.readFileSync('crates/mathwright-node/package.json', 'utf8'));
core.version = '0.0.0';
delete core.devDependencies;
delete core.scripts;
delete core.optionalDependencies;
for (const file of core.files) {
  fs.copyFileSync(path.join('crates/mathwright-node', file), path.join(coreDir, file));
}
fs.writeFileSync(path.join(coreDir, 'package.json'), JSON.stringify(core, null, 2) + '\n');

const bridge = JSON.parse(fs.readFileSync('packaging/npm-bridge/package.json', 'utf8'));
bridge.version = '0.0.0';
bridge.dependencies = { '@mathwright/core': '0.0.0' };
for (const file of bridge.files) {
  fs.copyFileSync(path.join('packaging/npm-bridge', file), path.join(bridgeDir, file));
}
fs.writeFileSync(path.join(bridgeDir, 'package.json'), JSON.stringify(bridge, null, 2) + '\n');
EOF

NPM_PROVENANCE=0 NPM_TAG=next sh tools/npm-publish.sh "$tmp/core" "$tmp/bridge"
echo "npm-claim: @mathwright/core@0.0.0 and mathwright@0.0.0 are claimed under next"
