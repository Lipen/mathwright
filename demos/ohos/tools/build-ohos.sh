#!/usr/bin/env bash
# Builds the Mathwright N-API library for arm64 and x86_64 OpenHarmony,
# stages the HAR package, and optionally assembles the demo HAP.
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.." && pwd)"
DEMO="$ROOT/demos/ohos"
DIST="$ROOT/dist"
HAR_STAGE="$DIST/har/package"
HAR_FILE="$DIST/mathwright-ohos.har"

find_sdk_native() {
  if [ -n "${OHOS_SDK_NATIVE:-}" ] && [ -d "$OHOS_SDK_NATIVE" ]; then
    printf '%s\n' "$OHOS_SDK_NATIVE"
    return 0
  fi
  local root=""
  if [ -n "${OHOS_SDK_HOME:-}" ] && [ -d "$OHOS_SDK_HOME" ]; then
    root="$OHOS_SDK_HOME"
  elif [ -n "${DEVECO_SDK_HOME:-}" ] && [ -d "$DEVECO_SDK_HOME" ]; then
    root="$DEVECO_SDK_HOME"
  elif [ -n "${OHOS_SDK_ROOT:-}" ] && [ -d "$OHOS_SDK_ROOT" ]; then
    root="$OHOS_SDK_ROOT"
  elif [ -d "$HOME/OpenHarmony/sdk" ]; then
    root="$HOME/OpenHarmony/sdk"
  elif [ -d "$HOME/ohos-sdk" ]; then
    root="$HOME/ohos-sdk"
  elif [ -d "${XDG_CACHE_HOME:-$HOME/.cache}/cargo-ohos/ohos-sdk" ]; then
    root="${XDG_CACHE_HOME:-$HOME/.cache}/cargo-ohos/ohos-sdk"
  fi
  if [ -z "$root" ]; then
    return 1
  fi
  if [ -d "$root/native" ]; then
    printf '%s\n' "$root/native"
    return 0
  fi
  local newest=""
  while IFS= read -r candidate; do
    newest="$candidate"
  done < <(find "$root" -maxdepth 1 -mindepth 1 -type d | sort -V)
  if [ -n "$newest" ] && [ -d "$newest/native" ]; then
    printf '%s\n' "$newest/native"
    return 0
  fi
  return 1
}

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo is required" >&2
  exit 2
fi
if ! cargo ohos --help >/dev/null 2>&1; then
  echo "cargo-ohos is required: cargo install cargo-ohos --locked" >&2
  exit 2
fi
SDK_NATIVE="$(find_sdk_native || true)"
if [ -z "$SDK_NATIVE" ]; then
  echo "OpenHarmony SDK not found; set OHOS_SDK_HOME to the SDK root or run cargo ohos init sdk --api 20" >&2
  exit 2
fi
export OHOS_SDK_NATIVE="$SDK_NATIVE"

cd "$ROOT"
cargo ohos build --release -p mathwright-ohos --target aarch64-unknown-linux-ohos
cargo ohos build --release -p mathwright-ohos --target x86_64-unknown-linux-ohos

rm -rf "$HAR_STAGE"
mkdir -p "$HAR_STAGE/libs/arm64-v8a" "$HAR_STAGE/libs/x86_64"
cp "$ROOT/ohos/oh-package.json5" "$HAR_STAGE/oh-package.json5"
cp "$ROOT/ohos/index.ets" "$HAR_STAGE/index.ets"
cp "$ROOT/ohos/index.d.ts" "$HAR_STAGE/libs/index.d.ts"
cp "$ROOT/target/aarch64-unknown-linux-ohos/release/libmathwright_ohos.so" \
  "$HAR_STAGE/libs/arm64-v8a/libmathwright_ohos.so"
cp "$ROOT/target/x86_64-unknown-linux-ohos/release/libmathwright_ohos.so" \
  "$HAR_STAGE/libs/x86_64/libmathwright_ohos.so"

mkdir -p "$DIST" "$DEMO/libs" "$DEMO/entry/src/main/resources/rawfile/fonts"
rm -f "$HAR_FILE"
(cd "$DIST/har" && zip -qr "$HAR_FILE" package)
cp "$HAR_FILE" "$DEMO/libs/mathwright-ohos.har"
cp "$ROOT/fonts/latinmodern-math.otf" "$DEMO/entry/src/main/resources/rawfile/fonts/latinmodern-math.otf"

echo "built $HAR_FILE"
echo "copied HAR and font into $DEMO"

if command -v hvigorw >/dev/null 2>&1 && command -v ohpm >/dev/null 2>&1; then
  (cd "$DEMO" && ohpm install --all)
  (cd "$DEMO" && hvigorw --mode module -p module=entry@default -p product=default assembleHap --no-daemon)
else
  echo "hvigorw or ohpm not found, skipping demo HAP assembly"
fi
