---
title: "Just recipes reference"
description: "The repository Justfile wraps the common development workflows."
---

The repository `Justfile` wraps the common development workflows.
Run `just --list` to see all recipes with descriptions and groups.

## Checks

| Recipe | Command |
|---|---|
| `just fmt` | `cargo fmt --all` |
| `just check` | Format check, clippy, facade checks, tests, rustdoc, `cargo deny`, static guards and fuzz target compilation |
| `just check-all` | Release preflight: `check`, desktop viewer clippy and PDF smoke validation |
| `just static-guards` | Reject libm calls in layout, `unsafe` outside allowed crates and invalid README publication links |
| `just fuzz-check` | Compile every fuzz target without running libFuzzer |
| `just model-check` | Run the Stateright lifecycle, cache and Scene snapshot model |
| `just mutation-quick` | Run the fast `mathwright-ir` diagnostics mutation baseline |
| `just mutation-full` | Run the manual scoped input, IR and core mutation audit |
| `just miri` | Run selected pure contract tests under Miri |
| `just kani` | Run Kani proofs for IR spans, input byte limits and FFI limit probing |

## Render

| Recipe | Example |
|---|---|
| `just render TEX OUT [FLAGS...]` | `just render '\frac{a}{b}' /tmp/f.svg --display` |

The render recipe chooses `--svg`, `--png`, `--pdf` or `--mathml` from `.svg`, `.png`, `.pdf`, `.mml` or `.mathml` output extensions.
It forwards positional arguments through quoted shell variables, so TeX containing single quotes such as primes is safe without escaping.

## Corpus

| Recipe | Purpose |
|---|---|
| `just golden` | Check insta snapshots for Scene JSON and SVG |
| `just golden-update` | Rewrite insta snapshots |
| `just report` | Write `target/mathwright-report.html` |

## Web and desktop

| Recipe | Purpose |
|---|---|
| `just web-build` | Build the browser WASM package and enforce raw and gzip size gates |
| `just web-stage` | Build WASM and stage the playground into `target/web-demo` with its fonts |
| `just web-demo [PORT]` | Stage and serve only `target/web-demo` with `python3` on a free loopback port, or an explicit port when given |
| `just examples [PORT]` | Build WASM, stage the internal feature micro-demo catalog into `target/examples` and serve it on a free loopback port |
| `just viewer` | Run the desktop viewer |

## npm

| Recipe | Purpose |
|---|---|
| `just node-check` | Install dependencies, build the N-API addon and run declaration, smoke, metadata, staging and pack checks |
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
| `just ci` | Trigger `ci.yml` on `master` and watch the new run |

Use `gh workflow run`, `gh run list` and `gh run watch` directly for other refs or one-off queries.

## Docs

| Recipe | Purpose |
|---|---|
| `just docs-render-assets` | Regenerate the README showcase pairs and landing example SVGs from `website/assets/formulas.tsv` |
| `just docs-check-assets` | Verify committed README and landing renders match the current layout |
| `just docs-build` | Build the Astro and Starlight site into `website/dist/` |
| `just docs-check` | Check assets, types, build output, documented versions, LLM links, internal links, anchors, all README publication URLs, schema `$id` targets and bilingual page parity |
| `just check-agent-examples` | Run documented agent CLI examples and validate published JSON schemas |
| `just docs` | Serve the Astro documentation site on a free loopback port, replacing a background dev server |

## Formatting

Run `just --fmt --check` to verify Justfile formatting.
Run `just --fmt` to rewrite the Justfile with canonical spacing.
