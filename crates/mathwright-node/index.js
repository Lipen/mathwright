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
  12: 'io',
};

function errorStage(status) {
  switch (status) {
    case 1:
    case 9:
    case 12:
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

function parseSpan(value) {
  if (value && typeof value.start === 'number' && typeof value.end === 'number') {
    return { start: value.start, end: value.end };
  }
  return null;
}

function parseMathwrightError(error) {
  if (error && typeof error === 'object' && typeof error.status === 'number') {
    const result = {
      status: error.status,
      kind: typeof error.kind === 'string' ? error.kind : ERROR_KINDS[error.status] || 'internal',
      code: typeof error.code === 'string' ? error.code : ERROR_KINDS[error.status] || 'internal',
      stage: typeof error.stage === 'string' ? error.stage : errorStage(error.status),
      message: typeof error.message === 'string' ? error.message : '',
      line: typeof error.line === 'number' ? error.line : null,
      column: typeof error.column === 'number' ? error.column : null,
      span: parseSpan(error.span),
      byte_span: parseSpan(error.byte_span),
      format: typeof error.format === 'string' ? error.format : null,
      path: typeof error.path === 'string' ? error.path : null,
      details: error.details !== undefined ? error.details : null,
    };
    if (typeof error.name === 'string') result.name = error.name;
    return result;
  }
  const message = error && typeof error.message === 'string' ? error.message : String(error ?? '');
  const match = /^MW:(\d+)(?:@(\d+))?:(.*)$/s.exec(message);
  if (!match) {
    return {
      status: 9,
      kind: 'internal',
      code: 'internal',
      stage: 'host',
      message,
      line: null,
      column: null,
      span: null,
      byte_span: null,
      format: null,
      path: null,
      details: null,
    };
  }
  const status = Number(match[1]);
  const kind = ERROR_KINDS[status] || 'internal';
  const result = {
    status,
    kind,
    code: kind,
    stage: errorStage(status),
    message: match[3],
    line: null,
    column: null,
    span: null,
    byte_span: null,
    format: null,
    path: null,
    details: null,
  };
  if (match[2] !== undefined) {
    const offset = Number(match[2]);
    result.span = { start: offset, end: offset };
  }
  return result;
}

exports.MathwrightEngine = core.MathwrightEngine;
exports.version = core.version;
exports.abiVersion = core.abiVersion;
exports.parseMathwrightError = parseMathwrightError;
