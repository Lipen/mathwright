import native from 'libmathwright_ohos.so';

export interface MathwrightNativeError {
  status: number;
  kind: string;
  code: string;
  stage: string;
  message: string;
  offset?: number;
  span?: { start: number; end: number };
  format?: string;
  path?: string;
  details?: Object;
}

interface MathwrightErrorLike {
  message?: string;
  status?: number;
  kind?: string;
  code?: string;
  stage?: string;
  offset?: number;
  span?: { start: number; end: number };
  format?: string;
  path?: string;
  details?: Object;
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
    case 12: return 'cancelled';
    case 13: return 'io';
    default: return 'internal';
  }
}

function stageForStatus(status: number): string {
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
    if (typeof candidate.offset === 'number') {
      result.offset = candidate.offset;
    }
    if (candidate.span !== undefined) {
      result.span = candidate.span;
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
export const abiVersion = native.abiVersion;
export default native;
