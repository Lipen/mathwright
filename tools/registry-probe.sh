#!/bin/sh
# Ask the npm registry whether a package version is served.
# Reads the version document directly, never the CDN-cached packument or npm view.
#
#   registry-probe.sh npm <name> <version> [attempts [interval]]
#
# Exit codes: 0 visible, 1 not visible, 2 bad input.
set -eu

usage() {
  echo "usage: registry-probe.sh npm <name> <version> [attempts [interval]]"
  echo "  polls https://registry.npmjs.org/<name>/<version>"
}
usage_err() { usage >&2; exit 2; }
case "${1:-}" in
  -h|--help) usage; exit 0 ;;
esac
[ "$#" -ge 3 ] && [ "$#" -le 5 ] || usage_err
[ "$1" = "npm" ] || usage_err
name="$2"
version="$3"
attempts="${4:-1}"
interval="${5:-30}"
case "$attempts" in ''|*[!0-9]*) usage_err ;; esac
case "$interval" in ''|*[!0-9]*) usage_err ;; esac
[ "$attempts" -ge 1 ] || usage_err

[ -n "$name" ] && [ -n "$version" ] || usage_err
encoded="$(printf '%s' "$name" | sed 's|/|%2F|g')"
url="https://registry.npmjs.org/$encoded/$version"

visible() {
  curl -fsS --max-time 15 -A 'mathwright-release' "$url" >/dev/null 2>&1
}

attempt=1
while [ "$attempt" -le "$attempts" ]; do
  if visible; then
    [ "$attempts" -eq 1 ] || echo "$name@$version is visible on npm"
    exit 0
  fi
  if [ "$attempt" -lt "$attempts" ]; then
    echo "$name@$version is not visible yet (attempt $attempt), waiting"
    sleep "$interval"
  fi
  attempt=$((attempt + 1))
done
[ "$attempts" -eq 1 ] || echo "$name@$version is not visible on npm" >&2
exit 1
