#!/usr/bin/env bash
# Build one Mathwright WASM profile.
#
#   tools/build-wasm.sh <full|slim> <web|nodejs> <out-dir>
set -euo pipefail

profile="${1:?usage: tools/build-wasm.sh <full|slim> <web|nodejs> <out-dir>}"
target="${2:?usage: tools/build-wasm.sh <full|slim> <web|nodejs> <out-dir>}"
out="${3:?usage: tools/build-wasm.sh <full|slim> <web|nodejs> <out-dir>}"

case "$profile" in
  full)
    profile_args=()
    ;;
  slim)
    profile_args=(--no-default-features)
    ;;
  *)
    echo "build-wasm: unknown profile $profile, expected full or slim" >&2
    exit 2
    ;;
esac

case "$target" in
  web | nodejs) ;;
  *)
    echo "build-wasm: unknown target $target, expected web or nodejs" >&2
    exit 2
    ;;
esac

out_parent="$(dirname "$out")"
mkdir -p "$out_parent"
out_abs="$(cd "$out_parent" && pwd)/$(basename "$out")"
rm -rf "$out_abs"
build_args=(
  crates/mathwright-wasm
  --target "$target"
  --release
  --out-dir "$out_abs"
)
if ((${#profile_args[@]} > 0)); then
  build_args+=(-- "${profile_args[@]}")
fi

CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build "${build_args[@]}"
