#!/usr/bin/env bash
# Stage internal feature micro-demos, the WASM package and fonts into a local directory.
set -euo pipefail

dest="${1:-target/dev-demos}"
pkg="${2:-crates/mathwright-wasm/pkg}"

if [[ ! -f "$pkg/mathwright_wasm.js" ]]; then
  echo "stage_dev_demos: missing WASM package at $pkg, run just web-build first" >&2
  exit 1
fi
if [[ ! -f crates/mathwright-wasm/element.js ]]; then
  echo "stage_dev_demos: missing crates/mathwright-wasm/element.js" >&2
  exit 1
fi

rm -rf "$dest"
mkdir -p "$dest/pkg/fonts" "$dest/fonts"

cp -R dev-demos/. "$dest/"
cp -R "$pkg/." "$dest/pkg/"
cp crates/mathwright-wasm/element.js crates/mathwright-wasm/element.d.ts crates/mathwright-wasm/element-shared.js "$dest/pkg/"
cp fonts/latinmodern-math.otf fonts/GUST-FONT-LICENSE.txt "$dest/pkg/fonts/"
cp fonts/latinmodern-math.otf fonts/STIXTwoMath-Regular.otf fonts/GUST-FONT-LICENSE.txt \
  fonts/OFL-STIX-Two-Math.txt fonts/PROVENANCE.md "$dest/fonts/"

echo "staged internal dev demos in $dest"
