#!/bin/sh
# Publish staged npm packages, idempotent across reruns.
#
#   NPM_TAG=next npm-publish.sh <package-dir>...
#
# Every directory carries its own package.json with exact name and version.
# Already published versions are skipped. A package that appears after a failed
# publish attempt is treated as a lost race, not as a failure. Every package is
# attempted before the exit code is decided.
#
# Set NPM_PROVENANCE=0 only for local bootstrap publishing outside GitHub Actions.
# Exit codes: 0 every package is published, 1 at least one failed, 2 bad input.
set -eu

usage() {
  echo "usage: NPM_TAG=<tag> npm-publish.sh <package-dir>..."
  echo "  publishes each staged package dir, skipping versions already on the registry"
  echo "  NPM_TAG defaults to latest; NPM_PROVENANCE defaults to 1"
}
usage_err() { usage >&2; exit 2; }
case "${1:-}" in
  -h|--help) usage; exit 0 ;;
esac
[ "$#" -ge 1 ] || usage_err
tag="${NPM_TAG:-latest}"
provenance="${NPM_PROVENANCE:-1}"
case "$tag" in ''|*[!A-Za-z0-9._-]*) usage_err ;; esac
case "$provenance" in 0|1) ;; *) usage_err ;; esac
for dir in "$@"; do
  case "$dir" in -*) usage_err ;; esac
done

here="$(dirname "$0")"
fail=0
for dir in "$@"; do
  manifest="$dir/package.json"
  [ -f "$manifest" ] || { echo "npm-publish: missing $manifest" >&2; exit 2; }
  name="$(node -e 'const fs=require("fs");const p=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));process.stdout.write(String(p.name||""))' "$manifest")"
  version="$(node -e 'const fs=require("fs");const p=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));process.stdout.write(String(p.version||""))' "$manifest")"
  if [ -z "$name" ] || [ -z "$version" ]; then
    echo "npm-publish: no name or version in $manifest" >&2
    exit 2
  fi
  if "$here/registry-probe.sh" npm "$name" "$version"; then
    echo "$name@$version is already on the registry, skipping"
    continue
  fi
  if [ "$provenance" = "1" ]; then
    published=0
    if ( cd "$dir" && npm publish . --provenance --access public --tag "$tag" ); then
      published=1
    fi
  else
    published=0
    if ( cd "$dir" && npm publish . --access public --tag "$tag" ); then
      published=1
    fi
  fi
  if [ "$published" = "1" ]; then
    echo "$name@$version published under $tag"
  elif "$here/registry-probe.sh" npm "$name" "$version"; then
    echo "$name@$version appeared after our publish attempt: concurrent publish won"
  else
    echo "$name@$version publish failed and the version is not visible" >&2
    fail=1
  fi
done
if [ "$fail" = 1 ]; then
  echo "npm-publish: at least one package failed to publish" >&2
  exit 1
fi
