#!/usr/bin/env bash
# Stage the standalone playground and its assets into a destination directory.
set -euo pipefail

dest="${1:?usage: tools/stage_playground.sh <destination> [wasm-pkg-dir]}"
pkg="${2:-crates/mathwright-wasm/pkg}"

if [[ ! -f "$pkg/mathwright_wasm.js" ]]; then
  echo "stage_playground: missing WASM package at $pkg, run just web-build first" >&2
  exit 1
fi

rm -rf "$dest"
mkdir -p "$dest/pkg" "$dest/fonts"
cp playground/index.html playground/demo.mjs playground/playground.css "$dest/"
cp -R "$pkg/." "$dest/pkg/"
cp crates/mathwright-wasm/element.js crates/mathwright-wasm/element.d.ts crates/mathwright-wasm/element-shared.js \
  crates/mathwright-wasm/ssr.js crates/mathwright-wasm/ssr.d.ts "$dest/pkg/"
mkdir -p "$dest/pkg/fonts"
cp fonts/latinmodern-math.otf fonts/GUST-FONT-LICENSE.txt "$dest/pkg/fonts/"
cp fonts/latinmodern-math.otf fonts/STIXTwoMath-Regular.otf \
  fonts/GUST-FONT-LICENSE.txt fonts/OFL-STIX-Two-Math.txt fonts/PROVENANCE.md \
  "$dest/fonts/"
