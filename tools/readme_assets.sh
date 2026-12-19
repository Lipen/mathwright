#!/usr/bin/env bash
# Regenerate the light and dark formula renders used by the READMEs.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo build --locked -q -p mathwright-cli
bin=target/debug/mathwright
out="${1:-docs/assets/readme}"

# The Playground screenshot docs/assets/readme/playground.png is a manual browser capture and is not regenerated here.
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

mkdir -p "$out"
for i in "${!names[@]}"; do
  name="${names[$i]}"
  tex="${texs[$i]}"
  "$bin" render "$tex" --display --size 40 --color '#111827' --svg "$out/$name-light.svg"
  "$bin" render "$tex" --display --size 40 --color '#e6edf3' --svg "$out/$name-dark.svg"
done

echo "rendered ${#names[@]} README formula pairs into $out"
