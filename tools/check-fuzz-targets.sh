#!/usr/bin/env bash
# Compile every fuzz target without running libFuzzer.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo check --locked --manifest-path "$ROOT/fuzz/Cargo.toml" --bins
