#!/usr/bin/env bash
# Build a reproducible MathwrightFFI.xcframework for macOS and iOS slices.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APPLE_DIR="$ROOT/apple"
ARTIFACTS_DIR="$APPLE_DIR/Artifacts"
OUTPUT="$ARTIFACTS_DIR/MathwrightFFI.xcframework"
HEADERS_DIR="$ARTIFACTS_DIR/headers"
STAGING_DIR="$ARTIFACTS_DIR/staging"
PROFILE="${MATHWRIGHT_APPLE_PROFILE:-release}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "build-xcframework.sh must run on macOS with Xcode installed" >&2
  exit 1
fi
for tool in cargo rustup lipo xcodebuild; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "required tool not found: $tool" >&2
    exit 1
  fi
done

if [[ "$PROFILE" != "release" && "$PROFILE" != "debug" ]]; then
  echo "MATHWRIGHT_APPLE_PROFILE must be release or debug, got $PROFILE" >&2
  exit 1
fi

VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1)"
if [[ -z "$VERSION" ]]; then
  echo "failed to read the workspace version from Cargo.toml" >&2
  exit 1
fi

TARGETS=(
  "aarch64-apple-darwin"
  "x86_64-apple-darwin"
  "aarch64-apple-ios"
  "aarch64-apple-ios-sim"
  "x86_64-apple-ios"
)
INSTALLED="$(rustup target list --installed)"
MISSING=()
for target in "${TARGETS[@]}"; do
  if ! grep -qx "$target" <<<"$INSTALLED"; then
    MISSING+=("$target")
  fi
done
if [[ ${#MISSING[@]} -gt 0 ]]; then
  echo "missing Rust targets. Run:" >&2
  echo "  rustup target add ${MISSING[*]}" >&2
  exit 1
fi

if ! cmp -s "$ROOT/include/mathwright.h" "$ROOT/crates/mathwright-ffi/include/mathwright.h"; then
  echo "header mismatch: include/mathwright.h and crates/mathwright-ffi/include/mathwright.h differ" >&2
  exit 1
fi
if [[ ! -f "$APPLE_DIR/Support/module.modulemap" ]]; then
  echo "missing Swift module map at apple/Support/module.modulemap" >&2
  exit 1
fi

export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-12.0}"
export IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-15.0}"

rm -rf "$STAGING_DIR" "$HEADERS_DIR" "$OUTPUT"
mkdir -p "$HEADERS_DIR" "$STAGING_DIR/macos" "$STAGING_DIR/ios" "$STAGING_DIR/ios-simulator"
cp "$ROOT/include/mathwright.h" "$HEADERS_DIR/mathwright.h"
cp "$APPLE_DIR/Support/module.modulemap" "$HEADERS_DIR/module.modulemap"

for target in "${TARGETS[@]}"; do
  echo "building mathwright-ffi for $target ($PROFILE)"
  if [[ "$PROFILE" == "release" ]]; then
    (cd "$ROOT" && cargo build --locked --release -p mathwright-ffi --target "$target")
  else
    (cd "$ROOT" && cargo build --locked -p mathwright-ffi --target "$target")
  fi
done

MACOS_ARM64="$ROOT/target/aarch64-apple-darwin/$PROFILE/libmathwright_ffi.a"
MACOS_X86_64="$ROOT/target/x86_64-apple-darwin/$PROFILE/libmathwright_ffi.a"
IOS_DEVICE="$ROOT/target/aarch64-apple-ios/$PROFILE/libmathwright_ffi.a"
IOS_SIM_ARM64="$ROOT/target/aarch64-apple-ios-sim/$PROFILE/libmathwright_ffi.a"
IOS_SIM_X86_64="$ROOT/target/x86_64-apple-ios/$PROFILE/libmathwright_ffi.a"

for archive in "$MACOS_ARM64" "$MACOS_X86_64" "$IOS_DEVICE" "$IOS_SIM_ARM64" "$IOS_SIM_X86_64"; do
  if [[ ! -f "$archive" ]]; then
    echo "missing static library: $archive" >&2
    exit 1
  fi
done

lipo -create "$MACOS_ARM64" "$MACOS_X86_64" -output "$STAGING_DIR/macos/libmathwright_ffi.a"
cp "$IOS_DEVICE" "$STAGING_DIR/ios/libmathwright_ffi.a"
lipo -create "$IOS_SIM_ARM64" "$IOS_SIM_X86_64" -output "$STAGING_DIR/ios-simulator/libmathwright_ffi.a"

xcodebuild -create-xcframework \
  -library "$STAGING_DIR/macos/libmathwright_ffi.a" -headers "$HEADERS_DIR" \
  -library "$STAGING_DIR/ios/libmathwright_ffi.a" -headers "$HEADERS_DIR" \
  -library "$STAGING_DIR/ios-simulator/libmathwright_ffi.a" -headers "$HEADERS_DIR" \
  -output "$OUTPUT"

if [[ ! -f "$OUTPUT/Info.plist" ]]; then
  echo "XCFramework creation did not produce Info.plist at $OUTPUT" >&2
  exit 1
fi

verify_slice() {
  local slice_dir="$1"
  local expected="$2"
  local library="$OUTPUT/$slice_dir/libmathwright_ffi.a"
  if [[ ! -f "$library" ]]; then
    echo "missing XCFramework slice library: $library" >&2
    exit 1
  fi
  if [[ ! -f "$OUTPUT/$slice_dir/Headers/mathwright.h" ]]; then
    echo "missing XCFramework slice header: $OUTPUT/$slice_dir/Headers/mathwright.h" >&2
    exit 1
  fi
  local info
  info="$(lipo -info "$library")"
  for arch in $expected; do
    if [[ "$info" != *"$arch"* ]]; then
      echo "slice $slice_dir is missing architecture $arch: $info" >&2
      exit 1
    fi
  done
  echo "  $slice_dir: $expected"
}

echo "built Mathwright $VERSION XCFramework at $OUTPUT"
verify_slice "macos-arm64_x86_64" "arm64 x86_64"
verify_slice "ios-arm64" "arm64"
verify_slice "ios-arm64_x86_64-simulator" "arm64 x86_64"

if compgen -G "$OUTPUT/*.xcframework" >/dev/null; then
  echo "unexpected nested XCFramework bundle under $OUTPUT" >&2
  exit 1
fi

rm -rf "$STAGING_DIR" "$HEADERS_DIR"
