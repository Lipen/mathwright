---
title: "How to export a formula as vector PDF"
description: "Mathwright renders a Scene to a single-page PDF through the mathwright-pdf crate."
---

Mathwright renders a Scene to a single-page PDF through the `mathwright-pdf` crate.
PDF output is path-only by default: glyphs become filled vector outlines, rules become rectangles and strokes become vector paths.
No font is embedded and no text object is emitted, so browsers and print tools reproduce the exact geometry without installed math fonts.
Pass `--pdf-text` (or set `PdfOptions.text = PdfTextMode::Text`) to add a Type3 text layer with ToUnicode for browser selection, copy and search without embedding font programs.
The document title defaults to the root TeX source and uses UTF-16BE hex when it contains non-ASCII characters.

## From the CLI

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' \
  --display --size 32 --pdf formula.pdf
```

`--size` is interpreted as points per `em` for PDF output.
The page automatically wraps the formula with 8 points of padding.
Use `--scene` or `--mathml` together with `--pdf` to export the same layout in other forms.
`--pdf-text` works only with `--pdf` and leaves path-only output byte-identical when omitted.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/fraction-root-v2.svg" alt="Rendered formula: fraction a plus b over c equals square root of x squared plus y squared" loading="lazy" />
</figure>

## From Rust

```rust
use mathwright::{Color, PdfOptions, PdfTextMode, render_pdf};

let pdf: Vec<u8> = render_pdf(&output.scene, engine.fonts(), &PdfOptions {
    pt_per_em: 24.0,
    padding_pt: 12.0,
    default_color: Color::BLACK,
    background: Some(Color::rgb(255, 255, 255)),
    page_size: None,
    title: Some("Pythagorean identity".to_string()),
    precision_digits: 3,
    text: PdfTextMode::PathOnly,
})?;
std::fs::write("formula.pdf", pdf)?;
```

Set `page_size: Some([595.0, 842.0])` for A4 in points.
With a fixed page size the formula is aligned to the top-left margin given by `padding_pt`.

## From the web playground

Run `just playground` to build and serve the staged playground.
The Download PDF button in the action row saves a document produced by `engine.renderPdf(tex, opts, ptPerEm)` and generates it on demand.
Leave `Selectable PDF text` unchecked for path-only output, or enable it to pass `pdfText: true` and emit Type3 glyphs with `ToUnicode`.

## From the desktop viewer

Run `cargo run -p mathwright-viewer` and click the PDF button in the export row.
The viewer writes `formula.pdf` into the configured export directory.

## Validate the result

`qpdf --check` verifies the PDF structure and `pdfinfo` reports metadata and page geometry.

```sh
qpdf --check formula.pdf
pdfinfo formula.pdf
```

The crate tests also run `qpdf --check` automatically when `qpdf` is present on `PATH`.

## Text mode and extractor behavior

This backend targets one formula per page and emits deterministic vector PDF output.
Path-only output keeps formulas visually exact, while `PdfTextMode::Text` adds a selectable text layer.
Opt-in `PdfTextMode::Text` emits `ToUnicode` from `Scene.text_runs` with a font reverse-map fallback for uncovered glyphs.
Viewers select and copy the formula through `ToUnicode`, so copied text follows visual glyph order rather than TeX.
The backend emits no root `/ActualText` span because Chromium collapses such a span to the first glyph, which leaves only one character selectable.
For accessible formulas use MathML Core output alongside the PDF and embed it in the host document.
For a guaranteed Copy as TeX action across browsers, expose a host button backed by `exportText` in WASM, Node or OHOS, `getTeX()` on `<mathwright-formula>` or `to_tex_document` in Rust instead of relying on PDF text extraction.

## Embedding in a larger document

The PDF backend renders one formula to one page.
A document PDF writer that mixes prose and many formulas owns page composition, reading order, tagged PDF structure and selection across objects.
Use `PdfTextMode::Text` for a selectable Unicode text layer, or attach the root source and MathML Core metadata in the document writer.
Mathwright supplies formula geometry, source text, MathML Core, text exports and `speech/1` outputs for that composition layer.
