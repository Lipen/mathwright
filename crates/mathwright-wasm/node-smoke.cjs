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
const fontId = engine.registerFont('lm-math', new Uint8Array(font));
engine.setDefaultMathFont(fontId);

engine.setPreamble('\\newcommand{\\R}{\\mathbb{R}}');
check(engine.validate('\\R', 'tex', null).valid === true, 'preamble macro valid');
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
    typeof error.offset === 'number' &&
    error.line === 1;
}
check(invalidPreamble, 'invalid preamble rejected');
check(engine.validate('\\R', 'tex', null).valid === true, 'failed preamble keeps previous state');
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
check(engine.validate('\\R', 'tex', null).valid === false, 'empty preamble clears macro');

const capabilities = engine.capabilities();
check(capabilities.schema_version === 'capabilities/1', 'capabilities schema');
check(capabilities.host === 'wasm-browser', 'capabilities host');
check(capabilities.inputs.length === 6, 'capabilities inputs');
check(capabilities.features.includes('text-font-fallback'), 'capabilities fallback feature');
check(capabilities.features.includes('trace'), 'capabilities trace feature');
check(capabilities.operations.includes('fonts'), 'capabilities fonts operation');
check(capabilities.limits_profiles.length === 3, 'capabilities limits profiles');
check(
  capabilities.deviations.length === 1 &&
    capabilities.deviations[0].platform === 'wasm-browser' &&
    capabilities.deviations[0].capability === 'dispose',
  'capabilities deviations',
);

// Defaults: TeX unless explicitly overridden.
const parsedDefault = engine.parse('x^2');
check(parsedDefault.format === 'tex', 'parse defaults to tex');
check(parsedDefault.schema_version === 'parsed-input/1', 'parse schema version');
let defaultTexError = null;
try {
  engine.parse('\\frac{');
} catch (error) {
  defaultTexError = error;
}
check(defaultTexError && defaultTexError.kind === 'parse', 'default tex parses as TeX');
check(engine.parse('root(3, x)', 'auto').format === 'typst-math', 'explicit auto detects typst-math');

const inspected = engine.inspect('\\frac{a+b}{c}', 'tex', { display: true });
check(inspected.schema_version === 'inspection/1', 'inspection schema');
check(inspected.model.blocks.length > 0, 'inspect blocks');
const filtered = engine.inspect('\\frac{a+b}{c}', null, {
  inspect: { sections: ['model'], limit: 1, offset: 0 },
});
check(filtered.model && filtered.pagination, 'inspect filter sections and pagination');
check(filtered.document === undefined, 'inspect filter omits sections');

const measured = engine.measure('x^2', 'tex', null);
check(measured.schema_version === 'measurements/1', 'measure schema');
check(measured.width > 0 && measured.ascent > 0, 'measure metrics');
check(measured.baseline === measured.ascent, 'measure baseline');

check(engine.validate('x+1').valid === true, 'validate defaults to tex');
check(engine.validate('\\frac{').valid === false, 'validate invalid');

const layout = engine.layout('\\frac{a+b}{c}', { display: true });
check(layout.width > 0 && layout.ascent > 0 && layout.descent > 0, 'layout metrics');
check(Array.isArray(layout.warnings), 'layout warnings');

const svgResult = engine.renderSvg('x^2', null, 24);
check(svgResult.svg.includes('<svg') && svgResult.svg.includes('<path'), 'svg render');
check(svgResult.svg.includes('currentColor'), 'svg defaults to currentColor');
check(Array.isArray(svgResult.warnings), 'svg warnings');
const resolvedSvg = engine.renderSvg(
  '\\cancel{x}',
  {
    color: '#ff0000',
    colorMode: 'resolved',
    background: '#ffffff',
    precisionDigits: 2,
    includeTitleTex: false,
    roleImgAria: false,
  },
  24,
);
check(resolvedSvg.svg.includes('#ff0000') && resolvedSvg.svg.includes('#ffffff'), 'svg resolved color and background');
check(!resolvedSvg.svg.includes('<title>'), 'svg title option');

const mathmlResult = engine.renderMathMl('x^2', null);
check(mathmlResult.mathml.includes('<math'), 'mathml render');
check(Array.isArray(mathmlResult.warnings), 'mathml warnings');

const defaultCommands = engine.sceneToCommands('x^2', null, 24);
check(defaultCommands.schema_version === 'draw-commands/1', 'draw commands schema');
check(defaultCommands.units === 'px' && defaultCommands.paint === 'resolved', 'draw commands defaults');
check(defaultCommands.items.some((item) => item.fill === '#000000'), 'canvas default color');
const strokeCommands = engine.sceneToCommands('\\cancel{x}', { color: '#00ff00' }, 24);
const stroke = strokeCommands.items.find((item) => item.stroke);
check(stroke && stroke.stroke === '#00ff00', 'canvas color option');
check(typeof stroke.stroke_width === 'number' && !('strokeWidth' in stroke), 'snake_case stroke_width');
const themeCommands = engine.sceneToCommands('\\cancel{x}', { units: 'em', paint: 'theme' }, null);
check(themeCommands.units === 'em' && themeCommands.paint === 'theme', 'draw em/theme');
check(!('px_per_em' in themeCommands), 'draw em omits px_per_em');
check(
  themeCommands.items.some((item) => item.fill === 'currentColor' || item.stroke === 'currentColor'),
  'draw theme currentColor',
);

const mathmlSvg = engine.renderSvg(
  '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>',
  { display: true, format: 'mathml' },
  24,
);
check(mathmlSvg.svg.includes('<svg') && mathmlSvg.svg.includes('<path'), 'mathml format render');
const unicodeMetrics = engine.layout('{a+b}/c', { display: false, format: 'unicodemath' });
check(unicodeMetrics.width > 0 && unicodeMetrics.ascent > 0, 'unicodemath format layout');
const typstMetrics = engine.layout('root(3, x)', { display: false, format: 'typst-math' });
check(typstMetrics.width > 0 && typstMetrics.ascent > 0, 'typst-math format layout');
const ommlMetrics = engine.layout(
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>',
  { display: false, format: 'omml' },
);
check(ommlMetrics.width > 0 && ommlMetrics.ascent > 0, 'omml format layout');

const rgba = engine.renderRgba('x^2', null, 24);
check(rgba.width > 0 && rgba.height > 0, 'rgba dimensions');
check(rgba.row_stride === rgba.width * 4, 'rgba row stride');
check(rgba.pixel_format === 'rgba8' && rgba.color_space === 'srgb', 'rgba metadata');
check(rgba.data.byteLength === rgba.width * rgba.height * 4, 'rgba data length');
check(Array.isArray(rgba.warnings), 'rgba warnings');
let currentColorRejected = false;
try {
  engine.renderRgba('x^2', { colorMode: 'currentColor' }, 24);
} catch (error) {
  currentColorRejected = error.name === 'MathwrightError' && error.status === 1;
}
check(currentColorRejected, 'raster rejects currentColor');

const pdf = engine.renderPdf('x^2', null, 24);
check(pdf[0] === 0x25 && pdf[1] === 0x50 && pdf[2] === 0x44 && pdf[3] === 0x46, 'pdf render');

// Limits.
const defaults = engine.defaultLimits();
check(defaults.maxInputBytes === 4096 && defaults.maxCacheEntries === 256, 'default limits');
const profiles = engine.limitsProfiles();
check(profiles.length === 3 && profiles[1].name === 'untrusted', 'limits profiles');
engine.setLimits({ maxCacheEntries: 7 });
check(engine.limits().maxCacheEntries === 7 && engine.limits().maxInputBytes === 4096, 'set limits partial merge');
let requestLimit = null;
try {
  engine.layout('x+1', { limits: { maxInputBytes: 1 } });
} catch (error) {
  requestLimit = error;
}
check(
  requestLimit &&
    requestLimit.status === 6 &&
    requestLimit.kind === 'resource_limit' &&
    requestLimit.limitName === 'input_bytes' &&
    requestLimit.limit === 1 &&
    requestLimit.actual === 3,
  'request limit error typed fields',
);
check(engine.limits().maxInputBytes === 4096, 'request limits do not mutate engine');
engine.resetLimits();
check(engine.limits().maxCacheEntries === 256, 'reset limits');
let zeroOutputError = null;
try {
  engine.layout('x', { limits: { maxOutputBytes: 0 } });
} catch (error) {
  zeroOutputError = error;
}
check(
  zeroOutputError && zeroOutputError.limitName === 'output_bytes' && zeroOutputError.limit === 0,
  'zero limit is literal',
);

// Request preamble isolation.
const requestPreamble = engine.layout('\\Q', { preamble: '\\newcommand{\\Q}{x}' });
check(requestPreamble.width > 0, 'request preamble works');
check(engine.validate('\\Q').valid === false, 'request preamble does not leak');

// UTF-16 offsets and byte_span.
let unicodeError = null;
try {
  engine.layout('\\text{é}\\unknowncommand{x}');
} catch (error) {
  unicodeError = error;
}
check(
  unicodeError &&
    unicodeError.offset === 8 &&
    unicodeError.span.start === 8 &&
    unicodeError.byte_span.start === 9 &&
    unicodeError.line === 1 &&
    unicodeError.column === 9 &&
    unicodeError.command === 'unknowncommand',
  'utf16 offsets and byte_span',
);

// Font fallback and fonts report.
const textId = engine.registerTextFont('lm-text', new Uint8Array(font));
const altTextId = engine.registerTextFont('lm-alt', new Uint8Array(font));
engine.setDefaultTextFont(textId);
let mathRoleError = null;
try {
  engine.setDefaultTextFont(fontId);
} catch (error) {
  mathRoleError = error;
}
check(mathRoleError && mathRoleError.kind === 'invalid_argument', 'math font rejected as text default');
engine.addTextFontFallback(altTextId);
const report = engine.fonts();
check(report.schema_version === 'fonts/1', 'fonts schema');
check(report.default_text_font_id === textId, 'fonts default text font');
check(report.text_font_fallbacks.length === 1 && report.text_font_fallbacks[0] === altTextId, 'fonts fallback chain');
engine.setTextFontFallbacks([altTextId]);
check(engine.fonts().text_font_fallbacks[0] === altTextId, 'set fallback chain');
engine.clearTextFontFallbacks();
check(engine.fonts().text_font_fallbacks.length === 0, 'clear fallback chain');

// Trace, hit-testing and selection.
const trace = engine.trace('\\frac{a+b}{c}', null);
check(trace.schema_version === 'trace/1' && trace.units === 'em', 'trace schema');
check(trace.blocks.length > 0 && trace.items.length > 0, 'trace blocks and items');
check(engine.trace('\\frac{a+b}{c}', { includeItems: false }).items.length === 0, 'trace includeItems false');
const hit = engine.hitTest('\\frac{a+b}{c}', 0.5, 0.2, null);
check(typeof hit.hit === 'boolean' && typeof hit.block_id === 'number', 'hit test result');
const rects = engine.selectionRects('\\frac{a+b}{c}', 6, 7, null);
check(Array.isArray(rects) && rects.length > 0, 'selection rects');

engine.clearCache();
console.log('node-wasm-smoke: ok');
