# How to publish crates

The workspace publishes thirteen packages: the root `mathwright` crate plus twelve workspace crates, except `mathwright-viewer`, which sets `publish = false`.

## Dry run

Run the publish dry run from a clean worktree before any release.

```sh
just publish-dry-run
```

The recipe runs `cargo publish --workspace --dry-run --exclude mathwright-viewer`.
It packages and verifies all thirteen publishable packages without uploading anything.

## Real release

Bump the workspace version with `just bump X.Y.Z` and update `CHANGELOG.md` in a normal commit first.
Push the commit to `master`, wait for CI, then tag the commit as `vX.Y.Z` and push the tag to start `.github/workflows/release.yml`.
The workflow runs in the `release` environment, checks that the tag matches the workspace version, runs the publish dry run and then runs `cargo publish --workspace --locked --exclude mathwright-viewer`.
Cargo publishes workspace members in dependency order and waits for the crates.io index between uploads.

The first publish of every crate uses the `CARGO_REGISTRY_TOKEN` repository secret.
Trusted Publishing appears in each crate's settings only after that crate has been published at least once.
After the first release, configure Trusted Publishing for each crate and replace the token step with `rust-lang/crates-io-auth-action@v1` when OIDC publishing is desired.

## Packaged assets

`mathwright-cli` ships a copy of Latin Modern Math and its GUST license under `crates/mathwright-cli/fonts/`.
`mathwright-ffi` ships the generated C header at `crates/mathwright-ffi/include/mathwright.h`.
The workspace build still refreshes both `include/mathwright.h` and the packaged FFI header copy.
The packaged FFI build script skips header generation when the workspace root is absent.
