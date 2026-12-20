#!/usr/bin/env bash
# Render a sample formula to PDF and validate it with qpdf and pdfinfo when available.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo run --locked -q -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2}' --display --size 32 --pdf target/pdf-smoke.pdf
if command -v qpdf >/dev/null 2>&1; then
  qpdf --check target/pdf-smoke.pdf
else
  echo "qpdf not found, skipped structural check"
fi
if command -v pdfinfo >/dev/null 2>&1; then
  pdfinfo target/pdf-smoke.pdf > target/pdf-smoke.info
  if ! grep -q 'Pages:           1' target/pdf-smoke.info; then
    echo "pdf-smoke: expected exactly one PDF page" >&2
    exit 1
  fi
else
  echo "pdfinfo not found, skipped page count check"
fi
