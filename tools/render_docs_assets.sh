#!/usr/bin/env bash
# Regenerate the README formula pairs and landing example SVGs under docs/assets.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo build --locked -q -p mathwright-cli
bin=target/debug/mathwright
out="${1:-docs/assets}"
readme_out="$out/readme"
examples_out="$out/examples"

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

mkdir -p "$readme_out" "$examples_out"
for i in "${!names[@]}"; do
  name="${names[$i]}"
  tex="${texs[$i]}"
  "$bin" render "$tex" --display --size 40 --color '#111827' --svg "$readme_out/$name-light.svg"
  "$bin" render "$tex" --display --size 40 --color '#e6edf3' --svg "$readme_out/$name-dark.svg"

  case "$name" in
    formula) landing="sum" ;;
    binomial) continue ;;
    *) landing="$name" ;;
  esac
  "$bin" render "$tex" --display --size 28 --color '#e6edf3' --svg "$examples_out/$landing-v2.svg"
done

echo "rendered ${#names[@]} README pairs into $readme_out and 6 landing examples into $examples_out"
