import native from 'libmathwright_ohos.so';

export interface MathwrightNativeError {
  name?: string;
  status: number;
  kind: string;
  code: string;
  stage: string;
  message: string;
  line?: number | null;
  column?: number | null;
  offset?: number;
  span?: { start: number; end: number };
  byte_span?: { start: number; end: number };
  command?: string;
  limitName?: string;
  limit?: number;
  actual?: number;
  glyphFont?: number;
  glyphCodePoint?: number;
  glyphId?: number;
  glyphName?: string;
  context?: string;
  format?: string;
  path?: string;
  details?: Object;
  hostLocal?: boolean;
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
  offset?: number;
  span?: { start: number; end: number };
  byte_span?: { start: number; end: number };
  command?: string;
  limitName?: string;
  limit?: number;
  actual?: number;
  glyphFont?: number;
  glyphCodePoint?: number;
  glyphId?: number;
  glyphName?: string;
  context?: string;
  format?: string;
  path?: string;
  details?: Object;
  hostLocal?: boolean;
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
  if (typeof candidate.offset === 'number') {
    result.offset = candidate.offset;
  }
  if (candidate.span !== undefined) {
    result.span = candidate.span;
  }
  if (candidate.byte_span !== undefined) {
    result.byte_span = candidate.byte_span;
  }
  if (typeof candidate.command === 'string') {
    result.command = candidate.command;
  }
  if (typeof candidate.limitName === 'string') {
    result.limitName = candidate.limitName;
  }
  if (typeof candidate.limit === 'number') {
    result.limit = candidate.limit;
  }
  if (typeof candidate.actual === 'number') {
    result.actual = candidate.actual;
  }
  if (typeof candidate.glyphFont === 'number') {
    result.glyphFont = candidate.glyphFont;
  }
  if (typeof candidate.glyphCodePoint === 'number') {
    result.glyphCodePoint = candidate.glyphCodePoint;
  }
  if (typeof candidate.glyphId === 'number') {
    result.glyphId = candidate.glyphId;
  }
  if (typeof candidate.glyphName === 'string') {
    result.glyphName = candidate.glyphName;
  }
  if (typeof candidate.context === 'string') {
    result.context = candidate.context;
  }
  if (typeof candidate.format === 'string') {
    result.format = candidate.format;
  }
  if (typeof candidate.path === 'string') {
    result.path = candidate.path;
  }
  if (candidate.details !== undefined) {
    result.details = candidate.details;
  }
  if (candidate.hostLocal === true) {
    result.hostLocal = true;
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
    };
    copyOptionalFields(candidate, result);
    return result;
  }
  if (candidate.code === 'cancelled' || candidate.hostLocal === true) {
    const result: MathwrightNativeError = {
      status: 0,
      kind: candidate.kind ?? 'host_cancelled',
      code: 'cancelled',
      stage: candidate.stage ?? 'host',
      message: candidate.message ?? 'cancelled',
      hostLocal: true,
    };
    copyOptionalFields(candidate, result);
    result.status = 0;
    result.hostLocal = true;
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
  };
  if (match[2] !== undefined) {
    result.offset = Number(match[2]);
  }
  return result;
}

export const MathwrightEngine = native.MathwrightEngine;
export const version = native.version;
export const abiVersion = native.abiVersion;
export default native;
