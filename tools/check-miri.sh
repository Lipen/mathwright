#!/usr/bin/env bash
# Run selected pure Rust contract tests under Miri.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
cargo +nightly miri test --locked -p mathwright-ir --test ir_contract
cargo +nightly miri test --locked -p mathwright-scene --lib -- \
  --skip postcard_roundtrip_is_bitwise \
  --skip json_roundtrip_preserves_scene
cargo +nightly miri test --locked -p mathwright-ffi --lib
