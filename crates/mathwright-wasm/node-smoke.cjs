'use strict';

const fs = require('node:fs');
const path = require('node:path');

const [pkgDir, fontPath] = process.argv.slice(2);
if (!pkgDir || !fontPath) {
  console.error('usage: node node-smoke.cjs <wasm-pkg-dir> <font.otf>');
  process.exit(2);
}

const pkg = require(path.resolve(process.cwd(), pkgDir));
const font = fs.readFileSync(path.resolve(process.cwd(), fontPath));

function check(condition, message) {
  if (!condition) {
    throw new Error(`node-wasm-smoke: ${message}`);
  }
}

const engine = new pkg.MathwrightEngine();
engine.registerFont('lm-math', new Uint8Array(font));

engine.setPreamble('\\newcommand{\\R}{\\mathbb{R}}');
check(engine.validate('\\R', 'tex').valid === true, 'preamble macro valid');
let invalidPreamble = false;
try {
  engine.setPreamble('\\newcommand{\\a}{x}\\newcommand{\\a}{y}');
} catch (error) {
  invalidPreamble =
    error.name === 'MathwrightError' &&
    error.status === 11 &&
    error.kind === 'frontend' &&
    error.code === 'invalid_argument' &&
    error.stage === 'input' &&
    typeof error.offset === 'number';
}
check(invalidPreamble, 'invalid preamble rejected');
check(engine.validate('\\R', 'tex').valid === true, 'failed preamble keeps previous state');
const mathmlBefore = engine.layout('<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>', {
  display: false,
  format: 'mathml',
});
const mathmlWithPreamble = engine.layout('<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>', {
  display: false,
  format: 'mathml',
});
check(
  JSON.stringify(mathmlBefore) === JSON.stringify(mathmlWithPreamble),
  'mathml ignores preamble',
);
engine.setPreamble('');
check(engine.validate('\\R', 'tex').valid === false, 'empty preamble clears macro');

const capabilities = engine.capabilities();
check(capabilities.schema_version === 'capabilities/1', 'capabilities schema');
check(capabilities.host === 'wasm-browser', 'capabilities host');
check(capabilities.inputs.length === 6, 'capabilities inputs');

const parsed = engine.parse('x^2', 'tex', { display: true });
check(parsed.format === 'tex', 'parse format');

const inspected = engine.inspect('\\frac{a+b}{c}', 'tex', { display: true });
check(inspected.model.blocks.length > 0, 'inspect blocks');

const measured = engine.measure('x^2', 'tex', null);
check(measured.width > 0 && measured.ascent > 0, 'measure metrics');

check(engine.validate('x+1', 'tex').valid === true, 'validate valid');
check(engine.validate('\\frac{', 'tex').valid === false, 'validate invalid');

const metrics = engine.layout('x^2', { display: true });
check(metrics.width > 0 && metrics.ascent > 0, 'layout metrics');
const svg = engine.renderSvg('x^2', null, 24);
check(svg.includes('<svg') && svg.includes('<path'), 'svg render');

const defaultCommands = engine.sceneToCommands('x^2', null, 24);
check(
  defaultCommands.items.some((item) => item.fill === '#000000'),
  'canvas default color',
);
const strokeCommands = engine.sceneToCommands('\\cancel{x}', { color: '#00ff00' }, 24);
const stroke = strokeCommands.items.find((item) => item.stroke);
check(stroke && stroke.stroke === '#00ff00', 'canvas color option');
check(typeof stroke.strokeWidth === 'number' && !('stroke_width' in stroke), 'camelCase strokeWidth');
engine.clearCache();
const colored = engine.sceneToCommands('x^2', { color: '#ff0000' }, 24);
check(
  colored.items.some((item) => item.fill === '#ff0000'),
  'canvas color option',
);

const mathmlSvg = engine.renderSvg(
  '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>',
  { display: true, format: 'mathml' },
  24,
);
check(mathmlSvg.includes('<svg') && mathmlSvg.includes('<path'), 'mathml format render');
const unicodeMetrics = engine.layout('{a+b}/c', { display: false, format: 'unicodemath' });
check(unicodeMetrics.width > 0 && unicodeMetrics.ascent > 0, 'unicodemath format layout');
const typstMetrics = engine.layout('root(3, x)', { display: false, format: 'typst-math' });
check(typstMetrics.width > 0 && typstMetrics.ascent > 0, 'typst-math format layout');
const ommlMetrics = engine.layout(
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>',
  { display: false, format: 'omml' },
);
check(ommlMetrics.width > 0 && ommlMetrics.ascent > 0, 'omml format layout');

console.log('node-wasm-smoke: ok');
