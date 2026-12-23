export type InputFormat =
  | "tex"
  | "typst-math"
  | "unicodemath"
  | "mathml"
  | "omml"
  | "ast-json"
  | "auto";

export interface EngineOptions {
  /** Maximum layout cache entries. */
  cacheEntries?: number;
}

export interface LayoutOptions {
  /** Display style at the root formula. */
  display?: boolean;
  /** Input format; defaults to tex for rendering and auto for parsing. */
  format?: InputFormat;
  /** Default color as a CSS hex string for rendering. */
  color?: string;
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

export interface SourceSpan {
  start: number;
  end: number;
}

export interface Diagnostic {
  code: string;
  stage: string;
  severity: "warning" | "info" | "error";
  message: string;
  span: SourceSpan | null;
  input_format: string | null;
  details: unknown;
}

export interface Loss {
  kind: string;
  code: string;
  message: string;
  span: SourceSpan | null;
  path: string | null;
}

export interface SourceMapEntry {
  node_id: number;
  span: SourceSpan;
  input_format: string | null;
}

export interface MathIrNode {
  id: number;
  kind: { type: string } & Record<string, unknown>;
  presentation?: Record<string, unknown>;
  extensions?: Record<string, unknown>;
}

export interface MathIrDocument {
  schema_version: string;
  expression: MathIrNode;
  source_map: SourceMapEntry[];
  diagnostics: Diagnostic[];
  metadata: Record<string, unknown>;
  extensions: Record<string, unknown>;
}

export interface ParseResult {
  format: string;
  document: MathIrDocument;
  diagnostics: Diagnostic[];
  source_map: SourceMapEntry[];
  losses: Loss[];
}

export interface Inspection {
  document: MathIrDocument;
  model: Record<string, unknown>;
  font_metrics: Record<string, unknown>;
  diagnostics: Diagnostic[];
  losses: Loss[];
}

export interface Measurements {
  units: string;
  width: number;
  ascent: number;
  descent: number;
  height: number;
  baseline: number;
  ink_bounds: Record<string, unknown> | null;
  layout_version: number;
  layout_fingerprint: string;
}

export interface ValidationReport {
  valid: boolean;
  format: string | null;
  diagnostics: Diagnostic[];
}

export interface SchemaVersions {
  math_ir: string;
  model: string;
  font_metrics: string;
  tex: string;
  ast_json: string;
  mathml: string;
  unicode_math: string;
  typst_math: string;
  omml: string;
  scene_internal: number;
  layout: number;
  diagnostic: string;
  measurements: string;
}

export interface InputCapability {
  format: string;
  versions: string[];
  supported: string[];
  unsupported: string[];
  unknown_attribute_policy: string;
  loss_codes: string[];
}

export interface CapabilityDeviation {
  platform: string;
  capability: string;
  reason: string;
  impact: string;
}

export interface Capabilities {
  schema_version: string;
  host: string;
  engine_version: string;
  schemas: SchemaVersions;
  inputs: InputCapability[];
  outputs: string[];
  operations: string[];
  features: string[];
  limits: Record<string, number>;
  thread_model: Record<string, unknown>;
  deterministic: boolean;
  deviations: CapabilityDeviation[];
}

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

export function parseMathwrightError(error: Error): MathwrightNativeError;

/**
 * Native Mathwright engine wrapper for OpenHarmony ArkTS.
 * Errors are Error instances named MathwrightError with status, kind, code, stage and optional source fields.
 */
export class MathwrightEngine {
  constructor(opts: EngineOptions);
  registerFont(name: string, data: Uint8Array | ArrayBuffer): number;
  registerTextFont(name: string, data: Uint8Array | ArrayBuffer): number;
  setDefaultMathFont(id: number): void;
  setDefaultTextFont(id: number): void;
  setPreamble(preamble: string): void;
  capabilities(): Capabilities;
  parse(input: string, format: string | undefined, opts: LayoutOptions): ParseResult;
  inspect(input: string, format: string | undefined, opts: LayoutOptions): Inspection;
  measure(input: string, format: string | undefined, opts: LayoutOptions): Measurements;
  validate(input: string, format?: string): ValidationReport;
  layout(input: string, opts: LayoutOptions): SceneInfo;
  sceneToCommands(input: string, opts: LayoutOptions, pxPerEm: number): DrawCommands;
  renderSvg(input: string, opts: LayoutOptions, pxPerEm: number): string;
  renderMathMl(input: string, opts: LayoutOptions): string;
  renderRgba(input: string, opts: LayoutOptions, pxPerEm: number): RgbaResult;
  renderRgbaAsync(
    input: string,
    opts: LayoutOptions,
    pxPerEm: number,
  ): Promise<RgbaResult>;
  renderPngDataUri(input: string, opts: LayoutOptions, pxPerEm: number): string;
  clearCache(): void;
  dispose(): void;
}

export function abiVersion(): number;
