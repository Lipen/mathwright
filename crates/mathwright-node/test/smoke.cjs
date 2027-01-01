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
    error.status === 11 &&
    error.kind === 'frontend' &&
    error.code === 'invalid_argument' &&
    error.stage === 'input' &&
    typeof error.span?.start === 'number' &&
    error.line === 1 &&
    typeof error.byte_span?.start === 'number';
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
check(capabilities.inputs.length === 7, 'capabilities inputs');
check(capabilities.schemas.fonts === 'fonts/1', 'capabilities fonts schema');
check(!('font_metrics' in capabilities.schemas), 'capabilities omits font_metrics schema');
for (const field of ['operations', 'features', 'deviations', 'internal']) {
  check(!(field in capabilities), `capabilities omits ${field}`);
}
for (const output of ['mathml', 'tex', 'unicodemath', 'omml', 'speech', 'inline-fragments']) {
  check(capabilities.outputs.includes(output), `capabilities includes ${output} output`);
}
check(capabilities.schemas.speech === 'speech/1', 'capabilities speech schema');
check(capabilities.limits_profiles?.length === 2, 'capabilities limits profile count');
check(
  capabilities.limits_profiles[0].name === 'default' &&
    capabilities.limits_profiles[1].name === 'untrusted',
  'capabilities limits profile names',
);

// Defaults: TeX unless auto or another format is explicit.
const parsedDefault = engine.parse('x^2');
check(parsedDefault.format === 'tex', 'parse defaults to tex');
check(parsedDefault.schema_version === 'parsed-input/1', 'parse schema version');
let defaultTexError = null;
try {
  engine.parse('\\frac{');
} catch (error) {
  defaultTexError = error;
}
check(defaultTexError && defaultTexError.name === 'MathwrightError' && defaultTexError.kind === 'parse', 'default tex parses as TeX');
check(engine.parse('root(3, x)').format === 'tex', 'default tex keeps literal root input');
check(engine.parse('root(3, x)', 'auto').format === 'typst-math', 'explicit auto detects typst-math');
check(engine.parse('{a+b}/c', 'unicodemath').format === 'unicodemath', 'explicit format chosen');
check(engine.parse('(a+b)/c', 'asciimath').format === 'asciimath', 'asciimath explicit format chosen');
check(engine.parse('root(3, x)', 'typst-math', { display: true }).format === 'typst-math', 'typst parse format');
const ommlParsed = engine.parse(
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>',
  'omml',
  { display: true },
);
check(ommlParsed.format === 'omml', 'omml parse format');
check(engine.parse('<math><mi>x</mi></math>', 'auto').format === 'mathml', 'explicit auto format');

const inspected = engine.inspect('\\frac{a+b}{c}', 'tex', { display: true });
check(inspected.schema_version === 'inspection/1', 'inspection schema version');
check(inspected.model.blocks.length > 0, 'inspect blocks');
check(inspected.fonts?.schema_version === 'fonts/1' && inspected.fonts.fonts.length === 1, 'inspect fonts section');
check(!('font_metrics' in inspected), 'inspection has no font_metrics section');
check(!('losses' in inspected), 'inspection has no wire losses');

const filtered = engine.inspect('\\frac{a+b}{c}', null, {
  inspect: { sections: ['model'], limit: 1, offset: 0 },
});
check(filtered.model && filtered.pagination, 'inspect filter sections and pagination');
check(filtered.document === undefined, 'inspect filter omits unselected sections');
const filteredFonts = engine.inspect('\\frac{a+b}{c}', null, {
  inspect: { sections: ['fonts'] },
});
check(
  filteredFonts.fonts?.schema_version === 'fonts/1' && filteredFonts.model === undefined,
  'inspect filter selects fonts section',
);

const measured = engine.measure('x^2', 'tex', null);
check(measured.schema_version === 'measurements/1', 'measure schema version');
check(measured.width > 0 && measured.ascent > 0, 'measure metrics');
check(measured.baseline === measured.ascent, 'measure baseline equals ascent');
check(!('layout_version' in measured), 'measure lacks layout_version');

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

const valid = engine.validate('x+1', 'tex');
check(valid.valid === true && valid.schema_version === 'validation/1', 'validate valid');
const invalid = engine.validate('\\frac{', 'tex');
check(invalid.valid === false, 'validate invalid');
check(invalid.diagnostics.length === 1, 'validate diagnostics');
check(invalid.diagnostics[0].code && invalid.diagnostics[0].stage, 'diagnostic typed fields');

const metrics = engine.layout('\\frac{a+b}{c}', { display: true });
check(metrics.width > 1 && metrics.ascent > 0.5 && metrics.descent > 0.2, 'layout metrics');
check(Array.isArray(metrics.warnings), 'layout warnings field');
const wrapSource = 'a+b+c+d+e+f+g+h+i+j+k+l+m+n+o+p+q+r+s+t+u+v+w+x+y+z';
const wrapPlain = engine.layout(wrapSource, { display: true });
const wrapWrapped = engine.layout(wrapSource, { display: true, wrapWidth: 8 });
check(
  wrapWrapped.width < wrapPlain.width &&
    wrapWrapped.ascent + wrapWrapped.descent > wrapPlain.ascent + wrapPlain.descent,
  'wrapWidth wraps display row',
);
const wrapCenteredSvg = engine.renderSvg(wrapSource, { display: true, wrapWidth: 8, wrapAlign: 'center' }, 24);
const wrapLeftSvg = engine.renderSvg(wrapSource, { display: true, wrapWidth: 8, wrapAlign: 'left' }, 24);
check(wrapCenteredSvg.svg !== wrapLeftSvg.svg, 'wrapAlign changes line placement');
let wrapRejected = null;
try {
  engine.parse(wrapSource, 'tex', { display: true, wrapWidth: 8 });
} catch (error) {
  wrapRejected = error;
}
check(wrapRejected && wrapRejected.code === 'invalid_argument', 'parse rejects wrapWidth');
let alignRejected = null;
try {
  engine.layout(wrapSource, { display: true, wrapAlign: 'left' });
} catch (error) {
  alignRejected = error;
}
check(alignRejected && alignRejected.code === 'invalid_argument', 'layout rejects wrapAlign without wrapWidth');

const svgResult = engine.renderSvg('x^2', null, 24);
check(svgResult.svg.includes('<svg') && svgResult.svg.includes('<path'), 'svg render');
check(svgResult.svg.includes('currentColor'), 'svg defaults to currentColor');
check(Array.isArray(svgResult.warnings), 'svg warnings');
const resolvedSvg = engine.renderSvg(
  '\\cancel{x}',
  { color: '#ff0000', colorMode: 'resolved', background: '#ffffff', precisionDigits: 2, includeTitleTex: false, roleImgAria: false },
  24,
);
check(resolvedSvg.svg.includes('#ff0000') && resolvedSvg.svg.includes('#ffffff'), 'svg resolved color and background');
check(!resolvedSvg.svg.includes('<title>') && !resolvedSvg.svg.includes('role="img"'), 'svg title and aria options');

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
    badExportTarget.kind === 'invalid_argument' &&
    badExportTarget.stage === 'host',
  'text export rejects unknown target',
);

const speechResult = engine.speech('\\frac{a+b}{c}');
check(
  speechResult.text === 'the fraction with numerator a plus b and denominator c',
  'speech english text',
);
check(
  speechResult.document.schema_version === 'speech/1' &&
    speechResult.document.root.kind.type === 'sequence' &&
    speechResult.document.root.children[0]?.kind?.type === 'fraction' &&
    speechResult.document.root.children[0]?.children?.length === 2,
  'speech plan document',
);
check(Array.isArray(speechResult.warnings), 'speech warnings');
const speechMathml = engine.speech(
  '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>',
  { format: 'mathml' },
);
check(speechMathml.document.root.children[0]?.kind?.type === 'fraction', 'speech accepts non-tex input');

const commands = engine.sceneToCommands('x^2', null, 24);
check(commands.schema_version === 'draw-commands/1', 'draw commands schema');
check(commands.units === 'px' && commands.paint === 'resolved', 'draw commands defaults');
check(commands.width > 0 && commands.items.length > 0, 'canvas commands');
check(commands.items.every((item) => !('strokeWidth' in item)), 'snake_case draw fields');

const strokeCommands = engine.sceneToCommands('\\cancel{x}', { color: '#00ff00' }, 24);
const stroke = strokeCommands.items.find((item) => item.stroke);
check(stroke && stroke.stroke === '#00ff00', 'canvas color option');
check(typeof stroke.stroke_width === 'number' && !('strokeWidth' in stroke), 'snake_case stroke_width');

const themeCommands = engine.sceneToCommands('\\cancel{x}', { units: 'em', paint: 'theme', precisionDigits: 4 });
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
const viewportCommands = engine.sceneToCommands('x^2', { viewport: { x: 0, y: -0.2, width: 1, height: 1.5 }, cull: true }, 24);
check(viewportCommands.width > 0 && viewportCommands.height > 0, 'draw viewport');

const mathmlSvg = engine.renderSvg(
  '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>',
  { display: true, format: 'mathml' },
  24,
);
check(mathmlSvg.svg.includes('<svg') && mathmlSvg.svg.includes('<path'), 'mathml format render');

const declared = engine.renderMathMl('x^2', { format: 'tex', display: true });
check(declared.mathml.includes('<math'), 'mathml format option');

const rgba = engine.renderRgba('x^2', null, 24);
check(rgba.width > 0 && rgba.height > 0, 'rgba dimensions');
check(rgba.row_stride === rgba.width * 4, 'rgba row stride');
check(rgba.pixel_format === 'rgba8' && rgba.color_space === 'srgb', 'rgba metadata');
check(rgba.premultiplied === false, 'rgba straight alpha');
check(rgba.data.length === rgba.width * rgba.height * 4, 'rgba data length');
check(Array.isArray(rgba.warnings), 'rgba warnings');
let currentColorRejected = false;
try {
  engine.renderRgba('x^2', { colorMode: 'currentColor' }, 24);
} catch (error) {
  currentColorRejected = error.name === 'MathwrightError' && error.status === 1 && error.code === 'invalid_argument';
}
check(currentColorRejected, 'raster rejects currentColor');

const premultiplied = engine.renderRgba('x^2', { premultiplied: true, background: '#ffffff', widthPx: 32, heightPx: 16 }, 24);
check(premultiplied.premultiplied === true && premultiplied.width === 32 && premultiplied.height === 16, 'raster explicit size and alpha');

const pdf = engine.renderPdf('x^2', null, 24);
check(pdf.subarray(0, 5).toString() === '%PDF-', 'pdf render');

// Limits: read, partial set, profiles, request override, reset and literal zero.
const defaults = engine.defaultLimits();
check(defaults.maxInputBytes === 4096 && defaults.maxCacheEntries === 256, 'default limits');
const profiles = engine.limitsProfiles();
check(
  profiles.length === 2 && profiles[0].name === 'default' && profiles[1].name === 'untrusted',
  'limits profiles',
);
check(profiles[1].limits.maxInputBytes === 16384, 'untrusted profile values');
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
    requestLimit.name === 'MathwrightError' &&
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
    zeroOutputError.status === 6 &&
    zeroOutputError.details?.limit_name === 'output_bytes' &&
    zeroOutputError.details?.limit === 0,
  'zero limit is literal',
);

// Request-scoped preamble does not mutate engine preamble.
const requestPreamble = engine.layout('\\Q', { preamble: '\\newcommand{\\Q}{x}' });
check(requestPreamble.width > 0, 'request preamble works');
check(engine.validate('\\Q', 'tex').valid === false, 'request preamble does not leak');
let badPreamble = null;
try {
  engine.layout('x', { preamble: '\\newcommand{\\a}{x}\\newcommand{\\a}{y}' });
} catch (error) {
  badPreamble = error;
}
check(
  badPreamble &&
    badPreamble.name === 'MathwrightError' &&
    badPreamble.format === 'tex' &&
    badPreamble.details?.source === 'preamble' &&
    typeof badPreamble.span?.start === 'number' &&
    !('offset' in badPreamble),
  'request preamble error fields',
);

// UTF-16 offsets with byte_span.
let unicodeError = null;
try {
  engine.layout('\\text{é}\\unknowncommand{x}');
} catch (error) {
  unicodeError = error;
}
check(
  unicodeError &&
    unicodeError.name === 'MathwrightError' &&
    unicodeError.span?.start === 8 &&
    unicodeError.byte_span?.start === 9 &&
    unicodeError.line === 1 &&
    unicodeError.column === 9 &&
    unicodeError.details?.command === 'unknowncommand' &&
    !('offset' in unicodeError) &&
    !('command' in unicodeError),
  'utf16 span, byte_span and details',
);

// Text font fallback chain and fonts/1 report.
const textId = engine.registerTextFont('lm-text', font);
const altTextId = engine.registerTextFont('lm-alt', font);
engine.setDefaultTextFont(textId);
let mathRoleError = null;
try {
  engine.setDefaultTextFont(fontId);
} catch (error) {
  mathRoleError = error;
}
check(mathRoleError && mathRoleError.kind === 'invalid_argument', 'math font rejected as default text font');
engine.addTextFontFallback(altTextId);
const fontsReport = engine.fonts();
check(fontsReport.schema_version === 'fonts/1', 'fonts report schema');
check(fontsReport.default_text_font_id === textId, 'fonts default text id');
check(fontsReport.text_font_fallbacks.length === 1, 'fonts fallback chain');
check(fontsReport.text_font_fallbacks[0] === altTextId, 'fonts fallback id');
check(
  fontsReport.fonts.length === 3 &&
    fontsReport.fonts[0].role === 'math' &&
    fontsReport.fonts[0].has_math_table === true &&
    fontsReport.fonts[0].units_per_em > 0 &&
    typeof fontsReport.fonts[0].variant_count === 'number' &&
    typeof fontsReport.fonts[0].assembly_count === 'number' &&
    fontsReport.fonts[0].math_constants !== null &&
    Array.isArray(fontsReport.fonts[0].coverage),
  'fonts math entry fields',
);
check(
  fontsReport.fonts[1].in_text_fallback_chain === true &&
    fontsReport.fonts[1].fallback_position === 0 &&
    fontsReport.fonts[2].fallback_position === 1,
  'fonts fallback positions',
);
engine.setTextFontFallbacks([altTextId]);
check(engine.fonts().text_font_fallbacks[0] === altTextId, 'set fallback chain');
engine.clearTextFontFallbacks();
check(engine.fonts().text_font_fallbacks.length === 0, 'clear fallback chain');

console.log('node-smoke: ok');
