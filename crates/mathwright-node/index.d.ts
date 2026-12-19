export interface EngineOptions {
  cacheEntries?: number;
}

export interface LayoutOptions {
  display?: boolean;
}

export interface SceneInfo {
  width: number;
  ascent: number;
  descent: number;
}

export interface RgbaResult {
  width: number;
  height: number;
  data: Uint8Array;
}

export interface ValidationReport {
  valid: boolean;
  format: string | null;
  diagnostics: Array<Record<string, unknown>>;
}

export class MathwrightEngine {
  constructor(options?: EngineOptions);
  registerFont(name: string, data: Uint8Array): number;
  registerTextFont(name: string, data: Uint8Array): number;
  setDefaultMathFont(id: number): void;
  capabilities(): Record<string, unknown>;
  parse(input: string, format?: string, opts?: LayoutOptions): Record<string, unknown>;
  inspect(input: string, format?: string, opts?: LayoutOptions): Record<string, unknown>;
  measure(input: string, format?: string, opts?: LayoutOptions): Record<string, unknown>;
  validate(input: string, format?: string): ValidationReport;
  layout(tex: string, opts?: LayoutOptions): SceneInfo;
  sceneToCommands(tex: string, opts: LayoutOptions | null, pxPerEm: number): Record<string, unknown>;
  renderSvg(tex: string, opts: LayoutOptions | null, pxPerEm: number): string;
  renderMathMl(tex: string, opts?: LayoutOptions): string;
  renderRgba(tex: string, opts: LayoutOptions | null, pxPerEm: number): RgbaResult;
  renderPdf(tex: string, opts: LayoutOptions | null, ptPerEm: number): Buffer;
  clearCache(): void;
}

export function version(): string;
export function abiVersion(): number;
