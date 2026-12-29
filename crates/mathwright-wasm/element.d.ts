import type { Measurements } from "./mathwright_wasm.js";

export interface MathwrightFormulaSpan {
  start: number;
  end: number;
}

export interface ByteSpan {
  start: number;
  end: number;
}

export interface MathwrightFormulaIncomplete {
  code: string;
  message: string;
  span: MathwrightFormulaSpan | null;
  byte_span: ByteSpan | null;
}

export interface MathwrightFormulaError {
  name: "MathwrightError";
  status: number;
  kind: string;
  code: string;
  stage: string;
  message: string;
  offset: number | null;
  span: MathwrightFormulaSpan | null;
  byte_span: ByteSpan | null;
  line: number | null;
  column: number | null;
  format: string | null;
  path: string | null;
  details: unknown;
}

export interface MathwrightRenderDetail {
  format: string;
  svg: string;
  display: boolean;
  complete: boolean;
  streaming: boolean;
  incomplete: MathwrightFormulaIncomplete[];
}

export interface MathwrightFormulaElementEventMap {
  "mathwright-render": CustomEvent<MathwrightRenderDetail>;
  "mathwright-error": CustomEvent<MathwrightFormulaError>;
}

export interface MathwrightFormulaElement extends HTMLElement {
  source: string | null;
  format: string;
  display: boolean;
  streaming: boolean;
  selectable: boolean;
  copy: string | null;
  color: string | null;
  fontUrl: string | null;
  preamble: string | null;
  render(): Promise<void>;
  appendSource(chunk: string): void;
  finishStreaming(): Promise<void>;
  getMathML(): string | null;
  getTeX(): string | null;
  getIncomplete(): MathwrightFormulaIncomplete[];
  measure(): Promise<Measurements>;
  addEventListener<K extends keyof MathwrightFormulaElementEventMap>(
    type: K,
    listener: (this: MathwrightFormulaElement, event: MathwrightFormulaElementEventMap[K]) => unknown,
    options?: boolean | AddEventListenerOptions,
  ): void;
  addEventListener(
    type: string,
    listener: EventListenerOrEventListenerObject,
    options?: boolean | AddEventListenerOptions,
  ): void;
  removeEventListener<K extends keyof MathwrightFormulaElementEventMap>(
    type: K,
    listener: (this: MathwrightFormulaElement, event: MathwrightFormulaElementEventMap[K]) => unknown,
    options?: boolean | EventListenerOptions,
  ): void;
  removeEventListener(
    type: string,
    listener: EventListenerOrEventListenerObject,
    options?: boolean | EventListenerOptions,
  ): void;
}

export function defineMathwrightElement(): CustomElementConstructor | undefined;

declare global {
  interface HTMLElementTagNameMap {
    "mathwright-formula": MathwrightFormulaElement;
  }
  var MATHWRIGHT_ELEMENT_AUTO_DEFINE: boolean | undefined;
}
