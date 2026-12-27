#!/usr/bin/env bash
# Verify the facade feature matrix and fail on rustdoc warnings.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo check --locked -p mathwright --no-default-features
cargo check --locked -p mathwright --no-default-features --features svg
cargo check --locked -p mathwright --no-default-features --features raster
cargo check --locked -p mathwright --no-default-features --features pdf
cargo check --locked -p mathwright --no-default-features --features serde
cargo check --locked -p mathwright --no-default-features --features speech
cargo check --locked -p mathwright --all-features
cargo check --locked -p mathwright-agent --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace
