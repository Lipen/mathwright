#!/bin/sh
# Assert the unscoped bridge re-exports exactly the @mathwright/core surface.
set -eu

core_idx="crates/mathwright-node/index.js"
bridge_idx="packaging/npm-bridge/index.js"
[ -f "$core_idx" ] || { echo "check-bridge-surface: no $core_idx" >&2; exit 1; }
[ -f "$bridge_idx" ] || { echo "check-bridge-surface: no $bridge_idx" >&2; exit 1; }

core_exports="$(grep -E '^exports\.' "$core_idx" | sed 's/^exports\.\([A-Za-z0-9_]*\).*/\1/' | sort -u)"
bridge_exports="$(grep -E '^exports\.' "$bridge_idx" | sed 's/^exports\.\([A-Za-z0-9_]*\).*/\1/' | sort -u)"

if [ "$core_exports" != "$bridge_exports" ]; then
  echo "check-bridge-surface: the bridge surface diverged from @mathwright/core:" >&2
  core_tmp="$(mktemp)"
  bridge_tmp="$(mktemp)"
  trap 'rm -f "$core_tmp" "$bridge_tmp"' EXIT
  printf '%s\n' "$core_exports" > "$core_tmp"
  printf '%s\n' "$bridge_exports" > "$bridge_tmp"
  diff "$core_tmp" "$bridge_tmp" >&2 || true
  rm -f "$core_tmp" "$bridge_tmp"
  echo "check-bridge-surface: mirror every exports.<name> line 1:1" >&2
  exit 1
fi

grep -Fqx "export * from '@mathwright/core';" packaging/npm-bridge/index.d.ts || {
  echo "check-bridge-surface: bridge index.d.ts must re-export @mathwright/core" >&2
  exit 1
}

count="$(printf '%s\n' "$core_exports" | wc -l | tr -d ' ')"
[ -n "$core_exports" ] || { echo "check-bridge-surface: no exports found" >&2; exit 1; }
echo "check-bridge-surface: $count exports mirror"
