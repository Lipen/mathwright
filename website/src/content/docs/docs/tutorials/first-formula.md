---
title: "Tutorial: your first Mathwright formula"
description: "In this tutorial you will build the CLI, render a fraction to SVG and PNG, inspect its MathML and embed the engine in a tiny Rust program."
---

In this tutorial you will build the CLI, render a fraction to SVG and PNG, inspect its MathML and embed the engine in a tiny Rust program.

## 1. Build the workspace

```sh
cargo build --release
```

The CLI binary is `target/release/mathwright`.
It embeds Latin Modern Math by default, so no font path is required.

## 2. Render your first SVG

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --size 32 --svg /tmp/formula.svg
```

Open `/tmp/formula.svg` in a browser.
The SVG is self-contained and uses only `<path>` and `<rect>` elements.
Text is never emitted as `<text>`, so viewer fonts cannot change the layout.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/fraction-root-v2.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared" loading="lazy" />
</figure>

## 3. Render a raster image

```sh
cargo run -p mathwright-cli -- render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' --display --size 40 --png /tmp/formula.png
```

The PNG is produced by tiny-skia through the raster backend.
The same Scene can be rendered at any size without repeating layout.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/sum-v2.svg" alt="Rendered formula: sum of i squared from i equals 1 to n equals n times n plus 1 times 2n plus 1 over 6" loading="lazy" />
</figure>

## 4. Export MathML, PDF and Scene data

```sh
cargo run -p mathwright-cli -- render 'E = mc^2' --mathml /tmp/formula.mml --pdf /tmp/formula.pdf --scene /tmp/formula.json
```

The [Scene JSON](../../reference/scene-format/) contains glyph ids, rules and paths in `em`.
The MathML file is a MathML Core `<math>` element for accessibility.
The PDF file is a self-contained vector document whose paths match the Scene geometry.
Run `qpdf --check /tmp/formula.pdf` to validate its structure.

## 5. Run the golden corpus and visual report

```sh
cargo run -p mathwright-cli -- golden
cargo run -p mathwright-cli -- corpus --parallel
cargo run -p mathwright-cli -- report --out /tmp/mathwright-report.html
```

`golden` compares Scene JSON and SVG snapshots under `tests/corpus/snapshots`. `corpus` lays out every formula and reports item counts. `report` writes a self-contained HTML contact sheet for visual inspection.

## 6. Embed the engine in Rust

Add `mathwright` to your project and register a font once.

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

fn main() -> Result<(), mathwright::MathwrightError> {
    let mut engine = Engine::new();
    let data: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf").unwrap());
    let id = engine.register_math_font("lm-math", data)?;
    engine.set_default_math_font(id)?;
    let output = engine.layout(r"\frac{a+b}{c}", LayoutOptions { display: true })?;
    println!("width = {:.3} em", output.scene.width);
    Ok(())
}
```

The `output.scene` value is a plain data structure that you can cache, serialize or hand to any backend.

## Where to go next?

- Need every CLI flag?
  Read the [CLI reference](../../reference/cli/).
- Need to verify a change?
  Read [verify rendering](../../how-to/verify-rendering/).
- Need SVG in a Rust service?
  Read [embed in Rust](../../how-to/embed-in-rust/).
- Need a C header?
  Read [embed via C ABI](../../how-to/embed-via-c-abi/).
- Need a C++ wrapper?
  Read [embed in C++](../../how-to/embed-in-cpp/).
- Need a browser widget?
  Read [render on the web](../../how-to/render-on-the-web/).
- Need a PDF?
  Read [export a formula as PDF](../../how-to/export-pdf/).
- Need a desktop app?
  Read [use the desktop viewer](../../how-to/use-desktop-viewer/).
- Need an OpenHarmony plugin?
  Read [embed on OpenHarmony](../../how-to/embed-on-openharmony/).
