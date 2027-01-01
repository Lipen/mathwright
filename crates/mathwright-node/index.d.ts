export type InputFormat =
  | "tex"
  | "typst-math"
  | "unicodemath"
  | "mathml"
  | "omml"
  | "asciimath"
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
  name: "default" | "untrusted";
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

export interface LayoutOptions extends RequestOptions {
  /** Default color as a CSS hex string for rendering. */
  color?: string;
  /** Optional display root row wrapping width in em; requires display. */
  wrapWidth?: number;
  /** Optional display wrap alignment; requires wrapWidth. */
  wrapAlign?: "left" | "center";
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
  title?: string;
  paddingPt?: number;
  mode?: "path";
}

export type RenderOptions = LayoutOptions;
export type DrawOptions = LayoutOptions;

export interface RequestOptions {
  /** Display style at the root formula. */
  display?: boolean;
  /** Input format; defaults to tex for every convenience API. */
  format?: InputFormat;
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
}

export type TextExportFormat = "tex" | "unicodemath" | "omml";

export interface TextExportLoss {
  code: string;
  node_id: number;
  message: string;
}

export interface TextExportResult {
  text: string;
  format: TextExportFormat;
  losses: TextExportLoss[];
  warnings: Diagnostic[];
}

export interface SpeechKind {
  type: string;
  [key: string]: unknown;
}

export interface SpeechNode {
  node: number | null;
  span: SourceSpan | null;
  kind: SpeechKind;
  children: SpeechNode[];
}

export interface SpeechDocument {
  schema_version: "speech/1";
  root: SpeechNode;
}

export interface SpeechResult {
  text: string;
  document: SpeechDocument;
  warnings: Diagnostic[];
}

export interface SceneInfo {
  /** Total advance width in em. */
  width: number;
  /** Height above baseline in em. */
  ascent: number;
  /** Depth below baseline in em. */
  descent: number;
  /** Non-fatal warnings produced while laying out the input. */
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

export interface DrawCommand {
  /** SVG-compatible path data. */
  d: string;
  /** Fill color as a CSS hex string or `currentColor` in theme paint mode. */
  fill?: string;
  /** Stroke color as a CSS hex string or `currentColor` in theme paint mode. */
  stroke?: string;
  /** Stroke width in output units. */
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
  format?: string;
  path?: string;
  details?: unknown;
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
  fonts: FontsReport;
  diagnostics: Diagnostic[];
  pagination?: Record<string, unknown>;
}

export interface InlineFragmentPath {
  d: string;
  fill?: string;
  stroke?: string;
  stroke_width?: number;
}

export interface InlineFragment {
  index: number;
  span?: SourceSpan;
  byte_span?: SourceSpan;
  width: number;
  ascent: number;
  descent: number;
  baseline: number;
  paths: InlineFragmentPath[];
}

export interface InlineGap {
  after: number;
  width: number;
  break_before: "forbidden" | "allowed" | "good" | "priority";
}

export interface InlineFragments {
  schema_version: string;
  units: "em";
  paint: "theme";
  width: number;
  ascent: number;
  descent: number;
  fragments: InlineFragment[];
  gaps: InlineGap[];
  warnings: Diagnostic[];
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
  has_math_table: boolean;
  fingerprint: string;
  units_per_em: number;
  glyph_count: number;
  code_point_count: number;
  variant_count: number | null;
  assembly_count: number | null;
  math_constants: Record<string, number> | null;
  coverage: Array<{
    ch: string;
    variant: string;
    covered: boolean;
    glyph: number | null;
  }>;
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

export interface SchemaVersions {
  math_ir: string;
  model: string;
  fonts: string;
  tex: string;
  ast_json: string;
  mathml: string;
  unicode_math: string;
  typst_math: string;
  omml: string;
  ascii_math: string;
  diagnostic: string;
  measurements: string;
  draw_commands: string;
  inline_fragments: string;
  parsed_input: string;
  inspection: string;
  validation: string;
  speech: string;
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
  inputs: InputCapability[];
  outputs: string[];
  limits: CapabilityLimits;
  limits_profiles: Array<{ name: "default" | "untrusted"; limits: CapabilityLimits }>;
  thread_model: { parallel_calls: boolean; serialized_access: boolean; notes: string };
  deterministic: boolean;
}

export interface MathwrightErrorInfo {
  name?: string;
  status: number;
  kind: string;
  code: string;
  stage: string;
  message: string;
  line: number | null;
  column: number | null;
  span: SourceSpan | null;
  byte_span: SourceSpan | null;
  format: string | null;
  path: string | null;
  details: unknown | null;
}

export interface MathwrightError extends Error, MathwrightErrorInfo {
  name: "MathwrightError";
  message: string;
  span: SourceSpan | null;
  byte_span: SourceSpan | null;
  line: number | null;
  column: number | null;
  format: string | null;
  path: string | null;
  details: unknown | null;
}

export function parseMathwrightError(error: Error): MathwrightErrorInfo;

export class MathwrightEngine {
  constructor(options?: EngineOptions);
  registerFont(name: string, data: Uint8Array): number;
  registerTextFont(name: string, data: Uint8Array): number;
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
  parse(input: string, format?: InputFormat | null, opts?: RequestOptions | null): ParseResult;
  inspect(input: string, format?: InputFormat | null, opts?: LayoutOptions | null): Inspection;
  measure(input: string, format?: InputFormat | null, opts?: LayoutOptions | null): Measurements;
  validate(
    input: string,
    format?: InputFormat | null,
    opts?: RequestOptions | null,
  ): ValidationReport;
  layout(input: string, opts?: LayoutOptions | null): SceneInfo;
  inlineFragments(
    input: string,
    format?: InputFormat | null,
    opts?: LayoutOptions | null,
  ): InlineFragments;
  sceneToCommands(
    input: string,
    opts?: DrawOptions | null,
    pxPerEm?: number,
  ): DrawCommands;
  renderSvg(input: string, opts?: RenderOptions | null, pxPerEm?: number): SvgResult;
  renderMathMl(input: string, opts?: RequestOptions | null): MathMlResult;
  exportText(
    input: string,
    to?: TextExportFormat | null,
    opts?: RequestOptions | null,
  ): TextExportResult;
  speech(input: string, opts?: RequestOptions | null): SpeechResult;
  renderRgba(input: string, opts?: RenderOptions | null, pxPerEm?: number): RgbaResult;
  renderPdf(input: string, opts?: RenderOptions | null, ptPerEm?: number): Buffer;
  clearCache(): void;
}

export function version(): string;
export function abiVersion(): number;
