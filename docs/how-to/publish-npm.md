# Publish npm packages

Mathwright publishes eight npm packages for the first slice.
- `@mathwright/core`
- `@mathwright/core-linux-x64-gnu`
- `@mathwright/core-linux-arm64-gnu`
- `@mathwright/core-darwin-x64`
- `@mathwright/core-darwin-arm64`
- `@mathwright/core-win32-x64-msvc`
- `@mathwright/wasm`
- `mathwright`

`@mathwright/core` is the canonical Node.js package and declares the five platform packages as exact `optionalDependencies` in its release manifest.
The unscoped `mathwright` package is only a bridge that re-exports every `@mathwright/core` export line by line.
`@mathwright/wasm` contains the generated browser WASM files and nothing else.
The workspace version in `Cargo.toml` is the single source of truth for every npm package version.

## Preflight

Run the local metadata and staging gates before any bootstrap or release.

```sh
just node-check
just npm-check
```

`just node-check` runs `npm ci`, builds the N-API addon with `@napi-rs/cli`, checks `binding.d.ts` against `index.d.ts`, runs the Node smoke test, verifies the bridge surface and validates npm metadata.
`just npm-check` checks the bridge exporter names, exact dependency pins and lockfile version without downloading dependencies.
CI runs the same checks plus staged `npm pack --dry-run` checks for `@mathwright/core`, the Linux x64 platform package, the bridge and `@mathwright/wasm`.
The release workflow also builds all five platform packages and validates the full staged set before publishing.

## Scope and name ownership

npm does not reserve a scope on its own.
Publishing a scoped package under `@mathwright`, normally `@mathwright/core`, establishes ownership of the scope for the npm account or organization.
Confirm that the npm account owns the `@mathwright` scope before claiming or publishing anything.

The unscoped name `mathwright` is claimed only by publishing a package with that exact name.
The registry check for the names on 2026-12-20 returned HTTP 404 for `mathwright` and `@mathwright/core`.

The optional reservation script publishes real 0.0.0 wrapper packages under dist-tag `next` without changing the repository version.

```sh
npm login
just node-build
sh tools/npm-claim.sh --yes
```

The script checks `npm whoami` first and then publishes `@mathwright/core@0.0.0` and `mathwright@0.0.0`.
It contains the real `index.js`, `binding.cjs`, `index.d.ts` and README files, not empty packages.
The platform packages and `@mathwright/wasm` do not need separate 0.0.0 claims because the scope is already owned.
If you prefer to avoid any 0.0.0 residue, skip this script and bootstrap the real 0.1.0 packages directly.

## Manual 0.1.0 bootstrap

The first real release needs a temporary npm token because trusted publishing cannot be configured before a package exists.
Do not commit the token or leave it in GitHub Secrets after bootstrap.

1. Create a granular or automation npm token with publish rights for the `@mathwright` scope and the unscoped `mathwright` package.
2. Add it as a repository secret named `NPM_BOOTSTRAP_TOKEN` with `gh secret set NPM_BOOTSTRAP_TOKEN`.
3. Run the one-off bootstrap workflow with `gh workflow run npm-bootstrap.yml --ref master`.
4. Watch the run with `gh run watch`.
5. Confirm `npm view @mathwright/core@0.1.0 version`, `npm view mathwright@0.1.0 version` and the other six package versions.
6. Delete the temporary secret with `gh secret delete NPM_BOOTSTRAP_TOKEN`.
7. Revoke the temporary npm token in the npm account settings.

The bootstrap workflow builds the five native platform packages and the WASM package, stages the release manifests, publishes all eight packages under `next`, verifies the installed registry packages, and promotes `latest` after the verification passes.
It publishes without provenance because it uses a static bootstrap token.
The regular `release.yml` workflow publishes through npm trusted publishing with provenance and never reads `NPM_BOOTSTRAP_TOKEN`.

## Configure trusted publishing

After the 0.1.0 packages exist, configure a trusted publisher for every one of the eight packages in the npm package settings.
Use these values for each package.
- GitHub owner: `Lipen`
- Repository: `mathwright`
- Workflow filename: `release.yml`
- Environment: `release`

Enable **Allow npm dist-tag** for every package.
The promotion from `next` to `latest` uses `npm dist-tag add` through OIDC and requires that separate permission.
The release workflows use Node 24.0 and install npm 11.21.0 for dist-tag trusted publishing.
The publish jobs must not use `actions/setup-node` with `registry-url`, because that writes an auth token and prevents the OIDC exchange.

## Automated releases after bootstrap

Future releases run the normal `release.yml` workflow from the version tag.
The npm jobs build all five native targets, stage `@mathwright/core` with exact optional dependency versions, stage `@mathwright/wasm`, validate every package, and publish in this order.
1. Platform packages.
2. `@mathwright/core`.
3. `@mathwright/wasm`.
4. `mathwright`.

Publishing uses `--tag next`.
A separate verification job installs `@mathwright/core`, `@mathwright/wasm` and `mathwright` from npm and exercises the native API, the bridge CommonJS and ESM surfaces, and the WASM package files.
Only then does the final job run `npm dist-tag add` for every package and verify that `latest` points to the released version.
Re-running a failed release skips already published versions and continues through verification and promotion.

## Rollback and failures

npm versions are immutable after publication.
Do not try to republish or rewrite an existing version.
Fix the issue, bump the next patch or minor version in the workspace, and let the regular release flow publish a new version.
If a package partially published, re-run the same release workflow and the idempotent publish script skips versions already visible on the registry.
If promotion fails after verification, enable **Allow npm dist-tag** on the affected trusted publishers and re-run the promotion or the whole release workflow without changing the version.

## Related pages

See [Platform adapters](../explanation/platform-adapters.md) for the target matrix and [Surfaces reference](../reference/surfaces.md) for the Node API.
