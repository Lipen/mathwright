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
  /** Total advance width in em. */
  width: number;
  /** Height above baseline in em. */
  ascent: number;
  /** Depth below baseline in em. */
  descent: number;
}

export interface RgbaResult {
  /** Width in pixels. */
  width: number;
  /** Height in pixels. */
  height: number;
  /** Straight RGBA bytes. */
  data: Uint8Array;
}

export interface DrawCommand {
  /** SVG-compatible path data. */
  d: string;
  /** Fill color as a CSS hex string. */
  fill?: string;
  /** Stroke color as a CSS hex string. */
  stroke?: string;
  /** Stroke width in pixels. */
  strokeWidth?: number;
}

export interface DrawCommands {
  /** Canvas width in pixels. */
  width: number;
  /** Canvas height in pixels. */
  height: number;
  /** Commands in paint order. */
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

export interface MathwrightErrorInfo {
  status: number;
  kind: string;
  code: string;
  stage: string;
  message: string;
  offset?: number;
  span?: SourceSpan;
  format?: string;
  path?: string;
  details?: unknown;
}

export interface MathwrightError extends Error, MathwrightErrorInfo {
  name: "MathwrightError";
}

export function parseMathwrightError(error: Error): MathwrightErrorInfo;

export class MathwrightEngine {
  constructor(options?: EngineOptions);
  registerFont(name: string, data: Uint8Array): number;
  registerTextFont(name: string, data: Uint8Array): number;
  setDefaultMathFont(id: number): void;
  setDefaultTextFont(id: number): void;
  setPreamble(preamble: string): void;
  capabilities(): Capabilities;
  parse(input: string, format?: InputFormat, opts?: LayoutOptions): ParseResult;
  inspect(input: string, format?: InputFormat, opts?: LayoutOptions): Inspection;
  measure(input: string, format?: InputFormat, opts?: LayoutOptions): Measurements;
  validate(input: string, format?: InputFormat): ValidationReport;
  layout(input: string, opts?: LayoutOptions): SceneInfo;
  sceneToCommands(input: string, opts: LayoutOptions | null | undefined, pxPerEm: number): DrawCommands;
  renderSvg(input: string, opts: LayoutOptions | null | undefined, pxPerEm: number): string;
  renderMathMl(input: string, opts?: LayoutOptions | null): string;
  renderRgba(input: string, opts: LayoutOptions | null | undefined, pxPerEm: number): RgbaResult;
  renderPdf(input: string, opts: LayoutOptions | null | undefined, ptPerEm: number): Buffer;
  clearCache(): void;
}

export function version(): string;
export function abiVersion(): number;
