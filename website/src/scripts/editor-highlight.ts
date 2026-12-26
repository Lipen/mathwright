export interface HighlightRule {
  pattern: RegExp;
  classes: string[];
}

export const HIGHLIGHT_RULES: Record<string, HighlightRule> = {
  tex: {
    pattern: /(%[^\n]*)|(\\(?:[a-zA-Z@]+|.))|(\d+(?:\.\d+)?)|([{}^_])|([+\-*/=<>|!&,:;])/g,
    classes: ["tok-comment", "tok-command", "tok-number", "tok-brace", "tok-operator"],
  },
  "typst-math": {
    pattern: /(\/\/[^\n]*)|(#[A-Za-z][A-Za-z0-9-]*)|("(?:[^"\\]|\\.)*")|(\d+(?:\.\d+)?)|([()\[\]{}^_])|([+\-*/=<>|!&,:;])/g,
    classes: ["tok-comment", "tok-command", "tok-string", "tok-number", "tok-brace", "tok-operator"],
  },
  unicodemath: {
    pattern: /(%[^\n]*)|(\\(?:[a-zA-Z@]+|.))|(\d+(?:\.\d+)?)|([{}()\[\]^_])|([+\-*/=<>|!&,:;±×÷≤≥≠≈∞∑∏∫√])/g,
    classes: ["tok-comment", "tok-command", "tok-number", "tok-brace", "tok-operator"],
  },
  asciimath: {
    pattern: /("(?:[^"\\]|\\.)*")|(\b(?:sqrt|root|frac|binom|text|color|hat|bar|vec|tilde|dot|ddot|ul|overarc|obrace|ubrace|cancel|abs|norm|floor|ceil|bb|bbb|cc|tt|fr|sf|sum|prod|int|iint|iiint|oint|lim|sin|cos|tan|log|ln|exp|max|min|alpha|beta|gamma|delta|theta|lambda|mu|nu|pi|rho|sigma|phi|psi|omega|in|sub|sup|sube|supe|oo|xx)\b)|(\d+(?:\.\d+)?)|([{}()\[\]^_])|([+\-*/=<>|!&,:;@]+)/g,
    classes: ["tok-string", "tok-command", "tok-number", "tok-brace", "tok-operator"],
  },
};

export function appendHighlighted(container: Element, text: string, format: string): void {
  const rule = HIGHLIGHT_RULES[format] ?? HIGHLIGHT_RULES.tex;
  if (!rule) {
    container.textContent = text;
    return;
  }
  const fragment = document.createDocumentFragment();
  const append = (chunk: string, className?: string) => {
    if (!chunk) return;
    if (!className) {
      fragment.append(document.createTextNode(chunk));
      return;
    }
    const span = document.createElement("span");
    span.className = className;
    span.textContent = chunk;
    fragment.append(span);
  };
  rule.pattern.lastIndex = 0;
  let cursor = 0;
  let match: RegExpExecArray | null;
  while ((match = rule.pattern.exec(text))) {
    append(text.slice(cursor, match.index));
    let className: string | undefined;
    for (let group = 1; group <= rule.classes.length; group += 1) {
      if (match[group] !== undefined) {
        className = rule.classes[group - 1];
        break;
      }
    }
    append(match[0], className);
    cursor = rule.pattern.lastIndex;
  }
  append(text.slice(cursor));
  if (text.endsWith("\n")) append(" ");
  container.replaceChildren(fragment);
}
