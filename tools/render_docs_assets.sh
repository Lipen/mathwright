#!/usr/bin/env bash
# Regenerate or check the README formula pairs and landing example SVGs under website/assets.
set -euo pipefail

usage() {
  echo "usage: tools/render_docs_assets.sh [--check] [destination]" >&2
  exit 2
}

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

check=0
dest=""
while (($# > 0)); do
  case "$1" in
    --check) check=1 ;;
    -h|--help) usage ;;
    -*) usage ;;
    *)
      [[ -z "$dest" ]] || usage
      dest="$1"
      ;;
  esac
  shift
done
dest="${dest:-website/assets}"

cargo build --locked -q -p mathwright-cli
bin=target/debug/mathwright
manifest=website/assets/formulas.tsv
specimen_manifest=website/assets/specimens.tsv

# The Playground screenshot readme/playground.png is a manual browser capture and is not regenerated here.
render_all() {
  local out="$1"
  local name tex example id format raw source
  mkdir -p "$out/readme" "$out/examples" "$out/specimens"
  while IFS=$'\t' read -r name tex example || [[ -n "$name" ]]; do
    [[ -z "$name" || "$name" == \#* ]] && continue
    if [[ "$name" != "-" ]]; then
      "$bin" render "$tex" --display --size 40 --color '#111827' --svg "$out/readme/$name-light.svg"
      "$bin" render "$tex" --display --size 40 --color '#e6edf3' --svg "$out/readme/$name-dark.svg"
    fi
    if [[ -n "$example" ]]; then
      "$bin" render "$tex" --display --size 28 --color '#e6edf3' --svg "$out/examples/$example.svg"
    fi
  done < "$manifest"
  while IFS=$'\t' read -r id format raw || [[ -n "$id" ]]; do
    [[ -z "$id" || "$id" == \#* ]] && continue
    source="${raw//\\n/$'\n'}"
    mkdir -p "$out/specimens/$format"
    "$bin" render "$source" --format "$format" --display --size 28 --color '#e6edf3' --svg "$out/specimens/$format/$id.svg"
  done < "$specimen_manifest"
  python3 tools/render_readme_hero.py "$bin" "$out"
}

if ((check)); then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  render_all "$tmp"
  stale=()
  while IFS= read -r file; do
    rel="${file#"$tmp"/}"
    if ! cmp -s "$file" "$dest/$rel"; then
      stale+=("$rel")
    fi
  done < <(find "$tmp" -type f -name '*.svg' | sort)
  if ((${#stale[@]} > 0)); then
    printf 'stale docs assets: %s\n' "${stale[*]}" >&2
    echo "run just docs-render-assets to refresh them" >&2
    exit 1
  fi
  echo "docs assets match the current layout"
else
  render_all "$dest"
  echo "rendered README pairs, landing examples and specimen sources into $dest"
fi
