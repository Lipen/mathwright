'use strict';

// The generated loader picks a local build first, then the platform package
// from optionalDependencies. Keep one exports.<name> line per public symbol so
// CommonJS and named ESM imports resolve identically.
let core;
try {
  core = require('./binding.cjs');
} catch (error) {
  const platform = `${process.platform}-${process.arch}`;
  const supported =
    'linux-x64-gnu, linux-arm64-gnu, darwin-x64, darwin-arm64, win32-x64-msvc';
  const detail = error && error.message ? error.message : String(error);
  const wrapped = new Error(
    `mathwright: no native binding for ${platform}; supported platforms: ${supported}; install @mathwright/core or the matching @mathwright/core-<platform> package. ${detail}`,
  );
  wrapped.cause = error;
  throw wrapped;
}

const ERROR_KINDS = {
  1: 'invalid_argument',
  2: 'parse',
  3: 'unsupported',
  4: 'missing_glyph',
  5: 'font',
  6: 'resource_limit',
  7: 'scene',
  8: 'render',
  9: 'internal',
  10: 'ir',
  11: 'frontend',
  12: 'cancelled',
  13: 'io',
};

function errorStage(status) {
  switch (status) {
    case 1:
    case 9:
    case 12:
    case 13:
      return 'host';
    case 2:
    case 3:
    case 11:
      return 'input';
    case 4:
    case 5:
      return 'font';
    case 7:
      return 'scene';
    case 8:
      return 'render';
    case 10:
      return 'ir';
    default:
      return 'host';
  }
}

function parseMathwrightError(error) {
  if (error && typeof error === 'object' && typeof error.status === 'number') {
    const result = {
      status: error.status,
      kind: typeof error.kind === 'string' ? error.kind : ERROR_KINDS[error.status] || 'internal',
      code: typeof error.code === 'string' ? error.code : ERROR_KINDS[error.status] || 'internal',
      stage: typeof error.stage === 'string' ? error.stage : errorStage(error.status),
      message: typeof error.message === 'string' ? error.message : '',
    };
    if (typeof error.offset === 'number') result.offset = error.offset;
    if (error.span && typeof error.span.start === 'number' && typeof error.span.end === 'number') {
      result.span = { start: error.span.start, end: error.span.end };
    }
    if (typeof error.format === 'string') result.format = error.format;
    if (typeof error.path === 'string') result.path = error.path;
    if (error.details !== undefined) result.details = error.details;
    return result;
  }
  const message = error && typeof error.message === 'string' ? error.message : String(error ?? '');
  const match = /^MW:(\d+)(?:@(\d+))?:(.*)$/s.exec(message);
  if (!match) {
    return { status: 9, kind: 'internal', code: 'internal', stage: 'host', message };
  }
  const status = Number(match[1]);
  const kind = ERROR_KINDS[status] || 'internal';
  const result = { status, kind, code: kind, stage: errorStage(status), message: match[3] };
  if (match[2] !== undefined) result.offset = Number(match[2]);
  return result;
}

exports.MathwrightEngine = core.MathwrightEngine;
exports.version = core.version;
exports.abiVersion = core.abiVersion;
exports.parseMathwrightError = parseMathwrightError;
