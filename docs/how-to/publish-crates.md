# How to publish crates

The workspace publishes thirteen packages: the root `mathwright` crate plus twelve workspace crates, except `mathwright-viewer`, which sets `publish = false`.

## Dry run

Run the publish dry run from a clean worktree before any release.

```sh
just publish-dry-run
```

The recipe runs `cargo publish --workspace --dry-run --exclude mathwright-viewer`.
It packages and verifies all thirteen publishable packages without uploading anything.

## Real release order

Publish dependent crates only after the previous group appears in the crates.io index.

1. `mathwright-scene` and `mathwright-fontgen`.
2. `mathwright-font`.
3. `mathwright-core` and `mathwright-render`.
4. `mathwright-svg`, `mathwright-raster` and `mathwright-pdf`.
5. `mathwright`.
6. `mathwright-ffi`, `mathwright-wasm`, `mathwright-ohos` and `mathwright-cli`.

Use `cargo publish -p <crate>` from a clean worktree with `CARGO_REGISTRY_TOKEN` set in CI.
Verify each release with `cargo search` or the crates.io API before publishing dependencies that require it.

## Packaged assets

`mathwright-cli` ships a copy of Latin Modern Math and its GUST license under `crates/mathwright-cli/fonts/`.
`mathwright-ffi` ships the generated C header at `crates/mathwright-ffi/include/mathwright.h`.
The workspace build still refreshes both `include/mathwright.h` and the packaged FFI header copy.
The packaged FFI build script skips header generation when the workspace root is absent.
