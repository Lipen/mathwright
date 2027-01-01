#!/usr/bin/env bash
# Trigger release.yml on master for a prepared workspace version.

set -euo pipefail

usage() {
    echo "usage: just release-publish --yes [VERSION]" >&2
    echo "VERSION defaults to the workspace version in Cargo.toml." >&2
    echo "Use --dry-run to validate and print the workflow dispatch without publishing." >&2
}

fail() {
    echo "release-publish: $*" >&2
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
            echo "release-publish: unknown option: $1" >&2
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
    fail "release-publish must run from master (current branch: $branch)"
fi
if [[ -n "$(git status --porcelain)" ]]; then
    fail "working tree is not clean; commit or stash changes first"
fi

workspace_version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
if [[ ! "$workspace_version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    fail "workspace version '$workspace_version' is not X.Y.Z"
fi
if [[ -z "$requested" ]]; then
    requested="$workspace_version"
fi
if [[ "$requested" != "$workspace_version" ]]; then
    fail "version $requested does not match Cargo.toml version $workspace_version"
fi
if [[ ! "$requested" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    fail "version '$requested' is not X.Y.Z"
fi
if ! grep -Fq "## [$requested]" CHANGELOG.md; then
    fail "CHANGELOG.md has no section for $requested"
fi

git fetch --quiet origin master --tags || fail "failed to fetch origin"
local_sha=$(git rev-parse HEAD)
remote_sha=$(git rev-parse origin/master)
if [[ "$local_sha" != "$remote_sha" ]]; then
    fail "local master $local_sha is not origin/master $remote_sha; push or pull first"
fi

tag="v$requested"
existing_tag_sha=$(git ls-remote --tags origin "refs/tags/$tag" | awk '{print $1}' | head -n 1)
if [[ -n "$existing_tag_sha" && "$existing_tag_sha" != "$local_sha" ]]; then
    fail "tag $tag already exists on origin at $existing_tag_sha"
fi

if [[ "$dry_run" == "1" ]]; then
    echo "release-publish: dry run; would dispatch release.yml on master with release_version=$requested at $local_sha"
    echo "release-publish: would wait for the workflow to publish crates and npm, create $tag and create the GitHub Release"
    exit 0
fi

if [[ "$confirmed" != "1" ]]; then
    echo "release-publish: refusing to dispatch a release without --yes" >&2
    echo "release-publish: would dispatch release.yml on master with release_version=$requested" >&2
    exit 1
fi

echo "release-publish: dispatching release.yml on master with release_version=$requested"
repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner) ||
    fail "failed to determine GitHub repository"
before=$(gh run list --workflow release.yml --limit 1 --json databaseId --jq '.[0].databaseId // 0' 2>/dev/null || echo 0)
if [[ ! "$before" =~ ^[0-9]+$ ]]; then
    before=0
fi
gh workflow run release.yml --ref master -f "release_version=$requested"

run_id=""
for _ in $(seq 1 40); do
    runs="$(gh run list --workflow release.yml --limit 20 --json databaseId,headSha,event 2>/dev/null || true)"
    if [[ -n "$runs" ]]; then
        run_id="$(jq -r --arg sha "$local_sha" --argjson before "$before" \
            '[.[] | select(.headSha == $sha and .event == "workflow_dispatch" and .databaseId > $before)] | max_by(.databaseId) | .databaseId // empty' \
            <<<"$runs")"
    fi
    if [[ -n "$run_id" ]]; then
        break
    fi
    sleep 3
done
if [[ -z "$run_id" ]]; then
    fail "release workflow did not appear for $local_sha"
fi

echo "release-publish: watching release run $run_id"
if ! gh run watch "$run_id" --exit-status; then
    url=$(gh run view "$run_id" --json url --jq .url 2>/dev/null || true)
    echo "release-publish: rerun failed jobs with: gh run rerun $run_id --failed" >&2
    fail "release workflow failed${url:+: $url}"
fi

tag_sha=""
if tag_ref=$(gh api "repos/$repo/git/ref/tags/$tag" 2>/dev/null); then
    tag_sha=$(jq -r '.object.sha // empty' <<<"$tag_ref")
fi
if [[ "$tag_sha" != "$local_sha" ]]; then
    fail "tag $tag points to ${tag_sha:-nothing}, expected $local_sha"
fi
if ! gh release view "$tag" --repo "$repo" >/dev/null 2>&1; then
    fail "GitHub Release $tag was not created"
fi

echo "release-publish: published $tag"
