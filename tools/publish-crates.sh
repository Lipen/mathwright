#!/usr/bin/env bash
# Publish workspace crates in dependency order, skipping versions that already exist on crates.io.

set -euo pipefail

if (( $# != 1 )); then
    echo "usage: tools/publish-crates.sh VERSION" >&2
    exit 2
fi

version="$1"
if [[ ! "$version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    echo "publish: version '$version' is not X.Y.Z" >&2
    exit 2
fi

crates=(
    mathwright-scene
    mathwright-fontgen
    mathwright-font
    mathwright-core
    mathwright-render
    mathwright-svg
    mathwright-raster
    mathwright-pdf
    mathwright
    mathwright-ffi
    mathwright-wasm
    mathwright-ohos
    mathwright-cli
)

api_base="${CRATES_API_BASE:-https://crates.io/api/v1}"
poll_attempts="${PUBLISH_POLL_ATTEMPTS:-60}"
poll_interval="${PUBLISH_POLL_INTERVAL:-5}"
dry_run="${DRY_RUN:-0}"

version_published() {
    local crate="$1"
    local response
    response=$(curl -fsS -A 'mathwright-release' "$api_base/crates/$crate/versions" 2>/dev/null) || return 1
    jq -e --arg version "$version" '.versions[]? | select(.num == $version)' >/dev/null <<<"$response"
}

wait_for_version() {
    local crate="$1"
    local attempt
    for ((attempt = 1; attempt <= poll_attempts; attempt++)); do
        if version_published "$crate"; then
            return 0
        fi
        if (( attempt < poll_attempts )); then
            sleep "$poll_interval"
        fi
    done
    return 1
}

for crate in "${crates[@]}"; do
    if version_published "$crate"; then
        echo "publish: $crate $version already exists, skipping"
        continue
    fi
    if [[ "$dry_run" == "1" ]]; then
        echo "publish: would publish $crate $version"
        continue
    fi
    echo "publish: publishing $crate $version"
    cargo publish --locked -p "$crate"
    if ! wait_for_version "$crate"; then
        echo "publish: $crate $version did not appear on crates.io" >&2
        exit 1
    fi
done

echo "publish: workspace $version is published"
