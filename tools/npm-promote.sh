#!/bin/sh
# Promote every published Mathwright npm package from next to latest.
#
#   npm-promote.sh <version>
#
# Requires npm >= 11.21.0 and the Allow npm dist-tag permission on every
# package's trusted publisher configuration.
set -eu

usage() {
  echo "usage: npm-promote.sh <version>"
  echo "  moves latest for all eight Mathwright npm packages to <version>"
}
usage_err() { usage >&2; exit 2; }
case "${1:-}" in
  -h|--help) usage; exit 0 ;;
esac
[ "$#" -eq 1 ] || usage_err
version="$1"
case "$version" in ''|*[!A-Za-z0-9._-]*) usage_err ;; esac

packages="
@mathwright/core-linux-x64-gnu
@mathwright/core-linux-arm64-gnu
@mathwright/core-darwin-x64
@mathwright/core-darwin-arm64
@mathwright/core-win32-x64-msvc
@mathwright/core
@mathwright/wasm
mathwright
"

for name in $packages; do
  npm dist-tag add "$name@$version" latest
done

# New package versions can take several minutes to become visible in the
# public packument after npm reports a successful publish. Poll before failing
# so a slow registry propagation does not fail the release job.
attempt=1
while [ "$attempt" -le 60 ]; do
  failed=""
  for name in $packages; do
    got="$(npm dist-tag ls "$name" 2>/dev/null | sed -n 's/^latest: //p' || true)"
    if [ "$got" != "$version" ]; then
      failed="$failed $name=$got"
    fi
  done
  if [ -z "$failed" ]; then
    echo "npm-promote: latest -> $version for all packages"
    exit 0
  fi
  if [ "$attempt" -eq 60 ]; then
    echo "npm-promote: latest did not reach $version:$failed" >&2
    exit 1
  fi
  if [ $((attempt % 6)) -eq 0 ]; then
    echo "npm-promote: waiting for registry propagation:$failed" >&2
  fi
  sleep 10
  attempt=$((attempt + 1))
done
