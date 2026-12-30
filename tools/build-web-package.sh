#!/usr/bin/env bash
# Build the staged browser packages used by local checks and CI.
#
#   tools/build-web-package.sh [out-dir]
#
# out-dir receives the full web package at its root and the slim engine
# under slim/. Both profiles are checked against their size budgets.
set -euo pipefail

out="${1:-crates/mathwright-wasm/pkg}"
slim_out="$(dirname "$out")/pkg-slim"

tools/build-wasm.sh full web "$out"
tools/build-wasm.sh slim web "$slim_out"

mkdir -p "$out/slim"
for file in \
  mathwright_wasm.js \
  mathwright_wasm_bg.wasm \
  mathwright_wasm.d.ts \
  mathwright_wasm_bg.wasm.d.ts; do
  cp "$slim_out/$file" "$out/slim/$file"
done
rm -rf "$slim_out"

cp crates/mathwright-wasm/element.js \
  crates/mathwright-wasm/element.d.ts \
  crates/mathwright-wasm/element-shared.js \
  crates/mathwright-wasm/ssr.js \
  crates/mathwright-wasm/ssr.d.ts \
  "$out/"
mkdir -p "$out/fonts"
cp fonts/latinmodern-math.otf fonts/GUST-FONT-LICENSE.txt "$out/fonts/"

tools/check-wasm-size.sh full "$out/mathwright_wasm_bg.wasm"
tools/check-wasm-size.sh slim "$out/slim/mathwright_wasm_bg.wasm"
