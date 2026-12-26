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

# Run fast Rust and static checks.
[group('check')]
check:
    cargo fmt --all -- --check
    cargo fmt --manifest-path verification/kani/Cargo.toml -- --check
    cargo clippy --locked --all-targets -- -D warnings
    bash tools/check_rust_api.sh
    cargo test --locked
    cargo deny check licenses bans sources
    python3 tools/check-layout-determinism.py
    python3 tools/check-unsafe-boundaries.py
    python3 tools/check_versions.py
    python3 tools/check_ohos_dts.py
    python3 tools/publish_readmes.py --check
    bash tools/check-fuzz-targets.sh

# Check layout determinism, unsafe boundaries and README links.
[group('check')]
check-static:
    python3 tools/check-layout-determinism.py
    python3 tools/check-unsafe-boundaries.py
    python3 tools/publish_readmes.py --check

# Compile all cargo-fuzz targets without running libFuzzer.
[group('check')]
check-fuzz:
    bash tools/check-fuzz-targets.sh

# Run the explicit-state engine lifecycle and cache model checker.
[group('check')]
check-model:
    cargo test --locked -p mathwright-core --test handle_model

# Run the quick cargo-mutants baseline.
[group('check')]
mutation-quick:
    ./tools/run-mutation.sh quick

# Run the manual scoped cargo-mutants audit for input, IR and core.
[group('check')]
mutation-full:
    ./tools/run-mutation.sh full

# Run selected pure contract tests under Miri.
[group('check')]
miri:
    bash tools/check-miri.sh

# Run Kani bounded proofs for IR, input limits and C ABI limit probing.
[group('check')]
kani:
    cargo kani -p mathwright-ir
    cargo kani -p mathwright-input
    cargo kani --manifest-path verification/kani/Cargo.toml

# Run the release preflight: standard checks, viewer lint and PDF smoke.
[group('check')]
check-all: check
    cargo clippy --locked -p mathwright-viewer --all-targets -- -D warnings
    bash tools/pdf_smoke.sh

# Render TeX to SVG, PNG, PDF or MathML based on the output extension.
[group('render')]
[positional-arguments]
render tex out *flags:
    #!/usr/bin/env bash
    set -euo pipefail
    case "$2" in
        *.svg) flag=--svg ;;
        *.png) flag=--png ;;
        *.pdf) flag=--pdf ;;
        *.mml|*.mathml) flag=--mathml ;;
        *)
            echo "usage: just render TEX OUT.{svg,png,pdf,mml} [FLAGS...]" >&2
            exit 2
            ;;
    esac
    exec {{ cli }} render "$1" "$flag" "$2" "${@:3}"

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
    if ((raw > 2621440 || gz > 1048576)); then
        echo "wasm size gate failed: raw=$raw (max 2621440), gzip=$gz (max 1048576)" >&2
        exit 1
    fi
    cp crates/mathwright-wasm/element.js crates/mathwright-wasm/element.d.ts crates/mathwright-wasm/element-shared.js \
        crates/mathwright-wasm/ssr.js crates/mathwright-wasm/ssr.d.ts crates/mathwright-wasm/pkg/
    mkdir -p crates/mathwright-wasm/pkg/fonts
    cp fonts/latinmodern-math.otf fonts/GUST-FONT-LICENSE.txt crates/mathwright-wasm/pkg/fonts/

# Build WASM, stage and serve the standalone Playground on a free loopback port.
[group('web')]
playground port="0": web-build
    #!/usr/bin/env bash
    set -euo pipefail
    bash tools/stage_playground.sh target/playground
    exec python3 -u -m http.server {{ port }} --bind 127.0.0.1 --directory target/playground

# Serve raw internal development feature demos on a free loopback port.
[group('dev')]
[private]
dev-demos port="0": web-build
    #!/usr/bin/env bash
    set -euo pipefail
    bash tools/stage_dev_demos.sh target/dev-demos
    exec python3 -u -m http.server {{ port }} --bind 127.0.0.1 --directory target/dev-demos

# Build the Node addon and run all npm checks.
[group('npm')]
check-node:
    bash tools/check-node.sh

# Check npm versions and the bridge surface without building.
[group('npm')]
check-npm:
    sh tools/check-bridge-surface.sh
    node tools/check-npm.mjs

# Package the Linux prebuilt C ABI archive.
[group('c-abi')]
package-c-abi:
    RUSTFLAGS="-C link-arg=-Wl,-soname,libmathwright_ffi.so.1" cargo build --locked --release -p mathwright-ffi
    python3 tools/package_c_abi.py --platform linux-x64 --lib-dir target/release --out-dir dist/c-abi

# Check the packaged C ABI consumer through CMake and Meson.
[group('c-abi')]
check-c-abi:
    #!/usr/bin/env bash
    set -euo pipefail
    archive=$(ls -t dist/c-abi/mathwright-*-linux-x64.tar.gz | head -n1)
    python3 tools/check_c_abi_package.py "$archive" --meson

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
    python3 tools/publish_readmes.py --exec -- cargo publish --workspace --locked --dry-run --allow-dirty --exclude mathwright-viewer --exclude mathwright-node --exclude mathwright-mcp

# Trigger CI on master and watch the new run.
[group('ci')]
ci:
    tools/ci.sh

# Regenerate the README formula pairs and landing examples under website/assets/.
[group('docs')]
docs-render-assets:
    bash tools/render_docs_assets.sh
    python3 tools/render_readme_badges.py

# Verify the committed README and landing renders match the current layout.
[group('check')]
check-docs-assets:
    bash tools/render_docs_assets.sh --check
    python3 tools/render_readme_badges.py --check

# Build the Astro and Starlight website into website/dist/.
[group('docs')]
docs-build: web-build
    cd website && npm run build

# Build the documentation site and check assets, types, links, guards and browser pages.
[group('check')]
check-docs: check-docs-assets docs-build
    cd website && npm run check
    python3 tools/publish_readmes.py --check
    python3 tools/check_docs_versions.py
    python3 tools/check_llms.py
    python3 tools/check_site_links.py website/dist
    python3 tools/check_i18n.py
    cd website && npm run check:browser

# Build WASM and run the web component and SSR browser contract.
[group('check')]
check-element: web-build
    cd website && npm run check:element

# Run documented agent CLI examples and validate published schemas.
[group('check')]
check-agent-examples:
    cargo build --locked -q -p mathwright-cli
    python3 tools/check_agent_examples.py target/debug/mathwright

# Serve the documentation site on a free loopback port, replacing a background dev server.
[group('docs')]
docs: web-build
    #!/usr/bin/env bash
    set -euo pipefail
    cd website
    npx astro dev stop >/dev/null 2>&1 || true
    npm run dev

# Run the desktop viewer.
[group('desktop')]
viewer:
    cargo run --locked -p mathwright-viewer
