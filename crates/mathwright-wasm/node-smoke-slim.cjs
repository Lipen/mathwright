'use strict';

const fs = require('node:fs');
const path = require('node:path');

const [fullDir, slimDir, fontPath] = process.argv.slice(2);
if (!fullDir || !slimDir || !fontPath) {
  console.error('usage: node node-smoke-slim.cjs <full-pkg-dir> <slim-pkg-dir> <font.otf>');
  process.exit(2);
}

const fullPkg = require(path.resolve(process.cwd(), fullDir));
const slimPkg = require(path.resolve(process.cwd(), slimDir));
const font = fs.readFileSync(path.resolve(process.cwd(), fontPath));

function check(condition, message) {
  if (!condition) {
    throw new Error(`node-wasm-slim-smoke: ${message}`);
  }
}

function makeEngine(pkg) {
  const engine = new pkg.MathwrightEngine();
  const fontId = engine.registerFont('lm-math', new Uint8Array(font));
  engine.setDefaultMathFont(fontId);
  return engine;
}

const full = makeEngine(fullPkg);
const slim = makeEngine(slimPkg);

const fullCapabilities = full.capabilities();
const slimCapabilities = slim.capabilities();
check(
  JSON.stringify(slimCapabilities.inputs.map((input) => input.format)) ===
    JSON.stringify(fullCapabilities.inputs.map((input) => input.format)),
  'slim keeps every input format supported by the element contract',
);
check(
  JSON.stringify(slimCapabilities.outputs) ===
    JSON.stringify(['mathml', 'svg', 'canvas-commands', 'tex', 'unicodemath', 'omml', 'inline-fragments']),
  'slim omits pdf and rgba from outputs in contract order',
);
check(
  JSON.stringify(fullCapabilities.outputs) ===
    JSON.stringify(['mathml', 'svg', 'pdf', 'rgba', 'canvas-commands', 'tex', 'unicodemath', 'omml', 'inline-fragments']),
  'full outputs keep the existing contract order',
);
check(typeof slim.renderPdf === 'undefined', 'slim has no renderPdf');
check(typeof slim.renderRgba === 'undefined', 'slim has no renderRgba');
check(typeof slim.renderSvg === 'function', 'slim has renderSvg');
check(typeof slim.renderMathMl === 'function', 'slim has renderMathMl');
check(typeof slim.exportText === 'function', 'slim has exportText');
check(typeof slim.sceneToCommands === 'function', 'slim has sceneToCommands');
check(typeof slim.inlineFragments === 'function', 'slim has inlineFragments');
check(
  JSON.stringify(full.inlineFragments('a+b=c', 'tex')) ===
    JSON.stringify(slim.inlineFragments('a+b=c', 'tex')),
  'inlineFragments parity between full and slim',
);

check(slim.parse('x^2', 'tex', null).format === 'tex', 'slim parses tex');
check(
  slim.parse('(x+y)', 'unicodemath', null).format === 'unicodemath',
  'slim parses unicodemath',
);
check(slim.parse('root(3, x)', 'typst-math', null).format === 'typst-math', 'slim parses typst');
check(slim.parse('(a+b)/c', 'asciimath', null).format === 'asciimath', 'slim parses asciimath');
check(
  slim.parse('<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>', 'mathml', null).format ===
    'mathml',
  'slim parses mathml',
);
const typstInput = 'frac(a, b)';
check(
  full.renderSvg(typstInput, { format: 'typst-math' }, 24).svg ===
    slim.renderSvg(typstInput, { format: 'typst-math' }, 24).svg,
  'slim renders typst parity',
);
const mathmlInput = '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>';
check(
  full.renderSvg(mathmlInput, { format: 'mathml' }, 24).svg ===
    slim.renderSvg(mathmlInput, { format: 'mathml' }, 24).svg,
  'slim renders mathml parity',
);

const formulas = [
  '\\frac{a+b}{c}',
  '\\int_0^1 x^2\\,dx',
  '\\sqrt{x^2 + y^2}',
  '\\sum_{i=1}^n i',
];
for (const tex of formulas) {
  const options = { display: true };
  check(
    full.renderSvg(tex, options, 24).svg === slim.renderSvg(tex, options, 24).svg,
    `renderSvg parity for ${tex}`,
  );
  check(
    full.renderMathMl(tex, options).mathml === slim.renderMathMl(tex, options).mathml,
    `renderMathMl parity for ${tex}`,
  );
  check(
    JSON.stringify(full.exportText(tex, 'tex', options)) ===
      JSON.stringify(slim.exportText(tex, 'tex', options)),
    `exportText parity for ${tex}`,
  );
  check(
    JSON.stringify(full.layout(tex, options)) === JSON.stringify(slim.layout(tex, options)),
    `layout parity for ${tex}`,
  );
  check(
    JSON.stringify(full.sceneToCommands(tex, options, 24)) ===
      JSON.stringify(slim.sceneToCommands(tex, options, 24)),
    `sceneToCommands parity for ${tex}`,
  );
}

const partial = slim.layoutPartial('\\frac{a}{', { format: 'tex' });
check(partial.complete === false, 'slim partial TeX works');
const partialSvg = slim.renderSvgPartial('\\frac{a}{', { format: 'tex' }, 24);
check(partialSvg.svg.includes('<svg') && partialSvg.complete === false, 'slim partial SVG works');
const partialTypst = slim.layoutPartial('frac(a,', { format: 'typst-math' });
check(partialTypst.complete === false, 'slim partial Typst works');
check(
  JSON.stringify(full.layoutPartial('frac(a,', { format: 'typst-math' })) ===
    JSON.stringify(partialTypst),
  'slim partial Typst matches full',
);

console.log('node-wasm-slim-smoke: ok');
