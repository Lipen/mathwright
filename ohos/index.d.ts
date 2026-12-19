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

export interface DrawCommand {
  d: string;
  fill?: string;
  stroke?: string;
  strokeWidth?: number;
}

export interface DrawCommands {
  width: number;
  height: number;
  items: DrawCommand[];
}

export interface RgbaResult {
  width: number;
  height: number;
  data: Uint8Array;
}

/**
 * Native Mathwright engine wrapper.
 * Errors carry a message prefixed with MW:<code>: or MW:<code>@<offset>:.
 */
export class MathwrightEngine {
  constructor(opts: EngineOptions);
  registerFont(name: string, data: Uint8Array | ArrayBuffer): number;
  registerTextFont(name: string, data: Uint8Array | ArrayBuffer): number;
  setDefaultMathFont(id: number): void;
  capabilitiesJson(): string;
  parseJson(input: string, format?: string): string;
  inspectJson(input: string, format: string | undefined, opts: LayoutOptions): string;
  measureJson(input: string, format: string | undefined, opts: LayoutOptions): string;
  validateJson(input: string, format?: string): string;
  layout(tex: string, opts: LayoutOptions): SceneInfo;
  sceneToCommands(tex: string, opts: LayoutOptions, pxPerEm: number): DrawCommands;
  renderSvg(tex: string, opts: LayoutOptions, pxPerEm: number): string;
  renderRgba(tex: string, opts: LayoutOptions, pxPerEm: number): RgbaResult;
  renderRgbaAsync(
    tex: string,
    opts: LayoutOptions,
    pxPerEm: number,
  ): Promise<RgbaResult>;
  renderPngDataUri(tex: string, opts: LayoutOptions, pxPerEm: number): string;
  dispose(): void;
}

export function abiVersion(): number;
