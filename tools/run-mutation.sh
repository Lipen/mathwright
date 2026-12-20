#!/usr/bin/env bash
# Run cargo-mutants baseline or full scoped mutation suite.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${1:-quick}"
cd "$ROOT"
if ! command -v cargo-mutants >/dev/null 2>&1; then
  echo "cargo-mutants is not installed; run: cargo binstall -y cargo-mutants" >&2
  exit 1
fi
SURVIVOR_STATUS=0
run_mutants() {
  local status=0
  cargo mutants "$@" || status=$?
  if [ "$status" -eq 2 ]; then
    if [ "${MUTATION_ALLOW_SURVIVORS:-0}" = "1" ]; then
      echo "cargo-mutants reported surviving mutants; continuing because MUTATION_ALLOW_SURVIVORS=1"
    else
      SURVIVOR_STATUS=2
    fi
  elif [ "$status" -ne 0 ]; then
    exit "$status"
  fi
}
case "$MODE" in
  quick)
    run_mutants --config .cargo/mutants.toml --package mathwright-ir \
      --file 'crates/mathwright-ir/src/diagnostic.rs' --in-place --timeout 120
    ;;
  full)
    run_mutants --config .cargo/mutants.toml --package mathwright-ir \
      --in-place --timeout 600
    run_mutants --config .cargo/mutants.toml --package mathwright-input \
      --file 'crates/mathwright-input/src/limits.rs' \
      --file 'crates/mathwright-input/src/contract.rs' \
      --in-place --timeout 300
    run_mutants --config .cargo/mutants.toml --package mathwright-core \
      --file 'crates/mathwright-core/src/canonical.rs' \
      --file 'crates/mathwright-core/src/mathml.rs' \
      --file 'crates/mathwright-core/src/engine.rs' \
      --file 'crates/mathwright-core/src/inspect.rs' \
      --file 'crates/mathwright-core/src/layout/environment.rs' \
      --in-place --timeout 300
    ;;
  all)
    run_mutants --config .cargo/mutants.toml \
      --package mathwright-ir --package mathwright-input --package mathwright-core \
      --in-place --timeout 600
    ;;
  *)
    echo "usage: $0 [quick|full|all]" >&2
    exit 2
    ;;
esac
exit "$SURVIVOR_STATUS"
