# Mathwright developer commands.

cli := "cargo run --locked -q -p mathwright-cli --"

# List available recipes.
[default]
default:
    @just --list

# Format Rust sources.
[group('check')]
fmt:
    cargo fmt --all

# Run the standard non-GUI checks.
[group('check')]
check:
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo check --locked -p mathwright --no-default-features
    cargo check --locked -p mathwright-agent --no-default-features
    cargo test --locked
    cargo doc --locked --no-deps
    cargo deny check licenses bans sources

# Run every local check including the viewer and PDF smoke.
[group('check')]
check-all: check
    #!/usr/bin/env bash
    set -euo pipefail
    cargo clippy --locked -p mathwright-viewer --all-targets -- -D warnings
    {{ cli }} render '\frac{a+b}{c} = \sqrt{x^2}' --display --size 32 --pdf target/pdf-smoke.pdf
    if command -v qpdf >/dev/null 2>&1; then
        qpdf --check target/pdf-smoke.pdf
    else
        echo "qpdf not found, skipped structural check"
    fi
    if command -v pdfinfo >/dev/null 2>&1; then
        pdfinfo target/pdf-smoke.pdf | grep -q 'Pages:           1'
    else
        echo "pdfinfo not found, skipped page count check"
    fi

# Render TeX to SVG.
[group('render')]
[positional-arguments]
svg tex out="formula.svg" *flags:
    #!/usr/bin/env bash
    set -euo pipefail
    exec {{ cli }} render "$1" --svg "$2" "${@:3}"

# Render TeX to vector PDF.
[group('render')]
[positional-arguments]
pdf tex out="formula.pdf" *flags:
    #!/usr/bin/env bash
    set -euo pipefail
    exec {{ cli }} render "$1" --pdf "$2" "${@:3}"

# Run the corpus golden snapshots.
[group('corpus')]
golden:
    {{ cli }} golden

# Update corpus golden snapshots.
[group('corpus')]
golden-update:
    {{ cli }} golden --update

# Generate the HTML corpus report.
[group('corpus')]
report:
    {{ cli }} report --out target/mathwright-report.html

# Build the browser WASM package and enforce CI size gates.
[group('web')]
web-build:
    #!/usr/bin/env bash
    set -euo pipefail
    CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
    wasm="crates/mathwright-wasm/pkg/mathwright_wasm_bg.wasm"
    raw=$(stat -c%s "$wasm")
    gz=$(gzip -c "$wasm" | wc -c | tr -d ' ')
    echo "raw=$raw gzip=$gz"
    test "$raw" -le 2621440
    test "$gz" -le 819200

# Stage the playground with its WASM package and fonts under target/web-demo.
[group('web')]
web-stage: web-build
    bash tools/stage_playground.sh target/web-demo

# Stage and serve only target/web-demo on a free loopback port.
[group('web')]
web-demo port="0": web-stage
    uv run --no-project python -u -m http.server {{ port }} --bind 127.0.0.1 --directory target/web-demo

# Build the Node addon and run all npm checks.
[group('npm')]
node-check:
    cd crates/mathwright-node && npm ci --no-audit --no-fund && npm run build
    node tools/check-node-dts.mjs
    node crates/mathwright-node/test/smoke.cjs crates/mathwright-node/mathwright.linux-x64-gnu.node fonts/latinmodern-math.otf
    sh tools/check-bridge-surface.sh
    node tools/check-npm.mjs
    node tools/stage-npm.mjs core target/npm/core --release
    node tools/stage-npm.mjs platform linux-x64-gnu crates/mathwright-node/mathwright.linux-x64-gnu.node target/npm/linux-x64-gnu
    node tools/check-npm-stage.mjs --core target/npm/core --platform linux-x64-gnu=target/npm/linux-x64-gnu
    node tools/check-npm-pack.mjs crates/mathwright-node index.js,index.d.ts,binding.cjs,README.md,package.json
    node tools/check-npm-pack.mjs target/npm/core index.js,index.d.ts,binding.cjs,README.md,package.json
    node tools/check-npm-pack.mjs target/npm/linux-x64-gnu index.node,package.json
    node tools/check-npm-pack.mjs packaging/npm-bridge index.js,index.d.ts,README.md,package.json
    node --check crates/mathwright-node/index.js

# Check npm versions and the bridge surface without building.
[group('npm')]
npm-check:
    sh tools/check-bridge-surface.sh
    node tools/check-npm.mjs

# Bump workspace versions, internal dependency versions and Cargo.lock.
[group('publish')]
[positional-arguments]
bump version:
    #!/usr/bin/env bash
    set -euo pipefail
    exec tools/bump.sh "$1"

# Run a full release after --yes: bump, update changelog, commit, push, wait for CI, tag and publish.
[group('publish')]
[positional-arguments]
release *args:
    #!/usr/bin/env bash
    set -euo pipefail
    exec tools/release.sh "$@"

# Verify that every publishable crate passes cargo publish dry-run.
[group('publish')]
publish-dry-run:
    cargo publish --workspace --locked --dry-run --exclude mathwright-viewer --exclude mathwright-node --exclude mathwright-mcp

# Trigger CI on master and watch the new run.
[group('ci')]
ci:
    tools/ci.sh

# Regenerate the README formula pairs and landing examples under docs/assets/.
[group('docs')]
docs-render-assets:
    bash tools/render_docs_assets.sh

# Verify the committed README and landing renders match the current layout.
[group('docs')]
docs-check-assets:
    bash tools/render_docs_assets.sh --check

# Stage the playground and build the Zensical documentation site into site/.
[group('docs')]
docs-build: web-build
    bash tools/stage_playground.sh docs/assets/playground
    uvx --from 'zensical==0.1.7' zensical build --clean --strict

# Build the documentation site and check assets and internal links.
[group('docs')]
docs-check: docs-check-assets docs-build
    uv run --no-project python tools/check_site_links.py site

# Run the documented agent workflow examples and validate published schemas.
[group('docs')]
check-agent-examples:
    cargo build --locked -q -p mathwright-cli
    uv run --no-project python tools/check_agent_examples.py target/debug/mathwright

# Stage the playground and serve the documentation site on a free loopback port.
[group('docs')]
docs-serve: web-build
    bash tools/stage_playground.sh docs/assets/playground
    uvx --from 'zensical==0.1.7' zensical serve --dev-addr 127.0.0.1:0

# Run the desktop viewer.
[group('desktop')]
viewer:
    cargo run --locked -p mathwright-viewer
