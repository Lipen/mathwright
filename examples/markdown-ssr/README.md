# Markdown SSR with Mathwright

This example renders inline and display math in a Markdown document with `@mathwright/wasm/ssr` and hydrates the result with the `<mathwright-formula>` element.
The generated page shows formulas without JavaScript, and the browser loads the Mathwright engine only when an element changes after hydration.

The example has no build framework and no network step at runtime.
The adapter in `markdown-math.mjs` skips fenced code, inline code, escaped dollars and YAML frontmatter, then replaces math with server-rendered markup after the Markdown renderer runs.

## Files

- `input.md` contains the Markdown fixture with inline and display formulas.
- `markdown-math.mjs` extracts math spans and calls `renderFormulaHtml` from `@mathwright/wasm/ssr`.
- `remark-mathwright.mjs` is a reusable remark transformer that replaces `remark-math` `inlineMath` and `math` nodes with SSR HTML.
- `build.mjs` renders `input.md` to `output/index.html` and copies the browser element files to `output/mathwright/`.
- `test.mjs` checks delimiter handling and the remark transformer with a stub renderer and needs no package or network.

## Run with the published package

Install dependencies once for the example directory.

```sh
npm install
```

Build the page and open it through a local static server.

```sh
npm run build
python3 -m http.server --directory output 8000
```

Open `http://127.0.0.1:8000/` to see the formulas, then disable JavaScript to see the server-rendered SVG from the declarative shadow DOM.
Import `@mathwright/wasm/element` through your site bundler in a real project instead of copying the files into the output directory.

## Run from this repository

The example can use a local WASM package without `npm install`.
Build the package once from the repository root.

```sh
just web-build
```

Build the example with the local package directory.

```sh
cd examples/markdown-ssr
MATHWRIGHT_WASM_DIR=../../crates/mathwright-wasm/pkg node build.mjs
```

Run the adapter tests without building the package.

```sh
npm test
```

## Adapt the example

`renderMarkdownMath` takes the host Markdown renderer as a callback.
Swap the minimal renderer in `build.mjs` for your own renderer and keep the delimiters and options that fit your content.

```js
import { readFile } from "node:fs/promises";
import { renderFormulaHtml } from "@mathwright/wasm/ssr";
import { renderMarkdownMath } from "./markdown-math.mjs";

const markdown = await readFile("article.md", "utf8");
const html = await renderMarkdownMath(markdown, {
  renderFormulaHtml,
  renderMarkdown: (source) => myMarkdownRenderer(source),
  options: { preamble: "\\newcommand{\\R}{\\mathbb{R}}" },
});
```

The adapter passes `display: true` for `$$...$$` formulas and keeps `$...$` inline.
Pass `format` when your Markdown uses another supported input format, such as `typst-math` or `mathml`.
Display formulas should occupy their own paragraph so the adapter can replace the surrounding paragraph with the block element.
Let `MathwrightError` fail the build, or catch it and add the Markdown file name around the line number reported by the adapter.

For remark and MDX pipelines that already use `remark-math`, import the included transformer instead of scanning delimiters again.

```js
import { unified } from "unified";
import remarkParse from "remark-parse";
import remarkMath from "remark-math";
import remarkRehype from "remark-rehype";
import rehypeStringify from "rehype-stringify";
import remarkMathwright from "./remark-mathwright.mjs";

const html = await unified()
  .use(remarkParse)
  .use(remarkMath)
  .use(remarkMathwright, { preamble: "\\newcommand{\\R}{\\mathbb{R}}" })
  .use(remarkRehype, { allowDangerousHtml: true })
  .use(rehypeStringify, { allowDangerousHtml: true })
  .process(markdown);
```

The plugin uses `@mathwright/wasm/ssr` by default and accepts a custom `renderFormulaHtml` option for tests or custom build wrappers.

See the [Markdown and MDX guide](https://lipen.github.io/mathwright/docs/how-to/markdown-and-mdx/) for the SSR key, hydration rules and remark or MDX integration patterns.
