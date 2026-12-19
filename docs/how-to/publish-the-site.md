# How to publish the documentation site

The documentation site is built with Zensical and published to GitHub Pages by the `deploy` job in `.github/workflows/ci.yml`.
The job runs on pushes to `master` and on manual `workflow_dispatch` runs from `master`, and only after all CI jobs pass.
Pull request runs execute the CI jobs without the `deploy` job.

## One-time repository setup

Open the repository settings and go to `Pages`.
Set the source to `GitHub Actions`.
The workflow uses the `github-pages` environment and the built-in `GITHUB_TOKEN` with `pages: write` and `id-token: write` permissions.

## Site URL and base path

`zensical.toml` contains a default `site_url` of `https://lipen.github.io/mathwright/`.
The deploy job rewrites `site_url` from `GITHUB_REPOSITORY` before building.
It produces `https://<owner>.github.io/<repo>/` for project sites and `https://<owner>.github.io/` for the special `<owner>.github.io` repository.
Update the local default when the repository moves or gets a custom domain.

Zensical emits relative links between pages and assets.
The 404 page uses the project base path from `site_url`, so it finds assets when GitHub Pages serves it from any depth.
The sitemap uses absolute URLs from the same `site_url`.

## Build and check locally

```sh
just docs-check
```

The recipe builds the WASM package, stages the browser playground into `docs/assets/playground/`, builds the site in strict mode into `site/` and runs `tools/check_site_links.py` over every HTML page.
The link checker reads `site_url` to resolve root-relative links that include the project base path.

```sh
just docs-serve
```

The serve recipe uses `dev_addr = "127.0.0.1:0"` and prints the selected loopback URL.
Pass an explicit port with `just docs-serve 8765` when needed.

## Deploy job steps

1. Wait for `lint`, `test`, `ffi`, `golden`, `pdf`, `docs`, `viewer`, `ohos`, `wasm`, `node` and `scene-hash`.
2. Check out the repository and install `uv`.
3. Download the `wasm-pkg` artifact produced by the `wasm` job into `crates/mathwright-wasm/pkg`.
4. Stage the playground into `docs/assets/playground/` with `tools/stage_playground.sh`.
5. Configure GitHub Pages with `actions/configure-pages`.
6. Build the site with `uvx --from 'zensical==0.1.7' zensical build --clean --strict`.
7. Check links with `uv run --no-project python tools/check_site_links.py site`.
8. Upload the `site` directory with `actions/upload-pages-artifact`.
9. Deploy with `actions/deploy-pages` inside the `github-pages` environment.

The deploy job uses the `pages` concurrency group with `cancel-in-progress: false` so deployments that reach GitHub Pages are serialized.
The workflow-level `ci-${{ github.ref }}` group cancels superseded runs on the same ref, so rapid pushes keep only the latest run.

## Link checker

```sh
uv run --no-project python tools/check_site_links.py site
```

The checker scans every `*.html` file under the given directory.
It resolves relative links against the page and root-relative links against the site root after stripping the configured base path.
It ignores external URLs, fragment-only links and `mailto:`, `tel:`, `data:` and `javascript:` URLs.

Point it at explicit files when needed.

```sh
uv run --no-project python tools/check_site_links.py site/index.html site/404.html
```

## Manual deployment

Use the `Run workflow` button on the GitHub Actions page with branch `master` to trigger CI and deployment on demand.
The same workflow runs every check before the deploy job starts.

The same trigger is available from the GitHub CLI.

```sh
gh workflow run ci.yml --ref master
gh run list --workflow ci.yml --limit 5
gh run watch <run-id> --exit-status
```

Short Just recipes wrap the same commands.

```sh
just ci-run          # trigger CI on master
just ci              # trigger CI on master and watch the new run
just ci-runs         # list recent runs
just ci-watch        # watch the latest run with exit status
```

## Troubleshooting

- A `Pages` deployment error means the repository Pages source is not set to `GitHub Actions`.
- A skipped `deploy` job on a manual run means the selected ref is not `master`.
- Broken root-relative links on a project site usually mean `site_url` is missing the repository base path.
- A missing `index.html` in a directory link means the Markdown page was excluded or moved without updating navigation.
- A missing `assets/playground/` page means the `docs` or `deploy` job did not download the `wasm-pkg` artifact before staging.
- Local `just docs-check` failures should be fixed before pushing because the same command runs in CI.
