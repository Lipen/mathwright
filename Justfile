# Mathwright developer commands.

cli := "cargo run --locked -q -p mathwright-cli --"

# List available recipes.
[default]
default:
    @just --list

# Build the workspace debug artifacts.
[group('build')]
build:
    cargo build --locked

# Build the workspace release artifacts.
[group('build')]
build-release:
    cargo build --locked --release

# Format Rust sources.
[group('check')]
fmt:
    cargo fmt --all

# Verify formatting without rewriting files.
[group('check')]
fmt-check:
    cargo fmt --all -- --check

# Lint default workspace members.
[group('check')]
clippy:
    cargo clippy --locked --all-targets -- -D warnings

# Lint the desktop viewer separately.
[group('check')]
clippy-viewer:
    cargo clippy --locked -p mathwright-viewer --all-targets -- -D warnings

# Check backend-independent facade and agent crates.
[group('check')]
check-facade:
    cargo check --locked -p mathwright --no-default-features
    cargo check --locked -p mathwright-agent --no-default-features

# Run workspace tests.
[group('check')]
test:
    cargo test --locked

# Build documentation without dependencies.
[group('check')]
doc:
    cargo doc --locked --no-deps

# Check dependency licenses, bans and sources.
[group('check')]
deny:
    cargo deny check licenses bans sources

# Run the standard non-GUI checks.
[group('check')]
check: fmt-check clippy check-facade test doc deny

# Run every local check including the viewer and PDF smoke.
[group('check')]
check-all: check clippy-viewer pdf-smoke
    @echo "all checks passed"

# Render TeX to SVG.
[group('render')]
[positional-arguments]
svg tex out="formula.svg" *flags:
    #!/usr/bin/env bash
    set -euo pipefail
    exec {{ cli }} render "$1" --svg "$2" "${@:3}"

# Render TeX to PNG.
[group('render')]
[positional-arguments]
png tex out="formula.png" *flags:
    #!/usr/bin/env bash
    set -euo pipefail
    exec {{ cli }} render "$1" --png "$2" "${@:3}"

# Render TeX to vector PDF.
[group('render')]
[positional-arguments]
pdf tex out="formula.pdf" *flags:
    #!/usr/bin/env bash
    set -euo pipefail
    exec {{ cli }} render "$1" --pdf "$2" "${@:3}"

# Render TeX to MathML.
[group('render')]
[positional-arguments]
mathml tex out="formula.mml" *flags:
    #!/usr/bin/env bash
    set -euo pipefail
    exec {{ cli }} render "$1" --mathml "$2" "${@:3}"

# Render a sample formula to PDF and validate it with qpdf.
[group('render')]
pdf-smoke:
    #!/usr/bin/env bash
    set -euo pipefail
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

# Run the corpus golden snapshots.
[group('corpus')]
golden:
    {{ cli }} golden

# Update corpus golden snapshots.
[group('corpus')]
golden-update:
    {{ cli }} golden --update

# Print the aggregate postcard Scene hash.
[group('corpus')]
hash:
    {{ cli }} golden --hash

# Lay out the corpus in parallel.
[group('corpus')]
corpus:
    {{ cli }} corpus --parallel

# Generate the HTML corpus report.
[group('corpus')]
report:
    {{ cli }} report --out target/mathwright-report.html

# Report MATH table coverage for a font.
[group('corpus')]
verify-font font="fonts/latinmodern-math.otf":
    {{ cli }} verify-font '{{ font }}'

# Compare a subset font against a reference over the corpus.
[group('corpus')]
subset-check candidate reference="fonts/latinmodern-math.otf":
    {{ cli }} verify-font '{{ candidate }}' --corpus tests/corpus --reference '{{ reference }}'

# Type-check WASM-only tests without launching a browser.
[group('web')]
wasm-check:
    cargo check --locked --target wasm32-unknown-unknown --tests -p mathwright-wasm

# Build the browser WASM package.
[group('web')]
web-build:
    CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg

# Build the WASM package and enforce CI size gates.
[group('web')]
web-size: web-build
    #!/usr/bin/env bash
    set -euo pipefail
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

# Build the Node addon with @napi-rs/cli and generate binding.cjs and binding.d.ts.
[group('npm')]
node-build:
    cd crates/mathwright-node && npm ci --no-audit --no-fund && npm run build

# Run the Node addon smoke, declaration drift, metadata, staging and pack checks.
[group('npm')]
node-check: node-build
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

# Trigger the CI workflow on a branch.
[group('ci')]
ci-run ref="master":
    gh workflow run ci.yml --ref '{{ ref }}'

# Trigger CI on master and watch the new run.
[group('ci')]
ci:
    tools/ci.sh

# List recent CI runs.
[group('ci')]
ci-runs:
    gh run list --workflow ci.yml --limit 10

# Watch the latest CI run.
[group('ci')]
ci-watch:
    gh run watch "$(gh run list --workflow ci.yml --limit 1 --json databaseId --jq '.[0].databaseId')" --exit-status

# Stage the browser playground assets inside the documentation tree.
[group('docs')]
docs-stage-playground: web-build
    bash tools/stage_playground.sh docs/assets/playground

# Regenerate the README formula pairs and landing examples under docs/assets/.
[group('docs')]
docs-render-assets:
    bash tools/render_docs_assets.sh

# Verify the committed README and landing renders match the current layout.
[group('docs')]
docs-check-assets:
    bash tools/render_docs_assets.sh --check

# Build the Zensical documentation site into site/.
[group('docs')]
docs-build: docs-stage-playground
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

# Serve the documentation site on a free loopback port.
[group('docs')]
docs-serve: docs-stage-playground
    uvx --from 'zensical==0.1.7' zensical serve --dev-addr 127.0.0.1:0

# Build and serve the documentation site.
[group('docs')]
docs: docs-serve

# Run the desktop viewer.
[group('desktop')]
viewer:
    cargo run --locked -p mathwright-viewer

# Compile-check the desktop viewer.
[group('desktop')]
viewer-check:
    cargo check --locked -p mathwright-viewer --all-targets

# Build the C ABI library and run the C smoke program on Linux.
[group('ffi')]
ffi-smoke:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build --locked -p mathwright-ffi
    git diff --exit-code include/mathwright.h crates/mathwright-ffi/include/mathwright.h
    cc -std=gnu11 -Wall -Wextra -I include ffi-tests/main.c \
      -L target/debug -lmathwright_ffi -Wl,-rpath,"$PWD/target/debug" \
      -lm -ldl -lpthread -o target/ffi-smoke
    ./target/ffi-smoke fonts/latinmodern-math.otf > /dev/null

# Remove build artifacts.
[group('build')]
clean:
    cargo clean
