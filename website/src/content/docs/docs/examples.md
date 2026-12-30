---
title: "Examples"
description: "Runnable examples across inputs, renders, inspection, metrics, debugging and host adapters."
---

Mathwright has one engine and many surfaces.
This page maps the same operations to the CLI, Rust, C ABI, C++, WASM, Node.js and OpenHarmony without hiding their differences.
For polished live demos built with `<mathwright-formula>`, open [Live demos](/mathwright/demos/).
For interactive checks use the [Playground](/mathwright/playground/).
For inline and display formulas inside host paragraphs, see [Compose formulas inside paragraphs](../how-to/compose-formulas-in-paragraphs/).

## Pick a surface

| Surface | Artifact | Best for | Guide |
|---|---|---|---|
| CLI | `mathwright` binary | Scripts, CI, debugging and batch jobs | [Use the CLI](../how-to/use-the-cli/) |
| Rust | `mathwright` facade | Native applications and services | [Embed in Rust](../how-to/embed-in-rust/) |
| C ABI | `mathwright-ffi` and `mathwright.h` | C, JNI and FFI hosts | [Embed via C ABI](../how-to/embed-via-c-abi/) |
| C++ | `cpp/include/mathwright.hpp` | C++17 hosts over the C ABI | [Embed in C++](../how-to/embed-in-cpp/) |
| Apple Swift | `Mathwright` package in `apple/` | macOS and iOS applications | [Embed on Apple](../how-to/embed-on-apple/) |
| Browser WASM | npm `@mathwright/wasm` | Web pages and bundlers | [Render on the web](../how-to/render-on-the-web/) |
| Node.js WASM | `mathwright-wasm` nodejs target | Server-side JavaScript without native binaries | [Node smoke](https://github.com/Lipen/mathwright/tree/master/crates/mathwright-wasm) |
| Node.js N-API | npm `@mathwright/core` and `mathwright` | Native Node.js, Electron and worker threads | [Node.js N-API API](../reference/surfaces/#nodejs-n-api-api) |
| OpenHarmony | `mathwright-ohos` and HAR | ArkTS applications and PixelMap rendering | [Embed on OpenHarmony](../how-to/embed-on-openharmony/) |
| Desktop | `mathwright-viewer` | Local preview and export experiments | [Use the desktop viewer](../how-to/use-desktop-viewer/) |

Install npm packages with `npm install mathwright`, `npm install @mathwright/core` or `npm install @mathwright/wasm`.
The npm publishing flow, trusted publishing and release order are documented in [Publish npm packages](../contributing/publish-npm/).

## Math capabilities and explicit limits

Supported inputs are TeX (`tex/1`), Typst math (`typst-math/1`), UnicodeMath (`unicodemath/1`), AsciiMath (`asciimath/1`), presentation MathML Core (`mathml/1`), OMML (`omml/1`) and AST JSON (`ast-json/1`).
Unknown fields and unsupported TeX, Typst, AsciiMath or OMML constructs are hard errors with byte offsets and stable codes.
Lossy MathML hints, UnicodeMath ASCII aliases, AsciiMath letter splits and OMML visual properties are reported as warning `Diagnostic` entries with `details.loss` and optional top-level `path`.
OMML accepts one standalone `oMath` or `oMathPara` XML fragment from the OOXML Math namespace and reports unsupported Office constructs explicitly.

| Question | Answer |
|---|---|
| Which TeX constructs work? | [Supported TeX](../reference/tex-subset/) |
| Which TeX constructs fail? | [Explicitly unsupported](../reference/tex-subset/#explicitly-unsupported) |
| Which Typst math constructs work? | [Supported Typst math subset](../reference/typst-math-subset/) |
| Which input formats exist? | [Input formats reference](../reference/input-formats/) |
| Which loss classes exist? | [Loss matrix](../reference/input-formats/#loss-matrix) |
| Which limits apply? | [Errors and limits](../reference/errors-and-limits/) |
| Which error codes are stable? | [Error contract](../reference/errors-and-limits/) |

## TeX additions

The TeX frontend supports framed backgrounds, cancel variants, middle delimiters, bold italic math, continued and generic fractions and angle bracket aliases.
The examples below render these commands through the CLI.

```sh
cargo run -p mathwright-cli -- render \
  '\fbox{x+1} \quad \colorbox{#fff3bf}{\boldsymbol{x^2+y^2}}' \
  --display --svg out.svg
cargo run -p mathwright-cli -- render \
  '\left\lang \frac{a}{b} \middle| \cfrac[l]{c}{d} \right\rang' \
  --display --svg out.svg
cargo run -p mathwright-cli -- render \
  '\genfrac{(}{)}{0pt}{}{n}{k} + \bcancel{x} + \xcancel{y}' \
  --display --svg out.svg
```

Use `\cfrac[l|c|r]` to align a continued fraction and `\genfrac{left}{right}{thickness}{style}{num}{den}` to control delimiters, rule thickness and display style.
The `\middle` delimiter only works inside `\left...\right` and reports a `parse` error with a byte range elsewhere.
Invalid `\genfrac` arguments report `invalid_argument` or `unsupported` depending on the cause.

## Same formula through every operation

The examples below use `\frac{a+b}{c}` and the bundled Latin Modern Math font.
Each operation is deterministic for the same input, font and limits.

### CLI

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' \
  --display --svg out.svg --png out.png --pdf out.pdf \
  --mathml out.mml
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' --display --json
cargo run -p mathwright-cli -- parse '\frac{a+b}{c}' --json
cargo run -p mathwright-cli -- validate '\frac{a+b}{c}' --json
cargo run -p mathwright-cli -- inspect '\frac{a+b}{c}' \
  --json --section model,diagnostics --depth 2 --limit 20
cargo run -p mathwright-cli -- measure '\frac{a+b}{c}' --json --size 24
cargo run -p mathwright-cli -- hash '\frac{a+b}{c}' --display --artifact svg --json
cargo run -p mathwright-cli -- verify --corpus --json
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --json
cargo run -p mathwright-cli -- render 'root(3, x^3 + y^3)' --format typst-math --json
cargo run -p mathwright-cli -- render 'sum_(i=1)^n i^2' --format asciimath --display --svg asciimath.svg
cargo run -p mathwright-cli -- render \
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x+1</m:t></m:r></m:oMath>' \
  --format omml --json
cargo run -p mathwright-cli -- render \
  'overbracket(a+b) + cancel(x, cross: #true, stroke: #dc2626) + attach(y, t: 1, b: 2)' \
  --format typst-math --display --svg typst.svg
cargo run -p mathwright-cli -- capabilities --json
cargo run -p mathwright-cli -- golden --hash
```

`render --json`, `parse`, `validate`, `inspect`, `measure`, `hash`, `verify` and `capabilities --json` use the [`agent-response/1`](../reference/agent-surface/) envelope. `render --inspect` inspects the same formula without rendering. `capabilities` without `--json` prints the raw [`capabilities/1`](../reference/schemas/) document used by other hosts. `golden --hash` provides a deterministic Scene hash for regression checks.

### Rust

```rust
use std::sync::Arc;
use mathwright::{
    Engine, InputFormat, LayoutOptions, MathwrightError, ParseOptions, RenderOptions, SvgBackend,
    SvgOptions, render_scene,
};

fn main() -> Result<(), MathwrightError> {
    let mut engine = Engine::new();
    let font = engine.register_math_font(
        "lm-math",
        Arc::from(std::fs::read("fonts/latinmodern-math.otf").expect("read Latin Modern Math")),
    )?;
    engine.set_default_math_font(font)?;

    let parsed = engine.parse_input_text(
        r"\frac{a+b}{c}",
        InputFormat::Tex,
        ParseOptions { display: true },
    )?;
    let inspected = engine.inspect_ir(&parsed.document, LayoutOptions { display: true })?;
    let measured = engine.measure_ir(&parsed.document, LayoutOptions { display: true })?;
    let output = engine.layout_ir(&parsed.document, LayoutOptions { display: true })?;
    let svg = render_scene(
        &output.scene,
        engine.fonts(),
        SvgBackend::new(SvgOptions::default()),
        &RenderOptions { px_per_em: 24.0, ..RenderOptions::default() },
    )?;
    let capabilities = engine.capabilities();
    Ok(())
}
```

The parsed document is public Math IR.
The virtual model and font report are available through `Inspection`.
`Measurements` carries inline metrics and fingerprints.
`Capabilities` is serializable as `capabilities/1` JSON.

### Browser WASM

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const font = await fetch("fonts/latinmodern-math.otf").then((r) => r.arrayBuffer());
engine.registerFont("lm-math", new Uint8Array(font));

const opts = { display: true, format: "tex" };
const svg = engine.renderSvg("\\frac{a+b}{c}", opts, 24).svg;
const commands = engine.sceneToCommands("\\frac{a+b}{c}", opts, 24);
const parsed = engine.parse("\\frac{a+b}{c}", "tex", opts);
const inspection = engine.inspect("\\frac{a+b}{c}", "tex", opts);
const measurements = engine.measure("\\frac{a+b}{c}", "tex", opts);
const validation = engine.validate("\\frac{a+b}{c}", "tex");
const capabilities = engine.capabilities();
```

Render methods accept an optional `format` field in the options object.
The default format is `tex`.
The `parse`, `inspect`, `measure` and `validate` methods take the format explicitly.
See [Render on the web](../how-to/render-on-the-web/) for the full method list.

### Streaming web component

```html
<mathwright-formula id="answer" streaming display></mathwright-formula>
<script type="module">
  import "@mathwright/wasm/element";

  const formula = document.querySelector("#answer");
  for (const chunk of ["\\f", "rac{a+b", "}{c}"]) {
    formula.appendSource(chunk);
    await formula.render();
  }
  await formula.finishStreaming();
</script>
```

Each chunk renders through partial layout, so an unfinished command or group stays visible instead of showing the error fallback.
`finishStreaming()` removes `streaming` and performs the strict final render, after which `getMathML()` and `getTeX()` return the final outputs.
See [Use the web component](../how-to/use-web-component/) for the full streaming lifecycle and the [streaming demo](/mathwright/demos/stream/).

### Markdown SSR

```js
import { renderFormulaHtml } from "@mathwright/wasm/ssr";

const inline = await renderFormulaHtml("e^{i\\pi} + 1 = 0");
const display = await renderFormulaHtml("\\int_0^1 x^2\\,dx = \\frac{1}{3}", {
  display: true,
});
```

`renderFormulaHtml` returns a `<mathwright-formula>` host with a declarative shadow root, so the page shows math before JavaScript loads and hydrates without an initial WASM or font request.
The runnable `examples/markdown-ssr/` fixture turns `$...$` and `$$...$$` into this markup and skips code blocks.
See [Render Markdown and MDX](../how-to/markdown-and-mdx/) for delimiter rules, SSR keys and remark or MDX integration.

### C ABI

```c
uint8_t *capabilities = NULL;
size_t capabilities_len = 0;
mw_engine_capabilities_json(engine, &capabilities, &capabilities_len);
mw_buf_free(capabilities, capabilities_len);

mw_request_options_t request;
mw_request_options_init(&request);
request.flags = MW_REQUEST_DISPLAY;
uint8_t *inspection = NULL;
size_t inspection_len = 0;
const char *tex = "\\frac{a+b}{c}";
mw_engine_inspect_json(
    engine, &request, (const uint8_t *)tex, strlen(tex),
    &inspection, &inspection_len);
mw_buf_free(inspection, inspection_len);
```

`mw_engine_parse_json`, `mw_engine_measure_json` and `mw_engine_validate_json` share `mw_request_options_t`, which also carries a request-scoped preamble and an optional limits override.
Every FFI entry point catches panics and reports `MW_ERR_INTERNAL`.
See [Embed via C ABI](../how-to/embed-via-c-abi/), [Embed in C++](../how-to/embed-in-cpp/) and the [C API reference](../reference/c-api/).

### OpenHarmony

```ts
const engine = new MathwrightEngine({ cacheEntries: 16 });
engine.registerFont("lm-math", fontBytes);
const capabilities = engine.capabilities();
const inspections = engine.inspect("\\frac{a+b}{c}", "tex", { display: true });
const validation = engine.validate("\\frac{", "tex");
```

Async RGBA rendering keeps the ArkUI thread free.
Errors are decoded with `parseMathwrightError` into `{ status, kind, code, stage, message, line, column, span?, byte_span?, format?, path?, details? }` with local UTF-16 `span`, UTF-8 `byte_span` and a `details` object.
Cancellation of `renderRgbaAsync` is a host-local error with `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"`.
See [Embed on OpenHarmony](../how-to/embed-on-openharmony/) and [Platform adapters](../explanation/platform-adapters/).

## Metrics, debugging and agents

### Metrics without rendering

Use `inspect` or `measure` to get geometry without loading a render backend.
`Inspection` includes Math IR, virtual model blocks, the font report, coverage and diagnostics.
`Measurements` includes `schema_version`, explicit `units`, width, ascent, descent, height, `baseline`, `ink_bounds` and `layout_fingerprint`. `measure --size 24` adds a `pixels` object with `units: "px"` and scaled geometry.

### Debugging a failure

A failure returns a structured diagnostic instead of a human-only string.

| Failure | Where to look? |
|---|---|
| TeX syntax or unsupported command | `code`, `stage`, `span`, `message` in envelope `diagnostics` |
| Format schema or unknown field | `code`, `format`, `path` and `span` in the diagnostic envelope |
| Limit exceeded | `details.limit_name`, `details.limit` and `details.actual` in the diagnostic |
| Missing glyph | `details.glyph_font`, `details.glyph_code_point` or `details.glyph_id` or `details.glyph_name`, and `details.context` in the diagnostic |
| Validation only | `ValidationReport` with `valid` and diagnostics |

`capabilities` reports all active limits and schema versions.
Add `--format auto` only when automatic detection is acceptable because ambiguous input returns `auto_format_ambiguous`.

### Agent-ready workflow

The `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` and `verify` operations accept `--json` and return one `agent-response/1` envelope with `ok`, `result`, `diagnostics`, `artifacts` and `engine`. The `golden`, `corpus`, `report` and `verify-font` commands print their own formats.
An agent can parse, validate, inspect, measure, render, hash and verify without interactive questions. `verify` checks a file or the full corpus for expected errors and deterministic output. `mathwright-mcp` is a thin stdio MCP host over the same operations and schemas.
See [Use Mathwright from agents](../how-to/use-mathwright-from-agents/) and the [agent surface reference](../reference/agent-surface/).
