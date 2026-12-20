#!/usr/bin/env bash
# Stage and zip the Apple Swift package artifact with the built XCFramework.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APPLE_DIR="$ROOT/apple"
VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1)"
if [[ -z "$VERSION" ]]; then
  echo "failed to read the workspace version from Cargo.toml" >&2
  exit 1
fi

if [[ "${MATHWRIGHT_APPLE_SKIP_BUILD:-0}" != "1" ]]; then
  bash "$APPLE_DIR/scripts/build-xcframework.sh"
fi

XCFRAMEWORK="$APPLE_DIR/Artifacts/MathwrightFFI.xcframework"
if [[ ! -d "$XCFRAMEWORK" ]]; then
  echo "missing XCFramework at $XCFRAMEWORK. Run apple/scripts/build-xcframework.sh first." >&2
  exit 1
fi

DIST="$ROOT/dist"
NAME="mathwright-apple-$VERSION"
STAGE="$DIST/$NAME"
rm -rf "$STAGE" "$DIST/$NAME.zip"
mkdir -p "$STAGE/Artifacts" "$STAGE/fonts"
cp "$APPLE_DIR/Package.swift" "$STAGE/Package.swift"
cp -R "$APPLE_DIR/Sources" "$STAGE/Sources"
cp -R "$APPLE_DIR/Tests" "$STAGE/Tests"
cp -R "$XCFRAMEWORK" "$STAGE/Artifacts/MathwrightFFI.xcframework"
cp "$ROOT/LICENSE-MIT" "$ROOT/LICENSE-APACHE" "$STAGE/"
cp "$APPLE_DIR/README.md" "$STAGE/README.md"
cp "$ROOT/fonts/latinmodern-math.otf" "$STAGE/fonts/latinmodern-math.otf"
cp "$ROOT/fonts/README-Latin-Modern-Math.txt" "$STAGE/fonts/README-Latin-Modern-Math.txt"
printf '%s\n' "$VERSION" > "$STAGE/VERSION"
( cd "$DIST" && zip -qr "$NAME.zip" "$NAME" )
echo "packaged $DIST/$NAME.zip"
