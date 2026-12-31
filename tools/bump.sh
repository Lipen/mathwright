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
VERSION="$version" perl -pi -e 's/текущая версия [0-9]+\.[0-9]+\.[0-9]+\./текущая версия $ENV{VERSION}./' README.ru.md
VERSION="$version" perl -0pi -e 's/(\[package\]\nname = "mathwright-fuzz"\nversion = ")[^"]+(")/${1}$ENV{VERSION}$2/' fuzz/Cargo.toml
IFS=. read -r major minor patch <<< "$version"
major_minor="${major}.${minor}"
VERSION="$major_minor" perl -pi -e 's/(mathwright = \{ version = ")[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/g' \
    README.md README.ru.md \
    website/src/content/docs/docs/how-to/embed-in-rust.md \
    website/src/content/docs/ru/docs/how-to/embed-in-rust.md \
    website/src/content/docs/docs/reference/packages.md \
    website/src/content/docs/ru/docs/reference/packages.md
VERSION="$version" perl -pi -e 's/mathwright-[0-9]+\.[0-9]+\.[0-9]+-linux-(x64|arm64)/mathwright-$ENV{VERSION}-linux-$1/g' \
    README.md README.ru.md cpp/README.md \
    website/src/content/docs/docs/how-to/embed-via-c-abi.md \
    website/src/content/docs/ru/docs/how-to/embed-via-c-abi.md \
    website/src/content/docs/docs/how-to/embed-in-cpp.md \
    website/src/content/docs/ru/docs/how-to/embed-in-cpp.md \
    website/src/content/docs/docs/reference/packages.md \
    website/src/content/docs/ru/docs/reference/packages.md
version_code=$((10#$major * 1000000000 + 10#$minor * 1000000 + 10#$patch * 1000))
VERSION="$version" perl -pi -e 's/"versionName": "[^"]+"/"versionName": "$ENV{VERSION}"/' demos/ohos/AppScope/app.json5
VERSION_CODE="$version_code" perl -pi -e 's/"versionCode": [0-9]+/"versionCode": $ENV{VERSION_CODE}/' demos/ohos/AppScope/app.json5
VERSION="$version" perl -pi -e 's/("version"\s*:\s*")[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/' \
    demos/ohos/entry/oh-package.json5 ohos/oh-package.json5
VERSION="$version" perl -pi -e 's/("version"\s*:\s*")[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/' \
    crates/mathwright-node/package.json packaging/npm-bridge/package.json
VERSION="$version" perl -pi -e 's/("\@mathwright\/wasm"\s*:\s*"\^?)[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/' \
    examples/markdown-ssr/package.json
VERSION="$version" perl -pi -e 's/(placeholder: )[0-9]+\.[0-9]+\.[0-9]+/${1}$ENV{VERSION}/' \
    .github/ISSUE_TEMPLATE/bug_report.yml
VERSION="$version" perl -pi -e 's/("\@mathwright\/core"\s*:\s*")[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/' \
    packaging/npm-bridge/package.json
VERSION="$version" perl -0pi -e 's/("name": "\@mathwright\/core",\n\s*"version": ")[0-9]+\.[0-9]+\.[0-9]+(")/${1}$ENV{VERSION}$2/g' \
    crates/mathwright-node/package-lock.json
VERSION="v$version" perl -pi -e 's/(cargo install --git https:\/\/github\.com\/Lipen\/mathwright --tag )v[0-9]+\.[0-9]+\.[0-9]+/${1}$ENV{VERSION}/g' \
    crates/mathwright-mcp/README.md \
    website/src/content/docs/docs/how-to/use-mathwright-from-agents.md \
    website/src/content/docs/ru/docs/how-to/use-mathwright-from-agents.md \
    website/src/content/docs/docs/reference/packages.md \
    website/src/content/docs/ru/docs/reference/packages.md
cargo update -w
cargo metadata --manifest-path fuzz/Cargo.toml --format-version 1 >/dev/null
if ! grep -q "^## \[$version\]" CHANGELOG.md; then
  echo "warning: CHANGELOG.md has no [$version] heading" >&2
fi
