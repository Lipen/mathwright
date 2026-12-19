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

### Empty 0.0.0 claims

The repository keeps the normal release pipeline only.
The one-off claim and bootstrap commands are run manually, and no bootstrap script or static npm token is committed.
The claim packages are empty placeholders that contain only `package.json`, use version `0.0.0` and are published under dist-tag `next`.
`@mathwright/core@0.0.0` claims the `@mathwright` scope, and `mathwright@0.0.0` claims the unscoped name.
The platform packages and `@mathwright/wasm` do not need separate 0.0.0 claims because the scope is already owned.
The claim packages never become `latest`.

The manual staged flow is:
1. Run `npm login` and confirm `npm whoami`.
2. Stage `@mathwright/core@0.0.0` and `mathwright@0.0.0` with `npm stage publish --tag next --access public`.
3. Approve the staged entries with `npm stage approve <stage-id>` and complete the browser 2FA confirmation.
4. Confirm the empty packages with `npm view @mathwright/core@0.0.0 version` and `npm view mathwright@0.0.0 version`.

## Manual 0.1.0 bootstrap

The first real release is also manual because trusted publishing cannot be configured before a package exists.
Prepare all five native platform packages and `@mathwright/wasm` locally or from a temporary artifact-only CI workflow.
Build each foreign platform on a matching machine and place its `index.node` under `target/npm/<id>/index.node`, or run a temporary artifact-only workflow that builds the same matrix and uploads the packages without publishing.
Do not use the normal tagged `release.yml` flow for the manual 0.1.0 bootstrap.
Its npm build jobs are tied to a version tag, and the crate job would fail because crates.io already has an older 0.1.0 publication.
All five platform packages are required for the default 0.1.0 promotion because `tools/npm-promote.sh` verifies all eight packages.
Stage the release manifests with `tools/stage-npm.mjs` and check them with `tools/check-npm-stage.mjs` and `tools/check-npm-pack.mjs`.
Run the local checks, staging, approval, verification and promotion steps manually from a maintainer machine.

1. Build `@mathwright/core` and `@mathwright/wasm`, and collect `index.node` for all five platform packages.
2. Stage platform packages first, then `@mathwright/core`, `@mathwright/wasm` and the `mathwright` bridge with `npm stage publish --tag next --access public`.
3. Approve the staged platform packages, then core, wasm and the bridge in that order with `npm stage approve <stage-id>`.
4. Verify the installed registry packages with `tools/verify-npm-published.sh 0.1.0`.
5. Promote every package from `next` to `latest` with `tools/npm-promote.sh 0.1.0` and complete the browser 2FA confirmation if prompted.
6. Do not publish a static npm token to the repository or to GitHub Secrets.
7. Confirm `npm view @mathwright/core@0.1.0 version`, `npm view mathwright@0.1.0 version` and the other six package versions.

`npm stage publish` does not require 2FA and makes the version visible only after `npm stage approve`.
The approval step prompts for 2FA and may open the npm website in a browser.
If staged publishing is not enabled for the account and `npm publish` is required as a fallback, run plain `npm publish --tag next --access public` per package directory and confirm the OTP or browser prompt it opens.
For local bootstrap without provenance use `NPM_PROVENANCE=0 NPM_TAG=next tools/npm-publish.sh <package-dir>...`.
Re-running a failed staging or promotion script skips versions already published or already staged.
The regular `release.yml` workflow publishes future releases through npm trusted publishing with provenance.

## Configure trusted publishing

After the 0.1.0 packages exist, configure a trusted publisher for every one of the eight packages.
The npm CLI command for one package is:

```sh
npm trust github PACKAGE --repo Lipen/mathwright --file release.yml --env release --allow-publish --yes
```

Use these values for each package.
- GitHub owner: `Lipen`
- Repository: `mathwright`
- Workflow filename: `release.yml`
- Environment: `release`

The first `npm trust` call prompts for 2FA in the browser.
The npm website may offer a five-minute skip option so the remaining trust commands can finish without another prompt.
After the trust relationships exist, open every package's settings in the npm website and enable **Allow npm dist-tag**.
The npm CLI does not expose that separate permission yet, and the promotion from `next` to `latest` through OIDC fails without it.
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
