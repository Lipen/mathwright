import assert from "node:assert/strict";
import test from "node:test";
import { renderMarkdownMath } from "./markdown-math.mjs";
import remarkMathwright from "./remark-mathwright.mjs";

const calls = [];

function stubFormula(source, options = {}) {
  calls.push({ source, options });
  const display = options.display ? ' display=""' : "";
  return `<mathwright-formula source="${source.replaceAll('"', "&quot;")}"${display}></mathwright-formula>`;
}

function wrapParagraphs(markdown) {
  return markdown
    .trim()
    .split(/\n{2,}/)
    .map((block) => `<p>${block.replace(/\n/g, " ")}</p>`)
    .join("\n");
}

test.beforeEach(() => {
  calls.length = 0;
});

test("renders inline and display math through tokens", async () => {
  const html = await renderMarkdownMath(
    "Euler $e^{i\\pi} + 1 = 0$.\n\n$$\n\\frac{a}{b}\n$$",
    { renderFormulaHtml: stubFormula, renderMarkdown: wrapParagraphs },
  );

  assert.equal(calls.length, 2);
  assert.deepEqual(calls[0], { source: "e^{i\\pi} + 1 = 0", options: {} });
  assert.deepEqual(calls[1], { source: "\\frac{a}{b}", options: { display: true } });
  assert.match(html, /^<p>Euler <mathwright-formula source="e\^\{i\\pi\} \+ 1 = 0"><\/mathwright-formula>\.<\/p>/);
  assert.ok(html.includes('<mathwright-formula source="\\frac{a}{b}" display=""></mathwright-formula>'));
  assert.ok(!html.includes("<p><mathwright-formula source=\"\\frac{a}{b}\""));
});

test("skips fenced code, inline code, escaped dollars and frontmatter", async () => {
  const markdown = [
    "---",
    "title: $not math$",
    "---",
    "",
    "Costs \\$5 and code `$x^2$` stay literal.",
    "",
    "```tex",
    "$y^2$",
    "$$z^2$$",
    "```",
    "",
    "~~~",
    "$w$",
    "~~~",
    "",
    "Only $a+b$ renders.",
  ].join("\n");

  const html = await renderMarkdownMath(markdown, {
    renderFormulaHtml: stubFormula,
    renderMarkdown: (source) => source,
  });

  assert.equal(calls.length, 1);
  assert.equal(calls[0].source, "a+b");
  assert.ok(html.includes("title: $not math$"));
  assert.ok(html.includes("Costs \\$5 and code `$x^2$` stay literal."));
  assert.ok(html.includes("```tex\n$y^2$\n$$z^2$$\n```"));
  assert.ok(html.includes("~~~\n$w$\n~~~"));
  assert.ok(html.includes('<mathwright-formula source="a+b"></mathwright-formula>'));
});

test("handles one-line display delimiters and currency-like dollars", async () => {
  const html = await renderMarkdownMath(
    "Prices are $5 and $10 today.\n\n$$a^2 + b^2 = c^2$$",
    { renderFormulaHtml: stubFormula, renderMarkdown: wrapParagraphs },
  );

  assert.equal(calls.length, 1);
  assert.deepEqual(calls[0], { source: "a^2 + b^2 = c^2", options: { display: true } });
  assert.ok(html.includes("Prices are $5 and $10 today."));
  assert.ok(html.includes('<mathwright-formula source="a^2 + b^2 = c^2" display=""></mathwright-formula>'));
});

test("reports the Markdown line for a failed formula", async () => {
  await assert.rejects(
    () =>
      renderMarkdownMath("line one\n\nline two $\\frac{1}{$", {
        renderFormulaHtml: async () => {
          throw new Error("parse failed");
        },
        renderMarkdown: (source) => source,
      }),
    /Mathwright failed on line 3: parse failed/,
  );
});

test("remark plugin replaces remark-math nodes and preserves options", async () => {
  const tree = {
    type: "root",
    children: [
      {
        type: "paragraph",
        children: [
          { type: "text", value: "Euler " },
          {
            type: "inlineMath",
            value: "e^{i\\pi} + 1 = 0",
            position: { start: { line: 1 }, end: { line: 1 } },
          },
        ],
      },
      {
        type: "math",
        value: "\\frac{a}{b}",
        position: { start: { line: 3 }, end: { line: 5 } },
      },
    ],
  };

  await remarkMathwright({
    renderFormulaHtml: stubFormula,
    preamble: "\\newcommand{\\R}{\\mathbb{R}}",
  })(tree);

  assert.equal(calls.length, 2);
  assert.deepEqual(calls[0], {
    source: "e^{i\\pi} + 1 = 0",
    options: { preamble: "\\newcommand{\\R}{\\mathbb{R}}", display: false },
  });
  assert.deepEqual(calls[1], {
    source: "\\frac{a}{b}",
    options: { preamble: "\\newcommand{\\R}{\\mathbb{R}}", display: true },
  });
  assert.equal(tree.children[0].children[1].type, "html");
  assert.match(tree.children[0].children[1].value, /^<mathwright-formula /);
  assert.equal(tree.children[1].type, "html");
  assert.equal(tree.children[1].position.start.line, 3);
});

test("remark plugin reports the source line for a failed formula", async () => {
  const tree = {
    type: "root",
    children: [
      {
        type: "math",
        value: "\\frac{1}{",
        position: { start: { line: 7 }, end: { line: 7 } },
      },
    ],
  };
  await assert.rejects(
    () =>
      remarkMathwright({
        renderFormulaHtml: async () => {
          throw new Error("parse failed");
        },
      })(tree),
    /Mathwright failed on line 7: parse failed/,
  );
});

test("remark plugin validates its injected renderer", () => {
  assert.throws(
    () => remarkMathwright({ renderFormulaHtml: "not a function" }),
    /renderFormulaHtml must be a function/,
  );
});
