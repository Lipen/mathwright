---
title: "How to publish the documentation site"
description: "Build the Astro documentation site locally and publish the static output to GitHub Pages."
---

The documentation site lives in `website/` and is built with Astro and Starlight. `website/scripts/stage-local.mjs` stages the Playground, fonts and formula assets into `website/public/` before dev and build. `npm run build` writes the static site, Pagefind search index and sitemap into `website/dist/`.

The `docs` job in `.github/workflows/ci.yml` builds and checks the site, then uploads `website/dist/` as the `mathwright-docs` artifact.
The `deploy` job downloads that artifact and publishes it with the official GitHub Pages actions.

## One-time repository setup

Open the repository settings and go to `Pages`.
Set the source to `GitHub Actions`.
The workflow uses the `github-pages` environment and the built-in `GITHUB_TOKEN` with `pages: write` and `id-token: write` permissions.

## Site URL and base path

`website/astro.config.mjs` reads `SITE_BASE`, defaulting to `/mathwright/`, and `SITE_URL`, defaulting to `https://lipen.github.io`.
The built site uses that base path for pages, Playground assets and generated links.
Update the defaults when the repository moves or gets a custom domain.
The same configuration keeps redirects from the pre-migration `/how-to`, `/reference`, `/explanation`, `/tutorials` and `/examples` routes to their `/docs/` locations.
Staging also keeps JSON schema copies under both `/docs/reference/schemas/` and `/reference/schemas/` for older consumers.

## Build and check locally

```sh
cd website
npm ci
npm run dev
```

`npm run dev` runs `predev` staging, binds `127.0.0.1`, chooses a free loopback port and prints the URL to open.
For a stable address, stage local assets and run Astro directly with `npm run stage && npx astro dev --host 127.0.0.1 --port 8765`.

```sh
cd website
npm run check
npm run build
npm run preview
```

`npm run check` validates Astro and TypeScript sources. `npm run build` stages local assets, builds every English and Russian route into `website/dist/` and generates the Pagefind search index. `npm run preview` serves the production build locally.
From the repository root, `just docs` builds WASM and starts the dev server, while `just docs-preview` builds the site and serves `website/dist/` on a free loopback port.
Stop a background preview server with `cd website && npx astro preview stop`.

## Docs and deploy job steps

The `docs` job waits for the lightweight `wasm-pkg` build and then:

1. Checks out the repository and installs Node.js 24.
2. Downloads the `wasm-pkg` artifact produced by the `wasm-pkg` job into `crates/mathwright-wasm/pkg`.
3. Installs website dependencies and Playwright Chromium.
4. Stamps `SITE_URL` and `SITE_BASE` from `GITHUB_REPOSITORY`.
5. Runs `npm run check`, `npm run build`, README/schema/llms/link checks, bilingual parity checks and browser checks.
6. Uploads `website/dist/` as the `mathwright-docs` artifact.

The `deploy` job waits for the fast `lint`, `test`, `golden` and `docs` jobs, downloads `mathwright-docs`, uploads it with `actions/upload-pages-artifact` and deploys with `actions/deploy-pages` inside the `github-pages` environment.

Push and pull-request CI stays fast: formatting, clippy, Linux tests, golden checks, the lightweight WASM package, documentation checks and deployment on `master`.
Cross-OS tests, C ABI smoke, JVM, Apple, Android build, PDF, viewer, OpenHarmony, Node, full WASM smoke, quick mutation, fuzz smoke, Miri and Kani live in `.github/workflows/nightly.yml`, which runs on schedule and on manual dispatch.
The weekly and manual Android emulator smoke lives in `.github/workflows/android-emulator.yml`, and the manual full mutation audit lives in `.github/workflows/mutation-full.yml`.
Rust jobs share `.github/actions/rust-cache`: `Swatinem/rust-cache@v2` with `cache-on-failure: true`, master-only cache saves and sccache for native jobs so PRs reuse master caches instead of thrashing the repository cache budget.

The `pages` concurrency group keeps deployments serialized, while the workflow-level concurrency group cancels superseded runs on the same ref.

## Link checker

```sh
python3 tools/check_site_links.py website/dist
python3 tools/check_i18n.py
```

The link checker reads `SITE_BASE` or `website/astro.config.mjs`, scans every HTML page, resolves relative and base-relative links, verifies fragments and README publication URLs, and skips external schemes.
The bilingual checker verifies that every English documentation page has a matching Russian page with title and description metadata.
`just check-docs` runs the Playwright browser checks and covers desktop and mobile layouts, theme and language controls, Playground header and localization, redirects and legacy schema URLs. Install Chromium once with `npx playwright install chromium` inside `website/`.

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
