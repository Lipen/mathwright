#!/usr/bin/env bash
# Trigger CI on master and watch the new run.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

before=$(gh run list --workflow ci.yml --limit 1 --json databaseId --jq '.[0].databaseId // empty')
gh workflow run ci.yml --ref master
for _ in $(seq 1 30); do
  id=$(gh run list --workflow ci.yml --limit 1 --json databaseId --jq '.[0].databaseId // empty')
  if [ -n "$id" ] && [ "$id" != "$before" ]; then
    gh run watch "$id" --exit-status
    exit $?
  fi
  sleep 1
done
echo "new CI run did not appear" >&2
exit 1
