import native from 'libmathwright_ohos.so';

export interface MathwrightNativeError {
  code: number;
  offset?: number;
  message: string;
}

export function parseMathwrightError(error: Error): MathwrightNativeError {
  const message = error.message ?? '';
  const match = /^MW:(\d+)(?:@(\d+))?:(.*)$/s.exec(message);
  if (!match) {
    return { code: 9, message };
  }
  const code = Number(match[1]);
  const offset = match[2] === undefined ? undefined : Number(match[2]);
  return { code, offset, message: match[3] };
}

export const MathwrightEngine = native.MathwrightEngine;
export const abiVersion = native.abiVersion;
export default native;
