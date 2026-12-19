# Just recipes reference

The repository `Justfile` wraps common development commands.
Run `just --list` to see all recipes with descriptions and groups.

## Build

| Recipe | Command |
|---|---|
| `just build` | `cargo build --locked` |
| `just build-release` | `cargo build --locked --release` |
| `just clean` | `cargo clean` |

## Checks

| Recipe | Command |
|---|---|
| `just fmt` | `cargo fmt --all` |
| `just fmt-check` | `cargo fmt --all -- --check` |
| `just clippy` | `cargo clippy --locked --all-targets -- -D warnings` |
| `just clippy-viewer` | `cargo clippy --locked -p mathwright-viewer --all-targets -- -D warnings` |
| `just check-facade` | Check `mathwright` and `mathwright-agent` with `--no-default-features` |
| `just test` | `cargo test --locked` |
| `just doc` | `cargo doc --locked --no-deps` |
| `just deny` | `cargo deny check licenses bans sources` |
| `just check` | `fmt-check`, `clippy`, `check-facade`, `test`, `doc` and `deny` |
| `just check-all` | `check`, `clippy-viewer` and `pdf-smoke` |

## Render

| Recipe | Example |
|---|---|
| `just svg TEX [OUT] [FLAGS...]` | `just svg "f'(x)" /tmp/f.svg --display` |
| `just png TEX [OUT] [FLAGS...]` | `just png '\frac{a}{b}' /tmp/f.png --display --size 32` |
| `just pdf TEX [OUT] [FLAGS...]` | `just pdf '\sum_{i=1}^n i' /tmp/f.pdf --display` |
| `just mathml TEX [OUT] [FLAGS...]` | `just mathml 'E = mc^2' /tmp/f.mml` |
| `just pdf-smoke` | Render a sample formula to `target/pdf-smoke.pdf` and validate it with `qpdf` and `pdfinfo` when available |

The render recipes forward positional arguments through quoted shell variables.
TeX containing single quotes such as primes is safe without escaping.

## Corpus

| Recipe | Purpose |
|---|---|
| `just golden` | Check insta snapshots for Scene JSON and SVG |
| `just golden-update` | Rewrite insta snapshots |
| `just hash` | Print the aggregate postcard Scene hash |
| `just corpus` | Lay out the corpus in parallel |
| `just report` | Write `target/mathwright-report.html` |
| `just verify-font [FONT]` | Report `MATH` coverage for a font |
| `just subset-check CANDIDATE [REFERENCE]` | Compare candidate and reference fonts over the corpus |

## Web and desktop

| Recipe | Purpose |
|---|---|
| `just wasm-check` | Type-check WASM-only tests without launching a browser |
| `just web-build` | Build the browser WASM package with size-oriented release settings |
| `just web-size` | Build WASM and enforce raw and gzip size gates |
| `just web-stage` | Build WASM and stage the playground into `target/web-demo` with its fonts |
| `just docs-stage-playground` | Build WASM and stage the playground into `docs/assets/playground/` |
| `just web-demo [PORT]` | Stage and serve only `target/web-demo` under `uv` on a free loopback port, or an explicit port when given |
| `just viewer` | Run the desktop viewer |
| `just viewer-check` | Compile-check the desktop viewer |

## npm

| Recipe | Purpose |
|---|---|
| `just node-build` | Install Node dependencies and build the N-API addon with `@napi-rs/cli` |
| `just node-check` | Build the addon and run the declaration, smoke, metadata, staging and pack checks |
| `just npm-check` | Check the npm manifests, workspace versions and bridge surface without building |

## Publishing

| Recipe | Purpose |
|---|---|
| `just bump X.Y.Z` | Bump workspace versions, internal dependency versions, OHOS package versions, npm manifests, the bridge dependency and `Cargo.lock` |
| `just release --yes [VERSION]` | Run the full release flow, defaulting to the next minor version when `VERSION` is omitted |
| `just publish-dry-run` | Run `cargo publish --dry-run` for every publishable workspace crate |

`just release` requires a clean `master` worktree, `gh` authentication and Trusted Publishing configured for every crate.
It refuses to modify files, push or publish without `--yes`.
It promotes `CHANGELOG.md` `[Unreleased]` to the target version, runs `just check-all`, commits, pushes `master`, waits for CI, creates and pushes the version tag and waits for the release workflow.
Use `--dry-run` or `DRY_RUN=1` to validate without changing files or pushing, and `SKIP_CHECKS=1` only for local diagnostics.

## CI

| Recipe | Purpose |
|---|---|
| `just ci-run [REF]` | Trigger `ci.yml` on a ref, default `master` |
| `just ci` | Trigger CI on `master` and watch the new run |
| `just ci-runs` | List recent CI runs |
| `just ci-watch` | Watch the latest CI run with exit status |

## Docs

| Recipe | Purpose |
|---|---|
| `just docs-render-assets` | Regenerate the README showcase pairs and landing example SVGs from `docs/assets/formulas.tsv` |
| `just docs-check-assets` | Verify committed README and landing renders match the current layout |
| `just docs-build` | Stage the playground and build the Zensical site into `site/` in strict mode |
| `just docs-check` | Build docs, verify generated formula assets and validate all internal links |
| `just check-agent-examples` | Run documented agent CLI examples and validate published JSON schemas |
| `just docs-serve` | Serve docs on a free loopback port |
| `just docs` | Shortcut for `docs-serve` |

## FFI

| Recipe | Purpose |
|---|---|
| `just ffi-smoke` | Build the C ABI library, verify the generated headers and run the C smoke program on Linux |

## Formatting

Run `just --fmt --check` to verify Justfile formatting.
Run `just --fmt` to rewrite the Justfile with canonical spacing.
