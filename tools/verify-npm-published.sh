#!/bin/sh
# Install the published npm packages from the registry in a clean directory and
# verify the native surface, bridge module systems and WASM tarball files.
#
#   verify-npm-published.sh <version>
#
# Exit codes: 0 verified, 1 check failed, 2 bad input.
set -eu

usage() {
  echo "usage: verify-npm-published.sh <version>"
  echo "  installs @mathwright/core, @mathwright/wasm and mathwright from npm"
}
usage_err() { usage >&2; exit 2; }
case "${1:-}" in
  -h|--help) usage; exit 0 ;;
esac
[ "$#" -eq 1 ] || usage_err
version="$1"
case "$version" in ''|*[!A-Za-z0-9._-]*) usage_err ;; esac

repo="$(cd "$(dirname "$0")/.." && pwd)"
font="$repo/fonts/latinmodern-math.otf"
[ -f "$font" ] || { echo "verify-npm-published: missing $font" >&2; exit 1; }
probe="$repo/tools/registry-probe.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

platform_id() {
  os="$(uname -s)"
  arch="$(uname -m)"
  case "$os/$arch" in
    Linux/x86_64) echo "linux-x64-gnu" ;;
    Linux/aarch64|Linux/arm64) echo "linux-arm64-gnu" ;;
    Darwin/x86_64) echo "darwin-x64" ;;
    Darwin/arm64) echo "darwin-arm64" ;;
    *) echo "" ;;
  esac
}

tarball_url() {
  case "$1" in
    @*/*)
      scope="${1%%/*}"
      leaf="${1#*/}"
      printf 'https://registry.npmjs.org/%s/%s/-/%s-%s.tgz' "$scope" "$leaf" "$leaf" "$version"
      ;;
    *)
      printf 'https://registry.npmjs.org/%s/-/%s-%s.tgz' "$1" "$1" "$version"
      ;;
  esac
}

wait_visible() {
  name="$1"
  url="$(tarball_url "$name")"
  try=1
  limit="${VERIFY_WAIT_ATTEMPTS:-90}"
  pause="${VERIFY_WAIT_SECONDS:-10}"
  while [ "$try" -le "$limit" ]; do
    visible_version="$(npm view "$name@$version" version 2>/dev/null || true)"
    if "$probe" npm "$name" "$version" >/dev/null 2>&1 \
      && curl -fsSIL --max-time 10 "$url" >/dev/null 2>&1 \
      && [ "$visible_version" = "$version" ]; then
      return 0
    fi
    if [ "$try" -eq "$limit" ]; then
      echo "verify-npm-published: $name@$version is not visible after $limit polls" >&2
      return 1
    fi
    sleep "$pause"
    try=$((try + 1))
  done
}

platform="$(platform_id)"
if [ -n "$platform" ]; then
  wait_visible "@mathwright/core-$platform"
fi
wait_visible "@mathwright/core"
wait_visible "@mathwright/wasm"
wait_visible "mathwright"

cd "$tmp"
printf '%s\n' '{"name":"mathwright-npm-consumer","private":true}' > package.json
npm install --no-package-lock --no-save --no-audit --no-fund \
  "@mathwright/core@$version" \
  "@mathwright/wasm@$version" \
  "mathwright@$version"

FONT="$font" VERSION="$version" PLATFORM="$platform" node <<'EOF'
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');

const version = process.env.VERSION;
const fontPath = process.env.FONT;
const core = require('@mathwright/core');
const bridge = require('mathwright');

assert.equal(core.version(), version, 'core version');
assert.equal(core.abiVersion(), 1, 'core ABI version');
assert.equal(bridge.version(), version, 'bridge version');
assert.equal(bridge.abiVersion(), 1, 'bridge ABI version');
assert.equal(typeof bridge.MathwrightEngine, 'function', 'bridge class');

const coreDir = path.dirname(require.resolve('@mathwright/core'));
const dts = fs.readFileSync(path.join(coreDir, 'index.d.ts'), 'utf8');
const declaredMethods = [...dts.matchAll(/^\s{2}([A-Za-z_$][A-Za-z0-9_$]*)\s*\(/gm)]
  .map((match) => match[1])
  .filter((name) => name !== 'constructor');
const proto = core.MathwrightEngine.prototype;
const missingMethods = declaredMethods.filter((name) => typeof proto[name] !== 'function');
assert.deepEqual(missingMethods, [], 'index.d.ts methods resolve on MathwrightEngine');

const engine = new core.MathwrightEngine({ cacheEntries: 16 });
const font = fs.readFileSync(fontPath);
const fontId = engine.registerFont('lm-math', font);
assert.equal(fontId, 0, 'font id');
assert.equal(engine.registerTextFont('lm-math', font), 1, 'text font id');
engine.setDefaultMathFont(fontId);

const capabilities = engine.capabilities();
assert.equal(capabilities.schema_version, 'capabilities/1');
assert.equal(capabilities.host, 'node-napi');

const parsed = engine.parse('\\frac{a+b}{c}', 'tex', { display: true });
assert.equal(parsed.format, 'tex');
const inspected = engine.inspect('\\frac{a+b}{c}', 'tex', { display: true });
assert.ok(inspected.model.blocks.length > 0);
const measured = engine.measure('x^2', 'tex', null);
assert.ok(measured.width > 0 && measured.ascent > 0);
assert.equal(measured.units, 'em');
assert.equal(engine.validate('x+1', 'tex').valid, true);
assert.equal(engine.validate('\\frac{', 'tex').valid, false);

const metrics = engine.layout('\\frac{a+b}{c}', { display: true });
assert.ok(metrics.width > 1 && metrics.ascent > 0.5 && metrics.descent > 0.2);
assert.ok(engine.renderSvg('x^2', null, 24).svg.includes('<svg'));
assert.ok(engine.renderMathMl('x^2', null).mathml.includes('<math'));
assert.ok(engine.sceneToCommands('x^2', null, 24).items.length > 0);
const rgba = engine.renderRgba('x^2', null, 24);
assert.equal(rgba.data.length, rgba.width * rgba.height * 4);
assert.equal(Buffer.from(engine.renderPdf('x^2', null, 24)).subarray(0, 5).toString(), '%PDF-');
engine.clearCache();

const wasmDir = path.join(process.cwd(), 'node_modules', '@mathwright', 'wasm');
const wasmPkg = JSON.parse(fs.readFileSync(path.join(wasmDir, 'package.json'), 'utf8'));
assert.equal(wasmPkg.name, '@mathwright/wasm');
assert.equal(wasmPkg.version, version);
assert.ok(wasmPkg.exports?.['./element'], 'wasm ./element export');
assert.ok(wasmPkg.exports?.['./slim'], 'wasm ./slim export');
assert.ok(wasmPkg.exports?.['./ssr'], 'wasm ./ssr export');
for (const file of [
  'mathwright_wasm.js',
  'mathwright_wasm_bg.wasm',
  'mathwright_wasm.d.ts',
  'mathwright_wasm_bg.wasm.d.ts',
  'README.md',
  'element.js',
  'element.d.ts',
  'element-shared.js',
  'ssr.js',
  'ssr.d.ts',
  'slim/mathwright_wasm.js',
  'slim/mathwright_wasm_bg.wasm',
  'slim/mathwright_wasm.d.ts',
  'slim/mathwright_wasm_bg.wasm.d.ts',
  'fonts/latinmodern-math.otf',
  'fonts/GUST-FONT-LICENSE.txt',
]) {
  assert.ok(fs.existsSync(path.join(wasmDir, file)), `wasm file ${file}`);
}
assert.ok(!fs.readdirSync(wasmDir).some((file) => file.endsWith('.node')));

const platform = process.env.PLATFORM;
if (platform) {
  const platformDir = path.dirname(require.resolve(`@mathwright/core-${platform}/package.json`));
  const platformPkg = JSON.parse(fs.readFileSync(path.join(platformDir, 'package.json'), 'utf8'));
  assert.equal(platformPkg.name, `@mathwright/core-${platform}`);
  assert.equal(platformPkg.version, version);
  assert.ok(fs.existsSync(path.join(platformDir, 'index.node')));
}
console.log('verify-npm-published: core, bridge and wasm ok');
EOF

cat > "$tmp/esm-smoke.mjs" <<'EOF'
import assert from 'node:assert/strict';
import { MathwrightEngine, abiVersion, version } from 'mathwright';
import { defineMathwrightElement } from '@mathwright/wasm/element';
import { renderFormulaHtml, renderFormulaSvg } from '@mathwright/wasm/ssr';
import { MathwrightEngine as SlimMathwrightEngine } from '@mathwright/wasm/slim';

assert.equal(typeof MathwrightEngine, 'function');
assert.equal(typeof SlimMathwrightEngine, 'function');
assert.equal(SlimMathwrightEngine.prototype.renderPdf, undefined);
assert.equal(SlimMathwrightEngine.prototype.renderRgba, undefined);
assert.equal(abiVersion(), 1);
assert.match(version(), /^\d+\.\d+\.\d+/);
assert.equal(typeof defineMathwrightElement, 'function');
assert.equal(defineMathwrightElement(), undefined);
const svg = await renderFormulaSvg('\\frac{a+b}{c}', { display: true });
assert.ok(svg.svg.startsWith('<svg '));
assert.ok(svg.mathml.includes('<math'));
const html = await renderFormulaHtml('x^2', { ariaLabel: 'Square' });
assert.ok(html.startsWith('<mathwright-formula '));
assert.ok(html.includes('shadowrootmode="open"'));
console.log('verify-npm-published: bridge and wasm ESM imports ok');
EOF
node "$tmp/esm-smoke.mjs"
