#!/usr/bin/env bash
# Enforce the browser WASM regression budgets.
#
#   tools/check-wasm-size.sh <full|slim> <wasm-file>
#
# Budgets are intentional regression limits, not current artifact sizes:
#   full: 3 MiB raw, 1.25 MiB gzip
#   slim: 2.5 MiB raw, 1 MiB gzip
set -euo pipefail

profile="${1:?usage: tools/check-wasm-size.sh <full|slim> <wasm-file>}"
wasm="${2:?usage: tools/check-wasm-size.sh <full|slim> <wasm-file>}"

case "$profile" in
  full)
    raw_max=$((3 * 1024 * 1024))
    gzip_max=$((1280 * 1024))
    ;;
  slim)
    raw_max=$((2560 * 1024))
    gzip_max=$((1024 * 1024))
    ;;
  *)
    echo "check-wasm-size: unknown profile $profile, expected full or slim" >&2
    exit 2
    ;;
esac

if [[ ! -f "$wasm" ]]; then
  echo "check-wasm-size: missing WASM file $wasm" >&2
  exit 2
fi

raw=$(wc -c < "$wasm" | tr -d ' ')
gzip_size=$(gzip -c "$wasm" | wc -c | tr -d ' ')
raw_pct=$(awk -v used="$raw" -v max="$raw_max" 'BEGIN { printf "%.1f", used * 100 / max }')
gzip_pct=$(awk -v used="$gzip_size" -v max="$gzip_max" 'BEGIN { printf "%.1f", used * 100 / max }')

echo "wasm size gate (${profile}): raw=${raw}/${raw_max} (${raw_pct}%) gzip=${gzip_size}/${gzip_max} (${gzip_pct}%)"

if ((raw > raw_max || gzip_size > gzip_max)); then
  echo "wasm size gate failed (${profile}): raw max=${raw_max}, gzip max=${gzip_max}" >&2
  exit 1
fi
