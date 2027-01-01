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
    typeof error.span?.start === 'number' &&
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
check(capabilities.inputs.length === 7, 'capabilities inputs');
check(capabilities.schemas.fonts === 'fonts/1', 'capabilities fonts schema');
check(capabilities.schemas.speech === 'speech/1', 'capabilities speech schema');
check(!('font_metrics' in capabilities.schemas), 'capabilities omits font_metrics schema');
for (const output of ['mathml', 'tex', 'unicodemath', 'omml', 'inline-fragments']) {
  check(capabilities.outputs.includes(output), `capabilities includes ${output} output`);
}
for (const field of ['operations', 'features', 'deviations', 'internal']) {
  check(!(field in capabilities), `capabilities omits ${field}`);
}
check(capabilities.limits_profiles.length === 2, 'capabilities limits profile count');
check(
  !capabilities.outputs.some((output) => output.includes('partial')),
  'capabilities keep partial outside outputs',
);
check(
  capabilities.limits_profiles[0].name === 'default' &&
    capabilities.limits_profiles[1].name === 'untrusted',
  'capabilities limits profile names',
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
check(inspected.fonts?.schema_version === 'fonts/1' && inspected.fonts.fonts.length > 0, 'inspect fonts section');
check(!('font_metrics' in inspected), 'inspection has no font_metrics section');
const filtered = engine.inspect('\\frac{a+b}{c}', null, {
  inspect: { sections: ['model'], limit: 1, offset: 0 },
});
check(filtered.model && filtered.pagination, 'inspect filter sections and pagination');
check(filtered.document === undefined, 'inspect filter omits sections');
const filteredFonts = engine.inspect('\\frac{a+b}{c}', null, {
  inspect: { sections: ['fonts'] },
});
check(
  filteredFonts.fonts?.schema_version === 'fonts/1' && filteredFonts.model === undefined,
  'inspect filter selects fonts section',
);

const measured = engine.measure('x^2', 'tex', null);
check(measured.schema_version === 'measurements/1', 'measure schema');
check(measured.width > 0 && measured.ascent > 0, 'measure metrics');
check(measured.baseline === measured.ascent, 'measure baseline');

const fragments = engine.inlineFragments('a+b=c', 'tex');
check(fragments.schema_version === 'inline-fragments/1', 'inline fragments schema');
check(fragments.fragments.length === 5 && fragments.gaps.length === 4, 'inline fragments split root row');
check(fragments.gaps[0].break_before === 'good' && fragments.gaps[2].break_before === 'priority', 'inline fragment break priorities');
check(fragments.width > 0 && fragments.fragments[0].paths.length > 0, 'inline fragment paths and metrics');
let fragmentWrapRejected = null;
try {
  engine.inlineFragments('a+b', 'tex', { display: true, wrapWidth: 8 });
} catch (error) {
  fragmentWrapRejected = error;
}
check(fragmentWrapRejected && fragmentWrapRejected.code === 'invalid_argument', 'inline fragments reject wrapWidth');
const unicodeFragments = engine.inlineFragments('π+a', 'unicodemath');
const firstSpan = unicodeFragments.fragments[0].span;
const firstByteSpan = unicodeFragments.fragments[0].byte_span;
check(
  firstSpan?.start === 0 && firstSpan?.end === 1 && firstByteSpan?.start === 0 && firstByteSpan?.end === 2,
  'inline fragments expose UTF-16 span and UTF-8 byte_span in JS',
);

check(engine.validate('x+1').valid === true, 'validate defaults to tex');
check(engine.validate('\\frac{').valid === false, 'validate invalid');

const layout = engine.layout('\\frac{a+b}{c}', { display: true });
check(layout.width > 0 && layout.ascent > 0 && layout.descent > 0, 'layout metrics');
check(Array.isArray(layout.warnings), 'layout warnings');

const sourceRegionsTex = '\\frac{a}{b}^2 + \\sqrt{x}';
const sourceRegions = engine.sourceRegions(sourceRegionsTex, { display: true });
check(
  sourceRegions.width > 0 && sourceRegions.ascent > 0 && sourceRegions.descent > 0,
  'sourceRegions metrics',
);
check(Array.isArray(sourceRegions.warnings), 'sourceRegions warnings');
check(
  Array.isArray(sourceRegions.regions) && sourceRegions.regions.length > 0,
  'sourceRegions returns regions',
);
const aStart = sourceRegionsTex.lastIndexOf('a');
const aRegions = sourceRegions.regions.filter(
  (region) => region.span.start === aStart && region.span.end === aStart + 1,
);
check(
  aRegions.length === 2 &&
    aRegions.some((region) => region.role === 'atom') &&
    aRegions.some((region) => region.role === 'row'),
  'sourceRegions keeps row wrapper and atom separate',
);
check(
  sourceRegions.regions.every(
    (region) =>
      region.byte_span &&
      typeof region.byte_span.start === 'number' &&
      typeof region.span.start === 'number' &&
      region.bounds.left <= region.bounds.right &&
      region.bounds.bottom <= region.bounds.top,
  ),
  'sourceRegions keeps spans and absolute bounds',
);
const astralRegions = engine.sourceRegions('<math><mi>𝑥</mi></math>', { format: 'mathml' });
const astralRegion = astralRegions.regions.find(
  (region) => region.span.start === 6 && region.span.end === 17,
);
check(
  astralRegion &&
    astralRegion.span.start === 6 &&
    astralRegion.span.end === 17 &&
    astralRegion.byte_span.start === 6 &&
    astralRegion.byte_span.end === 19,
  'sourceRegions converts astral spans to UTF-16',
);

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

const texExport = engine.exportText('\\frac{a+b}{c}', 'tex');
check(texExport.format === 'tex' && texExport.text === '\\frac{a + b}{c}', 'text export tex');
check(Array.isArray(texExport.losses) && texExport.losses.length === 0, 'tex export losses');
check(Array.isArray(texExport.warnings), 'tex export warnings');
const unicodeExport = engine.exportText('(x+y)', 'unicodemath');
check(
  unicodeExport.format === 'unicodemath' &&
    unicodeExport.text === '(x + y)' &&
    unicodeExport.losses.some((loss) => loss.code === 'operator_parens_fenced'),
  'text export unicodemath with losses',
);
const ommlExport = engine.exportText('\\frac{a+b}{c}', 'omml', { display: true });
check(
  ommlExport.format === 'omml' &&
    ommlExport.text.startsWith('<m:oMathPara ') &&
    ommlExport.text.endsWith('</m:oMath></m:oMathPara>'),
  'text export display omml',
);
const mathmlExport = engine.exportText(
  '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>',
  'tex',
  { format: 'mathml' },
);
check(mathmlExport.text === '\\frac{a}{b}', 'text export canonicalizes non-tex input');
const requestExport = engine.exportText('\\Q+x', 'tex', { preamble: '\\newcommand{\\Q}{y}' });
check(requestExport.text === 'y + x', 'text export honors request preamble');
let badExportTarget = null;
try {
  engine.exportText('x', 'typst');
} catch (error) {
  badExportTarget = error;
}
check(
  badExportTarget &&
    badExportTarget.name === 'MathwrightError' &&
    badExportTarget.status === 1 &&
    badExportTarget.kind === 'invalid_argument',
  'text export rejects unknown target',
);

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

const placeholderInput = '\\frac{a+b}{c}';
const placeholderMeasurements = engine.measure(placeholderInput, 'tex', { display: true });
const placeholderCommands = engine.sceneToCommands(
  placeholderInput,
  { display: true, units: 'em', paint: 'theme' },
  null,
);
check(
  placeholderCommands.schema_version === 'draw-commands/1' &&
    placeholderCommands.units === 'em' &&
    placeholderCommands.paint === 'theme' &&
    !('px_per_em' in placeholderCommands),
  'placeholder draw commands em theme',
);
check(
  placeholderMeasurements.baseline === placeholderMeasurements.ascent &&
    Math.abs(placeholderCommands.width - placeholderMeasurements.width) < 2e-6 &&
    Math.abs(placeholderCommands.ascent - placeholderMeasurements.ascent) < 2e-6 &&
    Math.abs(placeholderCommands.descent - placeholderMeasurements.descent) < 2e-6,
  'placeholder measurements match draw commands',
);
check(
  placeholderCommands.items.every(
    (item) => !('glyph' in item) && !('font' in item) && !('glyph_id' in item),
  ),
  'placeholder draw commands contain no glyph ids',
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
const asciiMetrics = engine.layout('(a+b)/c', { display: false, format: 'asciimath' });
check(asciiMetrics.width > 0 && asciiMetrics.ascent > 0, 'asciimath format layout');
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
const pathOnlyPdf = Buffer.from(pdf).toString('latin1');
check(!pathOnlyPdf.includes('/ActualText'), 'path-only pdf omits ActualText');
const textPdf = engine.renderPdf('\\frac{a}{b}', { pdfText: true }, 24);
const textPdfBytes = Buffer.from(textPdf).toString('latin1');
check(textPdfBytes.includes('/Subtype /Type3'), 'text pdf emits Type3 fonts');
check(textPdfBytes.includes('/ToUnicode'), 'text pdf emits ToUnicode');
check(!textPdfBytes.includes('/ActualText'), 'text pdf omits root ActualText');
const pathPdfAgain = engine.renderPdf('x^2', { pdfText: false }, 24);
check(
  Buffer.compare(Buffer.from(pdf), Buffer.from(pathPdfAgain)) === 0,
  'pdfText false keeps path-only bytes stable',
);

// Limits.
const defaults = engine.defaultLimits();
check(defaults.maxInputBytes === 4096 && defaults.maxCacheEntries === 256, 'default limits');
const profiles = engine.limitsProfiles();
check(
  profiles.length === 2 && profiles[0].name === 'default' && profiles[1].name === 'untrusted',
  'limits profiles',
);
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
    requestLimit.details?.limit_name === 'input_bytes' &&
    requestLimit.details?.limit === 1 &&
    requestLimit.details?.actual === 3 &&
    !('limitName' in requestLimit) &&
    !('limit' in requestLimit) &&
    !('actual' in requestLimit),
  'request limit error details',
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
  zeroOutputError &&
    zeroOutputError.details?.limit_name === 'output_bytes' &&
    zeroOutputError.details?.limit === 0,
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
    unicodeError.span?.start === 8 &&
    unicodeError.byte_span?.start === 9 &&
    unicodeError.line === 1 &&
    unicodeError.column === 9 &&
    unicodeError.details?.command === 'unknowncommand' &&
    !('offset' in unicodeError) &&
    !('command' in unicodeError),
  'utf16 span, byte_span and details',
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
check(report.fonts.length === 3 && report.fonts[0].role === 'math', 'fonts entries roles');
check(
  report.fonts[0].has_math_table === true &&
    report.fonts[0].units_per_em > 0 &&
    typeof report.fonts[0].variant_count === 'number' &&
    typeof report.fonts[0].assembly_count === 'number' &&
    report.fonts[0].math_constants !== null &&
    Array.isArray(report.fonts[0].coverage),
  'fonts math entry fields',
);
check(
  report.fonts[1].in_text_fallback_chain === true &&
    report.fonts[1].fallback_position === 0 &&
    report.fonts[2].fallback_position === 1,
  'fonts fallback positions',
);
engine.setTextFontFallbacks([altTextId]);
check(engine.fonts().text_font_fallbacks[0] === altTextId, 'set fallback chain');
engine.clearTextFontFallbacks();
check(engine.fonts().text_font_fallbacks.length === 0, 'clear fallback chain');

// Partial rendering.
const partialInfo = engine.layoutPartial('\\frac{a}{', null);
check(partialInfo.complete === false, 'partial layout incomplete flag');
check(
  partialInfo.incomplete.length === 1 &&
    partialInfo.incomplete[0].code === 'unclosed_group' &&
    partialInfo.incomplete[0].span.start === 8 &&
    partialInfo.incomplete[0].byte_span.start === 8,
  'partial layout incomplete marker',
);
check(partialInfo.width > 0, 'partial layout width');
check(Array.isArray(partialInfo.warnings), 'partial layout warnings');
const partialComplete = engine.layoutPartial('\\frac{a}{b}', null);
const strictComplete = engine.layout('\\frac{a}{b}', null);
check(
  partialComplete.complete === true &&
    partialComplete.incomplete.length === 0 &&
    partialComplete.width === strictComplete.width &&
    partialComplete.ascent === strictComplete.ascent &&
    partialComplete.descent === strictComplete.descent,
  'partial complete matches strict metrics',
);
const partialPreamble = engine.layoutPartial('\\R + \\frac{a}{', {
  format: 'tex',
  preamble: '\\newcommand{\\R}{\\mathbb{R}}',
});
check(
  partialPreamble.complete === false && partialPreamble.width > 0,
  'partial uses request-scoped preamble',
);
check(engine.validate('\\R').valid === false, 'partial request preamble does not leak');
let partialNoPreamble = null;
try {
  engine.layoutPartial('\\R + \\frac{a}{', { format: 'tex' });
} catch (error) {
  partialNoPreamble = error;
}
check(
  partialNoPreamble && partialNoPreamble.code === 'unsupported',
  'partial keeps unknown commands as errors without preamble',
);
const partialPreambleComplete = engine.layoutPartial('\\R', {
  format: 'tex',
  preamble: '\\newcommand{\\R}{\\mathbb{R}}',
});
const strictPreambleComplete = engine.layout('\\R', {
  format: 'tex',
  preamble: '\\newcommand{\\R}{\\mathbb{R}}',
});
check(
  partialPreambleComplete.complete === true &&
    partialPreambleComplete.incomplete.length === 0 &&
    partialPreambleComplete.width === strictPreambleComplete.width &&
    partialPreambleComplete.ascent === strictPreambleComplete.ascent &&
    partialPreambleComplete.descent === strictPreambleComplete.descent,
  'partial complete matches strict metrics with request preamble',
);
const partialSvg = engine.renderSvgPartial('\\frac{a}{', null, 24);
check(
  partialSvg.complete === false &&
    partialSvg.svg.includes('<svg') &&
    partialSvg.incomplete[0].code === 'unclosed_group' &&
    partialSvg.width === partialInfo.width &&
    partialSvg.ascent === partialInfo.ascent &&
    partialSvg.descent === partialInfo.descent,
  'partial svg result includes layout metrics',
);
const partialCompleteSvg = engine.renderSvgPartial('\\frac{a}{b}', null, 24);
const strictCompleteSvg = engine.renderSvg('\\frac{a}{b}', null, 24);
check(
  partialCompleteSvg.complete === true &&
    partialCompleteSvg.incomplete.length === 0 &&
    partialCompleteSvg.svg === strictCompleteSvg.svg &&
    partialCompleteSvg.width === strictComplete.width &&
    partialCompleteSvg.ascent === strictComplete.ascent &&
    partialCompleteSvg.descent === strictComplete.descent,
  'partial complete svg matches strict svg and metrics',
);
const partialTypst = engine.layoutPartial('frac(a,', { format: 'typst-math' });
check(
  partialTypst.complete === false &&
    partialTypst.incomplete[0].code === 'unclosed_call',
  'partial typst result',
);
const partialTypstHash = engine.layoutPartial('underbrace(x, #n', { format: 'typst-math' });
check(
  partialTypstHash.complete === false &&
    partialTypstHash.incomplete.some((part) => part.code === 'missing_argument'),
  'partial typst recovers incomplete hash value',
);
const partialTypstAccent = engine.layoutPartial('accent(x, hat, s', { format: 'typst-math' });
check(
  partialTypstAccent.complete === false &&
    partialTypstAccent.incomplete.some((part) => part.code === 'incomplete_name'),
  'partial typst recovers incomplete accent option name',
);
const partialUnicode = engine.layoutPartial('"😀', { format: 'typst-math' });
check(
  partialUnicode.complete === false &&
    partialUnicode.incomplete[0].code === 'unclosed_string' &&
    partialUnicode.incomplete[0].span.start === 0 &&
    partialUnicode.incomplete[0].span.end === 3 &&
    partialUnicode.incomplete[0].byte_span.start === 0 &&
    partialUnicode.incomplete[0].byte_span.end === 5,
  'partial markers expose utf16 span and byte_span',
);
let partialOutputLimit = null;
try {
  engine.renderSvgPartial('\\frac{a}{', { limits: { maxOutputBytes: 1 } }, 24);
} catch (error) {
  partialOutputLimit = error;
}
check(
  partialOutputLimit &&
    partialOutputLimit.kind === 'resource_limit' &&
    partialOutputLimit.details?.limit_name === 'output_bytes',
  'partial svg enforces output limit',
);
let partialLayoutOutputLimit = null;
try {
  engine.layoutPartial('\\frac{a}{', { limits: { maxOutputBytes: 1 } });
} catch (error) {
  partialLayoutOutputLimit = error;
}
check(
  partialLayoutOutputLimit &&
    partialLayoutOutputLimit.kind === 'resource_limit' &&
    partialLayoutOutputLimit.details?.limit_name === 'output_bytes',
  'partial layout enforces output limit',
);
let partialInputLimit = null;
try {
  engine.layoutPartial('\\frac{a}{', { limits: { maxInputBytes: 1 } });
} catch (error) {
  partialInputLimit = error;
}
check(
  partialInputLimit &&
    partialInputLimit.kind === 'resource_limit' &&
    partialInputLimit.details?.limit_name === 'input_bytes',
  'partial layout enforces input limit',
);
let partialError = null;
try {
  engine.layoutPartial('\\foo', null);
} catch (error) {
  partialError = error;
}
check(partialError && partialError.code === 'unsupported', 'partial keeps genuine errors');
let partialUnsupported = null;
try {
  engine.layoutPartial('x', { format: 'unicodemath' });
} catch (error) {
  partialUnsupported = error;
}
check(
  partialUnsupported && partialUnsupported.code === 'partial_unsupported',
  'partial rejects unsupported formats',
);
let partialSvgUnsupported = null;
try {
  engine.renderSvgPartial('x', { format: 'unicodemath' }, 24);
} catch (error) {
  partialSvgUnsupported = error;
}
check(
  partialSvgUnsupported && partialSvgUnsupported.code === 'partial_unsupported',
  'partial svg rejects unsupported formats',
);

engine.clearCache();
console.log('node-wasm-smoke: ok');
