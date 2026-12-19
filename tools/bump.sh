#!/usr/bin/env bash
# Bump workspace versions, internal dependency versions and Cargo.lock.
set -euo pipefail

version="${1:-}"
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "version must have X.Y.Z form: ${version}" >&2
  exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

old=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "mathwright") | .version')
if [[ "$version" == "$old" ]]; then
  echo "workspace version is already $old" >&2
  exit 1
fi

VERSION="$version" perl -0pi -e 's/(\[workspace\.package\]\nversion = ")[^"]+(")/${1}$ENV{VERSION}$2/' Cargo.toml
VERSION="$version" perl -0pi -e 's/(mathwright(?:-[a-z]+)?\s*=\s*\{[^}\n]*\bversion\s*=\s*")[^"]+(")/${1}$ENV{VERSION}$2/g' Cargo.toml crates/*/Cargo.toml
VERSION="$version" perl -pi -e 's/in active [0-9]+\.[0-9]+\.[0-9]+ development/in active $ENV{VERSION} development/' README.md
VERSION="$version" perl -pi -e 's/версии [0-9]+\.[0-9]+\.[0-9]+\./версии $ENV{VERSION}./' README.ru.md
VERSION="$version" perl -pi -e 's/Mathwright [0-9]+\.[0-9]+\.[0-9]+ ·/Mathwright $ENV{VERSION} ·/' docs/index.md
VERSION="$version" perl -0pi -e 's/(\[package\]\nname = "mathwright-fuzz"\nversion = ")[^"]+(")/${1}$ENV{VERSION}$2/' fuzz/Cargo.toml
IFS=. read -r major minor patch <<< "$version"
version_code=$((10#$major * 1000000000 + 10#$minor * 1000000 + 10#$patch * 1000))
VERSION="$version" perl -pi -e 's/"versionName": "[^"]+"/"versionName": "$ENV{VERSION}"/' ohos-demo/AppScope/app.json5
VERSION_CODE="$version_code" perl -pi -e 's/"versionCode": [0-9]+/"versionCode": $ENV{VERSION_CODE}/' ohos-demo/AppScope/app.json5
VERSION="$version" perl -pi -e 's/("version"\s*:\s*")[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/' \
    ohos-demo/entry/oh-package.json5 ohos/oh-package.json5
VERSION="$version" perl -pi -e 's/("version"\s*:\s*")[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/' \
    crates/mathwright-node/package.json packaging/npm-bridge/package.json
VERSION="$version" perl -pi -e 's/("\@mathwright\/core"\s*:\s*")[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/' \
    packaging/npm-bridge/package.json
VERSION="$version" perl -0pi -e 's/("name": "\@mathwright\/core",\n\s*"version": ")[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/g' \
    crates/mathwright-node/package-lock.json
cargo update -w
if ! grep -q "^## \[$version\]" CHANGELOG.md; then
  echo "warning: CHANGELOG.md has no [$version] heading" >&2
fi
