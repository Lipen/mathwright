#!/usr/bin/env bash
# Regenerate or check the README formula pairs and landing example SVGs under docs/assets.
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
dest="${dest:-docs/assets}"

cargo build --locked -q -p mathwright-cli
bin=target/debug/mathwright

# The Playground screenshot readme/playground.png is a manual browser capture and is not regenerated here.
names=(formula quadratic binomial matrix integral limit styles)
texs=(
  '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}'
  '\frac{a+b}{c} = \sqrt{x^2 + y^2}'
  '\binom{n}{k} = \frac{n!}{k!(n-k)!}'
  '\begin{pmatrix} a & b \\ c & d \end{pmatrix}'
  '\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}'
  '\lim_{x \to 0} \frac{\sin x}{x} = 1'
  '\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}'
)

render_all() {
  local out="$1"
  local i name tex landing
  mkdir -p "$out/readme" "$out/examples"
  for i in "${!names[@]}"; do
    name="${names[$i]}"
    tex="${texs[$i]}"
    "$bin" render "$tex" --display --size 40 --color '#111827' --svg "$out/readme/$name-light.svg"
    "$bin" render "$tex" --display --size 40 --color '#e6edf3' --svg "$out/readme/$name-dark.svg"

    case "$name" in
      formula) landing="sum" ;;
      binomial) continue ;;
      *) landing="$name" ;;
    esac
    "$bin" render "$tex" --display --size 28 --color '#e6edf3' --svg "$out/examples/$landing-v2.svg"
  done
}

if ((check)); then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  render_all "$tmp"
  stale=()
  for set in readme examples; do
    for file in "$tmp/$set"/*.svg; do
      rel="$set/$(basename "$file")"
      if ! cmp -s "$file" "$dest/$rel"; then
        stale+=("$rel")
      fi
    done
  done
  if ((${#stale[@]} > 0)); then
    printf 'stale docs assets: %s\n' "${stale[*]}" >&2
    echo "run just docs-render-assets to refresh them" >&2
    exit 1
  fi
  echo "docs assets match the current layout"
else
  render_all "$dest"
  echo "rendered ${#names[@]} README pairs and $((${#names[@]} - 1)) landing examples into $dest"
fi
