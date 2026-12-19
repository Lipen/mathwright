#!/usr/bin/env bash
# Bump the workspace version, update the changelog, commit, push, wait for CI and publish via tag.

set -euo pipefail

usage() {
    echo "usage: just release --yes [VERSION]" >&2
    echo "VERSION defaults to the next minor version (X.(Y+1).0)." >&2
    echo "Use --dry-run to validate and print the plan without changing anything." >&2
}

fail() {
    echo "release: $*" >&2
    exit 1
}

confirmed=0
dry_run="${DRY_RUN:-0}"
requested=""
while (( $# > 0 )); do
    case "$1" in
        --yes|-y)
            confirmed=1
            ;;
        --dry-run)
            dry_run=1
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --*)
            echo "release: unknown option: $1" >&2
            usage
            exit 2
            ;;
        *)
            if [[ -n "$requested" ]]; then
                usage
                exit 2
            fi
            requested="$1"
            ;;
    esac
    shift
done

repo_root=$(git rev-parse --show-toplevel)
cd "$repo_root"

branch=$(git symbolic-ref --quiet --short HEAD) || fail "detached HEAD is not supported"
if [[ "$branch" != "master" ]]; then
    fail "release must run from master (current branch: $branch)"
fi
if [[ -n "$(git status --porcelain)" ]]; then
    fail "working tree is not clean; commit or stash changes first"
fi

current=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "mathwright") | .version')
if [[ ! "$current" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    fail "current workspace version '$current' is not X.Y.Z"
fi
cur_major=${BASH_REMATCH[1]}
cur_minor=${BASH_REMATCH[2]}
cur_patch=${BASH_REMATCH[3]}

if [[ -z "$requested" ]]; then
    requested="${cur_major}.$((cur_minor + 1)).0"
    echo "release: no version supplied, defaulting to next minor $requested"
fi
if [[ ! "$requested" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    fail "version '$requested' is not X.Y.Z"
fi
new_major=${BASH_REMATCH[1]}
new_minor=${BASH_REMATCH[2]}
new_patch=${BASH_REMATCH[3]}
if (( new_major < cur_major ||
    (new_major == cur_major && new_minor < cur_minor) ||
    (new_major == cur_major && new_minor == cur_minor && new_patch <= cur_patch) )); then
    fail "version $requested must be greater than current workspace version $current"
fi

git fetch --quiet origin master --tags || fail "failed to fetch origin"
if ! git merge-base --is-ancestor origin/master HEAD; then
    fail "local master is behind origin/master; pull or rebase first"
fi

tag="v$requested"
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
    fail "tag $tag already exists locally"
fi
if [[ -n "$(git ls-remote --tags origin "refs/tags/$tag")" ]]; then
    fail "tag $tag already exists on origin"
fi

secrets=$(gh secret list --json name --jq '.[].name' 2>/dev/null || true)
if ! grep -qx 'CARGO_REGISTRY_TOKEN' <<<"$secrets"; then
    fail "GitHub secret CARGO_REGISTRY_TOKEN is missing"
fi

[[ -f CHANGELOG.md ]] || fail "CHANGELOG.md is missing"
if grep -q "^## \[$requested\]" CHANGELOG.md; then
    fail "CHANGELOG.md already has a [$requested] section"
fi
if ! grep -q '^## \[Unreleased\]$' CHANGELOG.md; then
    fail "CHANGELOG.md has no [Unreleased] section"
fi
unreleased_body=$(awk '/^## \[Unreleased\]$/{inside=1;next}/^## \[/{inside=0}inside' CHANGELOG.md)
if ! grep -q '^- ' <<<"$unreleased_body"; then
    fail "CHANGELOG.md [Unreleased] section has no entries"
fi

if [[ "$dry_run" == "1" ]]; then
    echo "release: dry run; would bump $current -> $requested"
    echo "release: would promote CHANGELOG [Unreleased] to [$requested]"
    if [[ "${SKIP_CHECKS:-0}" == "1" ]]; then
        echo "release: checks would be skipped (SKIP_CHECKS=1)"
    else
        echo "release: would run just check-all"
    fi
    echo "release: would commit, push master, wait for CI, tag $tag, push tag and wait for release workflow"
    exit 0
fi

if [[ "$confirmed" != "1" ]]; then
    echo "release: refusing to modify files, push or publish without --yes" >&2
    echo "release: would bump $current -> $requested and publish $tag" >&2
    echo "release: re-run with --yes to proceed" >&2
    exit 1
fi

start_sha=$(git rev-parse HEAD)
committed=0
cleanup() {
    local status=$?
    if (( status != 0 && committed == 0 )); then
        echo "release: rolling back local working tree changes" >&2
        git reset --hard "$start_sha" >/dev/null 2>&1 || true
    fi
    trap - EXIT
    exit "$status"
}
trap cleanup EXIT

release_date=$(date -u +%F)
VERSION="$requested" RELEASE_DATE="$release_date" perl -0pi -e \
    's/^## \[Unreleased\]\n/## [Unreleased]\n\n## [$ENV{VERSION}] - $ENV{RELEASE_DATE}\n/m' CHANGELOG.md
grep -q "^## \[$requested\] - $release_date$" CHANGELOG.md ||
    fail "failed to promote CHANGELOG [Unreleased] to [$requested]"

echo "release: bumping workspace version $current -> $requested"
just bump "$requested"

if [[ "${SKIP_CHECKS:-0}" != "1" ]]; then
    echo "release: running just check-all"
    just check-all
fi

git add -A
if git diff --cached --quiet; then
    fail "release produced no changes"
fi
git commit -m "chore(release): $requested"
committed=1
sha=$(git rev-parse HEAD)

echo "release: pushing master"
git push origin master

wait_for_run() {
    local workflow="$1"
    local sha="$2"
    local run_id=""
    for _ in $(seq 1 60); do
        run_id=$(gh run list --workflow "$workflow" --commit "$sha" --limit 1 \
            --json databaseId --jq '.[0].databaseId // empty' 2>/dev/null || true)
        if [[ -n "$run_id" ]]; then
            printf '%s' "$run_id"
            return 0
        fi
        sleep 3
    done
    return 1
}

wait_for_attempt() {
    local run_id="$1"
    local previous_attempt="$2"
    local attempt=""
    for _ in $(seq 1 30); do
        attempt=$(gh run view "$run_id" --json attempt --jq '.attempt // 0' 2>/dev/null || true)
        if [[ "$attempt" =~ ^[0-9]+$ ]] && (( attempt > previous_attempt )); then
            printf '%s' "$attempt"
            return 0
        fi
        sleep 2
    done
    return 1
}

wait_for_attempt_result() {
    local run_id="$1"
    local attempt="$2"
    local result=""
    local status=""
    local conclusion=""
    for _ in $(seq 1 120); do
        result=$(gh run view "$run_id" --attempt "$attempt" --json status,conclusion \
            --jq '[(.status // ""), (.conclusion // "")] | @tsv' 2>/dev/null || true)
        IFS=$'\t' read -r status conclusion <<<"$result"
        if [[ "$status" == "completed" ]]; then
            [[ "$conclusion" == "success" ]]
            return
        fi
        sleep 5
    done
    return 1
}

echo "release: waiting for ci.yml on $sha"
ci_run=$(wait_for_run ci.yml "$sha") || fail "CI run did not appear for commit $sha"
before_attempt=$(gh run view "$ci_run" --json attempt --jq .attempt) ||
    fail "failed to inspect CI run $ci_run"
if ! wait_for_attempt_result "$ci_run" "$before_attempt"; then
    echo "release: CI failed, retrying failed jobs once"
    gh run rerun "$ci_run" --failed
    next_attempt=$(wait_for_attempt "$ci_run" "$before_attempt") ||
        fail "CI rerun did not start; tag $tag was not created"
    if ! wait_for_attempt_result "$ci_run" "$next_attempt"; then
        url=$(gh run view "$ci_run" --json url --jq .url 2>/dev/null || true)
        fail "CI failed${url:+: $url}; tag $tag was not created"
    fi
fi

echo "release: creating tag $tag"
git tag "$tag"
git push origin "$tag"

echo "release: waiting for release.yml on $tag"
release_run=$(wait_for_run release.yml "$sha") || fail "release workflow did not appear for tag $tag"
if ! gh run watch "$release_run" --exit-status; then
    url=$(gh run view "$release_run" --json url --jq .url 2>/dev/null || true)
    fail "release workflow failed${url:+: $url}"
fi

echo "release: published $tag"
