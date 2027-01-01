import type { Diagnostic, Measurements } from "./mathwright_wasm.js";

export interface SsrTextFont {
  url: string;
  bytes: Uint8Array;
}

export interface SsrOptions {
  format?: string;
  display?: boolean;
  fit?: "scroll" | "scale";
  wrapWidth?: number;
  wrapAlign?: "left" | "center";
  color?: string;
  ariaLabel?: string;
  selectable?: boolean;
  copy?: string;
  preamble?: string;
  font?: Uint8Array;
  fontUrl?: string;
  textFonts?: SsrTextFont[];
}

export interface FormulaSvgResult {
  svg: string;
  mathml: string;
  tex: string;
  measurements: Measurements;
  warnings: Diagnostic[];
}

export function renderFormulaSvg(input: string, options?: SsrOptions): Promise<FormulaSvgResult>;

export function renderFormulaHtml(input: string, options?: SsrOptions): Promise<string>;

export const SSR_SCHEMA: number;
