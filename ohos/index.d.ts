export type InputFormat =
  | "tex"
  | "typst-math"
  | "unicodemath"
  | "mathml"
  | "omml"
  | "ast-json"
  | "auto";

export interface EngineOptions {
  /** Maximum layout cache entries. Zero is a literal limit. */
  cacheEntries?: number;
}

export interface Limits {
  maxInputBytes: number;
  maxSceneItems: number;
  maxRecursionDepth: number;
  maxDepth: number;
  maxNodes: number;
  maxSourceMapEntries: number;
  maxFonts: number;
  maxFontBytes: number;
  maxGridRows: number;
  maxGridColumns: number;
  maxOutputBytes: number;
  maxAssemblyExtenders: number;
  maxDimensionPx: number;
  maxPixels: number;
  maxFontSizePx: number;
  maxCacheEntries: number;
}

export type LimitsInput = Partial<Limits>;
export interface LimitsOptions extends LimitsInput {}

export interface LimitsProfileInfo {
  name: "default" | "untrusted" | "editor";
  limits: Limits;
}

export interface InspectOptions {
  sections?: string[];
  depth?: number;
  limit?: number;
  offset?: number;
}

export interface Viewport {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface ViewportOptions {
  x?: number;
  y?: number;
  width?: number;
  height?: number;
}

export interface LayoutOptions {
  /** Display style at the root formula. */
  display?: boolean;
  /** Input format; defaults to tex for every convenience API. */
  format?: InputFormat;
  /** Default color as a CSS hex string for rendering. */
  color?: string;
  /** Request-scoped TeX preamble; never mutates the engine preamble. */
  preamble?: string;
  /** Partial limits override for this request only. */
  limits?: LimitsInput;
  /** Nested inspection filter. */
  inspect?: InspectOptions;
  sections?: string[];
  depth?: number;
  limit?: number;
  offset?: number;
  /** Render color mode; SVG defaults to currentColor when no color is given. */
  colorMode?: "resolved" | "currentColor";
  background?: string;
  precisionDigits?: number;
  includeTitleTex?: boolean;
  includeTitle?: boolean;
  roleImgAria?: boolean;
  units?: "px" | "em";
  paint?: "resolved" | "theme";
  cull?: boolean;
  /** Viewport in scene em with y pointing up. */
  viewport?: Viewport;
  pxPerEm?: number;
  widthPx?: number;
  heightPx?: number;
  premultiplied?: boolean;
  includeItems?: boolean;
  mode?: "path";
}

export type RequestOptions = LayoutOptions;
export type RenderOptions = LayoutOptions;
export type DrawOptions = LayoutOptions;
export type TraceOptions = LayoutOptions;

export interface SceneInfo {
  width: number;
  ascent: number;
  descent: number;
  warnings: Diagnostic[];
}

export interface SvgResult {
  svg: string;
  warnings: Diagnostic[];
}

export interface MathMlResult {
  mathml: string;
  warnings: Diagnostic[];
}

export interface RgbaResult {
  width: number;
  height: number;
  row_stride: number;
  pixel_format: string;
  color_space: string;
  premultiplied: boolean;
  data: Uint8Array;
  warnings: Diagnostic[];
}

export interface PngDataUriResult {
  dataUri: string;
  warnings: Diagnostic[];
}

export interface DrawCommand {
  d: string;
  fill?: string;
  stroke?: string;
  stroke_width?: number;
}

export interface DrawCommands {
  schema_version: string;
  units: "px" | "em";
  paint: "resolved" | "theme";
  px_per_em?: number;
  width: number;
  height: number;
  ascent: number;
  descent: number;
  items: DrawCommand[];
}

export interface SourceSpan {
  start: number;
  end: number;
}

export interface InkBounds {
  left: number;
  right: number;
  bottom: number;
  top: number;
}

export interface Diagnostic {
  code: string;
  stage: string;
  severity: "warning" | "info" | "error";
  message: string;
  span: SourceSpan | null;
  line?: number;
  column?: number;
  input_format: string | null;
  details?: unknown;
  command?: string;
  limit_name?: string;
  limit?: number;
  actual?: number;
  glyph_font?: number;
  glyph_code_point?: number;
  glyph_id?: number;
  glyph_name?: string;
  context?: string;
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
  schema_version: string;
  format: string;
  document: MathIrDocument;
  diagnostics: Diagnostic[];
  source_map: SourceMapEntry[];
}

export interface Inspection {
  schema_version: string;
  document: MathIrDocument;
  model: Record<string, unknown>;
  font_metrics: Record<string, unknown>;
  diagnostics: Diagnostic[];
  pagination?: Record<string, unknown>;
}

export interface Measurements {
  schema_version: string;
  units: string;
  width: number;
  ascent: number;
  descent: number;
  height: number;
  baseline: number;
  ink_bounds: InkBounds | null;
  layout_fingerprint: string;
}

export interface ValidationReport {
  schema_version: string;
  valid: boolean;
  format: string | null;
  diagnostics: Diagnostic[];
}

export interface FontDescription {
  id: number;
  name: string;
  role: "math" | "text";
  fingerprint: string;
  units_per_em: number;
  glyph_count: number;
  has_math_table: boolean;
  code_point_count: number;
  in_text_fallback_chain: boolean;
  fallback_position: number | null;
}

export interface FontsReport {
  schema_version: string;
  default_math_font_id: number | null;
  default_text_font_id: number | null;
  text_font_fallbacks: number[];
  fonts: FontDescription[];
}

export interface TraceBlock {
  id: number;
  parent: number | null;
  role: string;
  ir_node: number | null;
  source_span: SourceSpan | null;
  item_range: SourceSpan;
  group_index: number | null;
  x: number;
  baseline: number;
  width: number;
  ascent: number;
  descent: number;
  ink_bounds: InkBounds | null;
}

export interface TraceItem {
  index: number;
  block_id: number;
  bounds: InkBounds;
  generated: boolean;
}

export interface TraceTextRun {
  block_id: number;
  item_range: SourceSpan;
  text: string;
}

export interface Trace {
  schema_version: string;
  units: "em";
  width: number;
  ascent: number;
  descent: number;
  blocks: TraceBlock[];
  items: TraceItem[];
  text_runs: TraceTextRun[];
}

export interface HitTestResult {
  block_id: number;
  item_index: number | null;
  source_span: SourceSpan | null;
  hit: boolean;
  fallback: boolean;
}

export interface SelectionRect {
  block_id: number;
  left: number;
  right: number;
  bottom: number;
  top: number;
}

export interface SchemaVersions {
  math_ir: string;
  model: string;
  font_metrics: string;
  fonts: string;
  tex: string;
  ast_json: string;
  mathml: string;
  unicode_math: string;
  typst_math: string;
  omml: string;
  diagnostic: string;
  measurements: string;
  draw_commands: string;
  trace: string;
  parsed_input: string;
  inspection: string;
  validation: string;
}

export interface InputCapability {
  format: string;
  profile: string;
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

export interface CapabilityLimits {
  max_input_bytes: number;
  max_scene_items: number;
  max_recursion_depth: number;
  max_depth: number;
  max_nodes: number;
  max_source_map_entries: number;
  max_fonts: number;
  max_font_bytes: number;
  max_grid_rows: number;
  max_grid_columns: number;
  max_output_bytes: number;
  max_assembly_extenders: number;
  max_dimension_px: number;
  max_pixels: number;
  max_font_size_px: number;
  max_cache_entries: number;
}

export interface Capabilities {
  schema_version: string;
  host: string;
  engine_version: string;
  schemas: SchemaVersions;
  internal: { scene: number; layout: number };
  inputs: InputCapability[];
  outputs: string[];
  operations: string[];
  features: string[];
  limits: CapabilityLimits;
  limits_profiles: Array<{ name: string; limits: CapabilityLimits }>;
  thread_model: { parallel_calls: boolean; serialized_access: boolean; notes: string };
  deterministic: boolean;
  deviations: CapabilityDeviation[];
}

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

export function parseMathwrightError(error: Error): MathwrightNativeError;

/**
 * Native Mathwright engine wrapper for OpenHarmony ArkTS.
 * Errors are Error instances named MathwrightError with status, kind, code, stage, typed fields,
 * UTF-16 offset/span in source text and byte_span for wire comparison.
 */
export class MathwrightEngine {
  constructor(opts?: EngineOptions);
  registerFont(name: string, data: Uint8Array | ArrayBuffer): number;
  registerTextFont(name: string, data: Uint8Array | ArrayBuffer): number;
  setDefaultMathFont(id: number): void;
  setDefaultTextFont(id: number): void;
  addTextFontFallback(id: number): void;
  setTextFontFallbacks(ids: number[]): void;
  clearTextFontFallbacks(): void;
  fonts(): FontsReport;
  limits(): Limits;
  setLimits(limits: LimitsInput): void;
  defaultLimits(): Limits;
  resetLimits(): void;
  limitsProfiles(): LimitsProfileInfo[];
  setPreamble(preamble: string): void;
  capabilities(): Capabilities;
  parse(
    input: string,
    format?: string,
    opts?: LayoutOptions,
  ): ParseResult;
  inspect(
    input: string,
    format?: string,
    opts?: LayoutOptions,
  ): Inspection;
  measure(
    input: string,
    format?: string,
    opts?: LayoutOptions,
  ): Measurements;
  validate(
    input: string,
    format?: string,
    opts?: LayoutOptions,
  ): ValidationReport;
  layout(input: string, opts?: LayoutOptions): SceneInfo;
  sceneToCommands(
    input: string,
    opts?: LayoutOptions,
    pxPerEm?: number,
  ): DrawCommands;
  renderSvg(input: string, opts?: LayoutOptions, pxPerEm?: number): SvgResult;
  renderMathMl(input: string, opts?: LayoutOptions): MathMlResult;
  renderRgba(input: string, opts?: LayoutOptions, pxPerEm?: number): RgbaResult;
  renderRgbaAsync(
    input: string,
    opts?: LayoutOptions,
    pxPerEm?: number,
  ): Promise<RgbaResult>;
  renderPngDataUri(
    input: string,
    opts?: LayoutOptions,
    pxPerEm?: number,
  ): PngDataUriResult;
  /** Builds `trace/1`; pass `includeItems: false` to omit the per-item bounds array. */
  trace(input: string, opts?: LayoutOptions): Trace;
  /** Hit-tests a scene-space point in `em` with y pointing up. */
  hitTest(
    input: string,
    x: number,
    y: number,
    opts?: LayoutOptions,
  ): HitTestResult;
  /** `start` and `end` are UTF-8 byte offsets matching `trace` `source_span`. */
  selectionRects(
    input: string,
    start: number,
    end: number,
    opts?: LayoutOptions,
  ): SelectionRect[];
  clearCache(): void;
  dispose(): void;
}

export function version(): string;
export function abiVersion(): number;
