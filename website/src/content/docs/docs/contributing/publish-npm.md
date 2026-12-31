---
title: "Publish npm packages"
description: "Mathwright publishes eight npm packages."
---

Mathwright publishes eight npm packages.
- `@mathwright/core`
- `@mathwright/core-linux-x64-gnu`
- `@mathwright/core-linux-arm64-gnu`
- `@mathwright/core-darwin-x64`
- `@mathwright/core-darwin-arm64`
- `@mathwright/core-win32-x64-msvc`
- `@mathwright/wasm`
- `mathwright`

`@mathwright/core` is the canonical Node.js package and declares the five platform packages as exact `optionalDependencies` in its release manifest.
The `@mathwright` packages belong to the `mathwright` npm organization.
The unscoped `mathwright` package is only a bridge that re-exports every `@mathwright/core` export line by line. `@mathwright/wasm` contains the generated browser WASM files, the slim engine, the element and SSR helpers, the bundled Latin Modern Math font and licenses.
The workspace version in `Cargo.toml` is the single source of truth for every npm package version.

## Preflight

Run the local metadata and staging gates before a release.

```sh
just check-node
just check-npm
```

`just check-node` runs `npm ci`, builds the N-API addon with `@napi-rs/cli`, checks `binding.d.ts` against `index.d.ts`, runs the Node smoke test, verifies the bridge surface and validates npm metadata. `just check-npm` checks the bridge exporter names, exact dependency pins and lockfile version without downloading dependencies.
The nightly workflow runs the same checks plus staged `npm pack --dry-run` checks for `@mathwright/core`, the Linux x64 platform package, the bridge and `@mathwright/wasm`.
The release workflow also builds all five platform packages and validates the full staged set before publishing.

## Configure trusted publishing

After the eight packages exist on npm, configure a trusted publisher for every one of them.
The npm CLI command for one package is:

```sh
npm trust github PACKAGE --repo Lipen/mathwright --file release.yml \
  --env release --allow-publish --yes
```

Use these values for each package.
- GitHub owner: `Lipen`
- Repository: `mathwright`
- Workflow filename: `release.yml`
- Environment: `release`

The first `npm trust` call prompts for 2FA in the browser.
The npm website may offer a five-minute skip option so the remaining trust commands can finish without another prompt.
After the trust relationships exist, open every package's settings in the npm website and enable **Allow npm dist-tag**.
The npm website owns that separate permission, and the promotion from `next` to `latest` through OIDC requires it.
The release workflows use Node 24.0 and install npm 11.21.0 for dist-tag trusted publishing.
The publish jobs must not use `actions/setup-node` with `registry-url`, because that writes an auth token and prevents the OIDC exchange.

## Releases

Releases dispatch the normal `release.yml` workflow from `master` after `just release --yes` prepares the version.
The tag `vX.Y.Z` and GitHub Release are created only after npm publication, verification and promotion succeed.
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

See [Platform adapters](../../explanation/platform-adapters/) for the target matrix and [Surfaces reference](../../reference/surfaces/) for the Node API.
