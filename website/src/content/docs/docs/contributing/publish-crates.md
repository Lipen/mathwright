---
title: "How to publish crates"
description: "The workspace publishes nineteen packages: the root mathwright crate plus eighteen workspace crates, except mathwright-viewer, mathwright-node and mathwright-mcp, which set publish = false and ship through their own hosts."
---

The workspace publishes nineteen packages: the root `mathwright` crate plus eighteen workspace crates, except `mathwright-viewer`, `mathwright-node` and `mathwright-mcp`, which set `publish = false` and ship through their own hosts.

## Dry run

Run the publish dry run from a clean worktree before any release.

```sh
just publish-dry-run
```

The recipe rewrites relative README media paths to publication URLs through `tools/publish_readmes.py --exec`, runs `cargo publish --workspace --dry-run --locked --exclude mathwright-viewer --exclude mathwright-node --exclude mathwright-mcp --allow-dirty`, and restores the source READMEs afterwards.
It packages and verifies all nineteen publishable packages without uploading anything.
The release workflow and `tools/publish-crates.sh` use the same wrapper around actual `cargo publish` calls, so crates.io receives READMEs with absolute asset URLs while the repository keeps relative paths.

## Prepare and publish

Run the release preparation from a clean `master` checkout with `gh` authentication and Trusted Publishing configured for every crate:

```sh
just release --yes
```

Without `--yes` the recipe only runs preflight checks and refuses to modify files or push.
Without an argument it bumps the next minor version (`0.1.0` becomes `0.2.0`).
Pass an explicit version such as `just release --yes 0.1.1` when a patch or custom version is required.
The recipe rejects versions that are not greater than the current workspace version, checks that the tag does not exist locally or remotely and validates the `[Unreleased]` changelog section.

The recipe promotes `CHANGELOG.md` `[Unreleased]` to `[X.Y.Z] - date`, runs `just bump`, runs `just check-all`, commits `chore(release): X.Y.Z`, pushes `master` and waits for `ci.yml` to pass.
It does not create the version tag or publish anything.
Use `just release --dry-run` or `DRY_RUN=1` to validate the preconditions and print the plan without changing files or pushing.
`SKIP_CHECKS=1` skips the local `just check-all` step for diagnostics only.

After the prepared commit and its successful CI run are reviewed, dispatch the release workflow manually:

```sh
just release-publish --yes
```

`just release-publish` verifies that local `master` matches `origin/master`, dispatches `release.yml` on `master` with the prepared version, waits for its successful run and verifies that the tag and GitHub Release were created.
It refuses to dispatch without `--yes`.
Use `just release-publish --dry-run` to validate the prepared state without dispatching.

The release workflow runs in the `release` environment, checks that the dispatched commit is on `master`, matches the workspace version, has a completed successful `ci.yml` run and either has no version tag or an existing tag at the same commit. It builds the C ABI, Apple, Android, OpenHarmony and npm artifacts, runs the publish dry run, obtains a short-lived crates.io token with `rust-lang/crates-io-auth-action@v1` via OIDC, publishes crates and npm packages, verifies and promotes npm packages, and only then creates the `vX.Y.Z` tag and GitHub Release.
The script publishes workspace crates in dependency order, skips versions already present on crates.io, waits out crates.io `429` rate-limit responses and waits for each version to appear before continuing, so one job can finish the whole release and a failed publish run can be rerun safely.

If publication fails before the tag is created, fix the workflow on `master` and dispatch the same version again.
Existing crates and npm packages are skipped and the remaining publication steps continue.
The existing `publish_npm_tag`, `publish_crates_tag` and `promote_version` dispatch inputs remain available for recovering already-tagged releases.

The initial publish of every crate still requires an API token because crates.io allows Trusted Publishing only after a crate exists.
New crates added after the initial release need one local first publish with a scoped token, or a temporary repository token, before Trusted Publishing settings appear for them.
Configure Trusted Publishing for owner `Lipen`, repository `mathwright`, workflow `release.yml` and environment `release` on every crate. `tools/configure-trustpub.sh` automates the configuration through the crates.io API when the token has the `trusted-publishing` scope.
After configuration, the release workflow needs no `CARGO_REGISTRY_TOKEN` repository secret.
Run the `Release` workflow manually once with no inputs to verify OIDC token exchange before removing the old secret.

## Packaged assets

`mathwright-cli` ships a copy of Latin Modern Math and its GUST license under `crates/mathwright-cli/fonts/`. `mathwright-ffi` ships the generated C header at `crates/mathwright-ffi/include/mathwright.h`.
The workspace build still refreshes both `include/mathwright.h` and the packaged FFI header copy.
The packaged FFI build script skips header generation when the workspace root is absent.
