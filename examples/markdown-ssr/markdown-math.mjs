// Markdown math adapter for the Mathwright SSR example.
// It extracts math delimiters, lets the host render Markdown with neutral tokens,
// then replaces the tokens with server-rendered <mathwright-formula> markup.

const TOKEN_PREFIX = "MATHWRIGHTMATHPLACEHOLDER";

function createToken(kind, index) {
  return `${TOKEN_PREFIX}${kind}${index}END`;
}

function replaceInlineMath(line, lineNumber, formulas) {
  let output = "";
  let index = 0;

  while (index < line.length) {
    const char = line[index];

    if (char === "\\") {
      const next = line[index + 1];
      if (next === "$" || next === "`") {
        output += char + next;
        index += 2;
        continue;
      }
      output += char;
      index += 1;
      continue;
    }

    if (char === "`") {
      let run = 1;
      while (line[index + run] === "`") run += 1;
      const marker = "`".repeat(run);
      const close = line.indexOf(marker, index + run);
      if (close === -1) {
        output += marker;
        index += run;
        continue;
      }
      output += line.slice(index, close + run);
      index = close + run;
      continue;
    }

    if (char === "$") {
      if (line[index + 1] === "$") {
        const close = line.indexOf("$$", index + 2);
        if (close !== -1) {
          const source = line.slice(index + 2, close).trim();
          if (source.length > 0) {
            const token = createToken("D", formulas.length);
            formulas.push({ token, source, display: true, line: lineNumber });
            output += token;
            index = close + 2;
            continue;
          }
        }
        output += "$$";
        index += 2;
        continue;
      }

      const next = line[index + 1];
      if (next === undefined || /\s/.test(next)) {
        output += "$";
        index += 1;
        continue;
      }

      let cursor = index + 1;
      let close = -1;
      while (cursor < line.length) {
        if (line[cursor] === "\\") {
          cursor += 2;
          continue;
        }
        if (line[cursor] === "$") {
          const before = line[cursor - 1];
          const after = line[cursor + 1] ?? "";
          if (!/\s/.test(before) && !/[0-9]/.test(after)) {
            close = cursor;
            break;
          }
        }
        cursor += 1;
      }

      if (close !== -1) {
        const source = line.slice(index + 1, close).trim();
        if (source.length > 0) {
          const token = createToken("I", formulas.length);
          formulas.push({ token, source, display: false, line: lineNumber });
          output += token;
          index = close + 1;
          continue;
        }
      }

      output += "$";
      index += 1;
      continue;
    }

    output += char;
    index += 1;
  }

  return output;
}

export function extractMath(markdown) {
  const lines = markdown.split("\n");
  const output = [];
  const formulas = [];
  let index = 0;

  if (lines[0]?.trim() === "---") {
    let close = -1;
    for (let cursor = 1; cursor < lines.length; cursor += 1) {
      if (lines[cursor].trim() === "---") {
        close = cursor;
        break;
      }
    }
    if (close !== -1) {
      for (let cursor = 0; cursor <= close; cursor += 1) output.push(lines[cursor]);
      index = close + 1;
    }
  }

  let fence = null;

  for (; index < lines.length; index += 1) {
    const line = lines[index];
    const trimmed = line.trim();

    const fenceMatch = /^(`{3,}|~{3,})/.exec(trimmed);
    if (fence) {
      output.push(line);
      if (
        fenceMatch &&
        fenceMatch[1][0] === fence.marker &&
        fenceMatch[1].length >= fence.length &&
        trimmed.slice(fenceMatch[1].length).trim() === ""
      ) {
        fence = null;
      }
      continue;
    }
    if (fenceMatch) {
      fence = { marker: fenceMatch[1][0], length: fenceMatch[1].length };
      output.push(line);
      continue;
    }

    if (trimmed.startsWith("$$")) {
      const rest = trimmed.slice(2);
      if (rest.endsWith("$$")) {
        const source = rest.slice(0, -2).trim();
        if (source.length > 0) {
          const token = createToken("D", formulas.length);
          formulas.push({ token, source, display: true, line: index + 1 });
          output.push(token);
          continue;
        }
      } else if (!rest.includes("$$")) {
        let close = index + 1;
        while (close < lines.length && !lines[close].trim().endsWith("$$")) {
          close += 1;
        }
        if (close < lines.length) {
          const middle = lines.slice(index + 1, close);
          const last = lines[close].trim();
          const source = [rest, ...middle, last.slice(0, -2)].join("\n").trim();
          if (source.length > 0) {
            const token = createToken("D", formulas.length);
            formulas.push({ token, source, display: true, line: index + 1 });
            output.push(token);
            index = close;
            continue;
          }
        }
      }
      if (rest.includes("$$")) {
        output.push(replaceInlineMath(line, index + 1, formulas));
        continue;
      }
      output.push(line);
      continue;
    }

    output.push(replaceInlineMath(line, index + 1, formulas));
  }

  return { markdown: output.join("\n"), formulas };
}

export async function renderMarkdownMath(
  markdown,
  { renderFormulaHtml, renderMarkdown, options = {} } = {},
) {
  if (typeof markdown !== "string") {
    throw new TypeError("markdown must be a string");
  }
  if (typeof renderFormulaHtml !== "function") {
    throw new TypeError("renderFormulaHtml is required");
  }
  if (typeof renderMarkdown !== "function") {
    throw new TypeError("renderMarkdown is required");
  }

  const extracted = extractMath(markdown);
  const html = renderMarkdown(extracted.markdown);
  if (extracted.formulas.length === 0) return html;

  const rendered = [];
  for (const formula of extracted.formulas) {
    try {
      rendered.push(
        await renderFormulaHtml(formula.source, {
          ...options,
          ...(formula.display ? { display: true } : {}),
        }),
      );
    } catch (error) {
      const message =
        error && typeof error === "object" && typeof error.message === "string"
          ? error.message
          : String(error);
      throw new Error(`Mathwright failed on line ${formula.line}: ${message}`, { cause: error });
    }
  }

  let result = html;
  extracted.formulas.forEach((formula, index) => {
    const markup = rendered[index];
    if (formula.display) {
      const paragraph = new RegExp(`<p>\\s*${formula.token}\\s*</p>`, "g");
      const before = result;
      result = result.replace(paragraph, () => markup);
      if (result === before) {
        result = result.replaceAll(formula.token, () => markup);
      }
    } else {
      result = result.replaceAll(formula.token, () => markup);
    }
  });

  return result;
}
