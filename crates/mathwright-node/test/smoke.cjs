'use strict';

const fs = require('node:fs');
const path = require('node:path');

const [addonPath, fontPath] = process.argv.slice(2);
if (!addonPath || !fontPath) {
  console.error('usage: node smoke.cjs <addon.node> <font.otf>');
  process.exit(2);
}

const resolvedAddon = path.resolve(process.cwd(), addonPath);
const resolvedFont = path.resolve(process.cwd(), fontPath);
const addon = require(resolvedAddon);

function check(condition, message) {
  if (!condition) {
    throw new Error(`node-smoke: ${message}`);
  }
}

const packageVersion = require('../package.json').version;
check(addon.version() === packageVersion, 'version');
check(addon.abiVersion() === 1, 'abi version');

const engine = new addon.MathwrightEngine({ cacheEntries: 16 });
const font = fs.readFileSync(resolvedFont);
const fontId = engine.registerFont('lm-math', font);
check(fontId === 0, 'font id');

engine.setPreamble('\\newcommand{\\R}{\\mathbb{R}}');
check(engine.validate('\\R', 'tex').valid === true, 'preamble macro valid');
let invalidPreamble = false;
try {
  engine.setPreamble('\\newcommand{\\a}{x}\\newcommand{\\a}{y}');
} catch (error) {
  invalidPreamble =
    error.name === 'MathwrightError' &&
    typeof error.status === 'number' &&
    error.kind === 'frontend' &&
    error.code === 'invalid_argument' &&
    error.stage === 'input' &&
    typeof error.offset === 'number';
}
check(invalidPreamble, 'invalid preamble rejected');
check(engine.validate('\\R', 'tex').valid === true, 'failed preamble keeps previous state');
const mathmlBefore = engine.layout('<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>', { format: 'mathml' });
const mathmlWithPreamble = engine.layout('<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>', { format: 'mathml' });
check(JSON.stringify(mathmlBefore) === JSON.stringify(mathmlWithPreamble), 'mathml ignores preamble');
engine.setPreamble('');
check(engine.validate('\\R', 'tex').valid === false, 'empty preamble clears macro');

const capabilities = engine.capabilities();
check(capabilities.schema_version === 'capabilities/1', 'capabilities schema');
check(capabilities.host === 'node-napi', 'capabilities host');
check(capabilities.inputs.length === 6, 'capabilities inputs');
check(capabilities.deviations.length === 0, 'capabilities deviations');

const parsed = engine.parse('\\frac{a+b}{c}', 'tex', { display: true });
check(parsed.format === 'tex', 'parse format');
check(parsed.document.expression.kind, 'parse document');
const typstParsed = engine.parse('root(3, x)', 'typst-math', { display: true });
check(typstParsed.format === 'typst-math', 'typst parse format');
const ommlParsed = engine.parse(
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>',
  'omml',
  { display: true },
);
check(ommlParsed.format === 'omml', 'omml parse format');

const inspected = engine.inspect('\\frac{a+b}{c}', 'tex', { display: true });
check(inspected.model.blocks.length > 0, 'inspect blocks');
check(inspected.font_metrics.fonts.length === 1, 'inspect font metrics');

const measured = engine.measure('x^2', 'tex', null);
check(measured.width > 0 && measured.ascent > 0, 'measure metrics');

const valid = engine.validate('x+1', 'tex');
check(valid.valid === true, 'validate valid');
const invalid = engine.validate('\\frac{', 'tex');
check(invalid.valid === false, 'validate invalid');
check(invalid.diagnostics.length === 1, 'validate diagnostics');

const metrics = engine.layout('\\frac{a+b}{c}', { display: true });
check(metrics.width > 1 && metrics.ascent > 0.5 && metrics.descent > 0.2, 'layout metrics');

const svg = engine.renderSvg('x^2', null, 24);
check(svg.includes('<svg') && svg.includes('<path'), 'svg render');

const mathml = engine.renderMathMl('x^2', null);
check(mathml.includes('<math'), 'mathml render');

const commands = engine.sceneToCommands('x^2', null, 24);
check(commands.width > 0 && commands.items.length > 0, 'canvas commands');

const strokeCommands = engine.sceneToCommands('\\cancel{x}', { color: '#00ff00' }, 24);
const stroke = strokeCommands.items.find((item) => item.stroke);
check(stroke && stroke.stroke === '#00ff00', 'canvas color option');
check(typeof stroke.strokeWidth === 'number' && !('stroke_width' in stroke), 'camelCase strokeWidth');

const mathmlSvg = engine.renderSvg(
  '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>',
  { display: true, format: 'mathml' },
  24,
);
check(mathmlSvg.includes('<svg') && mathmlSvg.includes('<path'), 'mathml format render');

const declared = engine.renderMathMl('x^2', { format: 'tex', display: true });
check(declared.includes('<math'), 'mathml format option');

const rgba = engine.renderRgba('x^2', null, 24);
check(rgba.width > 0 && rgba.height > 0, 'rgba dimensions');
check(rgba.data.length === rgba.width * rgba.height * 4, 'rgba data length');

const pdf = engine.renderPdf('x^2', null, 24);
check(pdf.subarray(0, 5).toString() === '%PDF-', 'pdf render');

console.log('node-smoke: ok');
