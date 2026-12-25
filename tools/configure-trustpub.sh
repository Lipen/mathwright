#!/usr/bin/env bash
# Configure crates.io GitHub Trusted Publishing for Mathwright crates.

set -euo pipefail

all_crates=(
    mathwright-contract
    mathwright-ir
    mathwright-input
    mathwright-model
    mathwright-scene
    mathwright-fontgen
    mathwright-font
    mathwright-core
    mathwright-render
    mathwright-svg
    mathwright-raster
    mathwright-pdf
    mathwright-agent
    mathwright
    mathwright-ffi
    mathwright-wasm
    mathwright-ohos
    mathwright-cli
)

if (( $# > 0 )); then
    crates=("$@")
else
    crates=("${all_crates[@]}")
fi

owner="${REPO_OWNER:-Lipen}"
repo="${REPO_NAME:-mathwright}"
workflow="${WORKFLOW_FILE:-release.yml}"
environment="${ENVIRONMENT:-release}"
api="${CRATES_API_BASE:-https://crates.io/api/v1}"

fail() {
    echo "trustpub: $*" >&2
    exit 1
}

token="${CARGO_REGISTRY_TOKEN:-}"
if [[ -z "$token" ]]; then
    for credentials in "${CARGO_HOME:-$HOME/.cargo}/credentials.toml" "${CARGO_HOME:-$HOME/.cargo}/credentials"; do
        if [[ -f "$credentials" ]]; then
            token=$(awk -F' = ' '/^token = "/ {gsub(/^"|"$/, "", $2); print $2; exit}' "$credentials")
            if [[ -n "$token" ]]; then
                break
            fi
        fi
    done
fi
[[ -n "$token" ]] || fail "no crates.io token found; set CARGO_REGISTRY_TOKEN or run cargo login"

umask 077
header_file=$(mktemp)
body_file=$(mktemp)
cleanup() {
    rm -f "$header_file" "$body_file"
}
trap cleanup EXIT
printf 'header = "Authorization: %s"\n' "$token" > "$header_file"

api_request() {
    local method="$1"
    local url="$2"
    local payload="${3:-}"
    local code
    if [[ -n "$payload" ]]; then
        code=$(printf '%s' "$payload" | curl -sS -K "$header_file" -A 'mathwright-trustpub' \
            -H 'Content-Type: application/json' -X "$method" -d @- \
            -o "$body_file" -w '%{http_code}' "$url") || return 1
    else
        code=$(curl -sS -K "$header_file" -A 'mathwright-trustpub' -X "$method" \
            -o "$body_file" -w '%{http_code}' "$url") || return 1
    fi
    printf '%s' "$code"
}

missing=()
for crate in "${crates[@]}"; do
    code=$(api_request GET "$api/trusted_publishing/github_configs?crate=$crate") ||
        fail "request failed for $crate"
    if [[ "$code" == "404" ]]; then
        echo "trustpub: $crate is not published yet, skipping"
        missing+=("$crate")
        continue
    fi
    if [[ "$code" != "200" ]]; then
        fail "listing configs for $crate returned HTTP $code: $(cat "$body_file")"
    fi

    if jq -e --arg owner "$owner" --arg repo "$repo" --arg workflow "$workflow" \
        --arg environment "$environment" \
        '.github_configs | map(select(
            .repository_owner == $owner and
            .repository_name == $repo and
            .workflow_filename == $workflow and
            (.environment // "") == $environment
        )) | length > 0' "$body_file" >/dev/null; then
        echo "trustpub: $crate already configured, skipping"
        continue
    fi

    if [[ "${DRY_RUN:-0}" == "1" ]]; then
        echo "trustpub: would configure $crate"
        continue
    fi

    payload=$(jq -nc \
        --arg crate "$crate" \
        --arg owner "$owner" \
        --arg repo "$repo" \
        --arg workflow "$workflow" \
        --arg environment "$environment" \
        '{github_config: {
            crate: $crate,
            repository_owner: $owner,
            repository_name: $repo,
            workflow_filename: $workflow,
            environment: $environment
        }}')
    code=$(api_request POST "$api/trusted_publishing/github_configs" "$payload") ||
        fail "request failed for $crate"
    if [[ "$code" != "200" ]]; then
        error_body=$(cat "$body_file")
        verify_code=$(api_request GET "$api/trusted_publishing/github_configs?crate=$crate") ||
            fail "request failed while verifying $crate"
        if [[ "$verify_code" == "200" ]] && jq -e --arg owner "$owner" --arg repo "$repo" \
            --arg workflow "$workflow" --arg environment "$environment" \
            '.github_configs | map(select(
                .repository_owner == $owner and
                .repository_name == $repo and
                .workflow_filename == $workflow and
                (.environment // "") == $environment
            )) | length > 0' "$body_file" >/dev/null; then
            echo "trustpub: $crate already configured, skipping"
            continue
        fi
        fail "creating config for $crate returned HTTP $code: $error_body"
    fi
    echo "trustpub: configured $crate"
done

if (( ${#missing[@]} > 0 )); then
    fail "not published yet: ${missing[*]}"
fi

echo "trustpub: done"
