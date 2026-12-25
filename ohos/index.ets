import native from 'libmathwright_ohos.so';

export interface MathwrightNativeError {
  name?: string;
  status: number;
  kind: string;
  code: string;
  stage: string;
  message: string;
  line: number | null;
  column: number | null;
  span: { start: number; end: number } | null;
  byte_span: { start: number; end: number } | null;
  format: string | null;
  path: string | null;
  details: Object | null;
}

interface MathwrightErrorLike {
  name?: string;
  message?: string;
  status?: number;
  kind?: string;
  code?: string;
  stage?: string;
  line?: number | null;
  column?: number | null;
  span?: { start: number; end: number } | null;
  byte_span?: { start: number; end: number } | null;
  format?: string | null;
  path?: string | null;
  details?: Object | null;
}

function kindForStatus(status: number): string {
  switch (status) {
    case 1: return 'invalid_argument';
    case 2: return 'parse';
    case 3: return 'unsupported';
    case 4: return 'missing_glyph';
    case 5: return 'font';
    case 6: return 'resource_limit';
    case 7: return 'scene';
    case 8: return 'render';
    case 9: return 'internal';
    case 10: return 'ir';
    case 11: return 'frontend';
    case 12: return 'io';
    default: return 'internal';
  }
}

function stageForStatus(status: number): string {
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

function copyOptionalFields(candidate: MathwrightErrorLike, result: MathwrightNativeError): void {
  if (typeof candidate.name === 'string') {
    result.name = candidate.name;
  }
  if (candidate.line !== undefined) {
    result.line = typeof candidate.line === 'number' ? candidate.line : null;
  }
  if (candidate.column !== undefined) {
    result.column = typeof candidate.column === 'number' ? candidate.column : null;
  }
  if (candidate.span !== undefined) {
    result.span = candidate.span === null ? null : { start: candidate.span.start, end: candidate.span.end };
  }
  if (candidate.byte_span !== undefined) {
    result.byte_span = candidate.byte_span === null
      ? null
      : { start: candidate.byte_span.start, end: candidate.byte_span.end };
  }
  if (candidate.format !== undefined) {
    result.format = typeof candidate.format === 'string' ? candidate.format : null;
  }
  if (candidate.path !== undefined) {
    result.path = typeof candidate.path === 'string' ? candidate.path : null;
  }
  if (candidate.details !== undefined) {
    result.details = candidate.details;
  }
}

export function parseMathwrightError(error: Error): MathwrightNativeError {
  const candidate = error as MathwrightErrorLike;
  if (typeof candidate.status === 'number') {
    const result: MathwrightNativeError = {
      status: candidate.status,
      kind: candidate.kind ?? kindForStatus(candidate.status),
      code: candidate.code ?? kindForStatus(candidate.status),
      stage: candidate.stage ?? stageForStatus(candidate.status),
      message: candidate.message ?? '',
      line: typeof candidate.line === 'number' ? candidate.line : null,
      column: typeof candidate.column === 'number' ? candidate.column : null,
      span: candidate.span ?? null,
      byte_span: candidate.byte_span ?? null,
      format: candidate.format ?? null,
      path: candidate.path ?? null,
      details: candidate.details ?? null,
    };
    copyOptionalFields(candidate, result);
    return result;
  }
  if (candidate.code === 'cancelled') {
    const result: MathwrightNativeError = {
      status: 0,
      kind: candidate.kind ?? 'host_cancelled',
      code: 'cancelled',
      stage: candidate.stage ?? 'host',
      message: candidate.message ?? 'cancelled',
      line: null,
      column: null,
      span: null,
      byte_span: null,
      format: null,
      path: null,
      details: null,
    };
    copyOptionalFields(candidate, result);
    return result;
  }
  const message = candidate.message ?? '';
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
  const kind = kindForStatus(status);
  const result: MathwrightNativeError = {
    status,
    kind,
    code: kind,
    stage: stageForStatus(status),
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

export const MathwrightEngine = native.MathwrightEngine;
export const version = native.version;
export const abiVersion = native.abiVersion;
export default native;
