---
title: "How to publish the documentation site"
description: "Build the Astro documentation site locally and publish the static output to GitHub Pages."
---

The documentation site lives in `website/` and is built with Astro and Starlight.
`website/scripts/stage-local.mjs` stages the Playground, fonts and formula assets into `website/public/` before dev and build.
`npm run build` writes the static site, Pagefind search index and sitemap into `website/dist/`.

CI and Justfile migration to this build is pending visual review.
Until that switch lands, the existing `.github/workflows/ci.yml` deploy job still publishes the legacy Zensical site.

## One-time repository setup

Open the repository settings and go to `Pages`.
Set the source to `GitHub Actions`.
The workflow uses the `github-pages` environment and the built-in `GITHUB_TOKEN` with `pages: write` and `id-token: write` permissions.

## Site URL and base path

`website/astro.config.mjs` reads `SITE_BASE`, defaulting to `/mathwright/`, and `SITE_URL`, defaulting to `https://lipen.github.io`.
The built site uses that base path for pages, Playground assets and generated links.
Update the defaults when the repository moves or gets a custom domain.

## Build and check locally

```sh
cd website
npm ci
npm run dev
```

`npm run dev` runs `predev` staging, binds `127.0.0.1`, chooses a free loopback port and prints the URL to open.
Pass an explicit port with `npm run dev -- --port 8765` when you need a stable address.

```sh
cd website
npm run check
npm run build
npm run preview
```

`npm run check` validates Astro and TypeScript sources.
`npm run build` stages local assets, builds every English and Russian route into `website/dist/` and generates the Pagefind search index.
`npm run preview` serves the production build locally.

## Target deploy job steps

Once the CI migration lands, the deploy job will:

1. Wait for the existing lint, test, FFI, golden, PDF, viewer, OHOS, WASM, Node and scene-hash jobs.
2. Check out the repository and install Node.js 24.
3. Download the `wasm-pkg` artifact produced by the WASM job into `crates/mathwright-wasm/pkg`.
4. Run `npm ci` and `npm run build` inside `website/`.
5. Upload `website/dist/` with `actions/upload-pages-artifact`.
6. Deploy with `actions/deploy-pages` inside the `github-pages` environment.

The `pages` concurrency group keeps deployments serialized, while the workflow-level concurrency group cancels superseded runs on the same ref.

## Manual deployment

Use the `Run workflow` button on the GitHub Actions page with branch `master` to trigger CI and deployment on demand.
The same trigger is available from the GitHub CLI.

```sh
gh workflow run ci.yml --ref master
gh run list --workflow ci.yml --limit 5
gh run watch <run-id> --exit-status
```

`just ci` triggers CI on `master` and watches the new run.

## Troubleshooting

- A `Pages` deployment error means the repository Pages source is not set to `GitHub Actions`.
- A skipped `deploy` job on a manual run means the selected ref is not `master`.
- Broken links on a project site usually mean the base path in `astro.config.mjs` does not match the repository path.
- A missing Playground page means `website/public/playground/` was not staged before the build.
- Search unavailable in development is expected: Pagefind indexes the static output during `npm run build`.
