---
title: "Compose formulas inside paragraphs"
description: "Place Mathwright inline and display formulas in host paragraphs such as HTML, Android TextView, Apple attributed strings and SkParagraph placeholders."
---

Mathwright lays out one formula at a time.
The host owns text shaping, line breaking, paragraph alignment, selection and document structure.
This guide shows how to place a formula box in a host paragraph without turning the whole paragraph into an image.

## Formula box metrics

Call `layout` or `measure` for a formula and read `width`, `ascent` and `descent` in `em`.
Multiply those values by the host `pxPerEm` value.
The formula occupies a box of width `width * pxPerEm` and height `(ascent + descent) * pxPerEm`.
Its baseline sits `ascent * pxPerEm` below the top edge.
An inline host aligns this baseline with the surrounding text baseline and lets the line grow to fit the formula ascent and descent.
A display formula uses `display: true` and occupies its own block line, with line breaks before and after it.

Render the same formula to the artifact the host needs:

- `renderRgba` or `renderBitmap` for image spans, text attachments and `Shader` placeholders.
- `renderSvg` for HTML and SVG-capable document stacks.
- `sceneToCommands` for a painter that draws directly into host layout, such as Skia or SkParagraph placeholders.
- `renderMathMl` or `exportText` when the host needs semantic text or MathML alongside the painted formula.

## Embed in a host-controlled layout

A host-controlled formula placeholder is a composition of existing public contracts, not a new JSON schema or a new `capabilities` entry.

1. Call `measure` or `sceneMetrics` and read `measurements/1`.
2. Call `sceneToCommands` with `units: "em"` and `paint: "theme"`, or call `mw_scene_to_commands` with `MW_DRAW_UNITS_EM` and `MW_DRAW_PAINT_THEME` on the C ABI.
3. Use `draw-commands/1` for path data, `width`, `height`, `ascent` and `descent`.
4. Scale the result by the host `pxPerEm` and place the top-left corner at `baselineY - ascent * pxPerEm`.
5. Paint each `item.d` path in the host painter and map `currentColor` to the surrounding text color.
6. For selection return the original source or call `exportText` for canonical TeX. Call `renderMathMl` or `speech` only when the host needs them.
7. On an error show the original source in the host fallback style and do not paint partial commands.

The two geometry payloads must agree on `width`, `ascent` and `descent`.
`measurements.baseline` equals `measurements.ascent`, and `draw-commands/1` in `em` mode omits `px_per_em`.
Draw command items contain only `d`, `fill`, `stroke` and `stroke_width`. They carry no glyph ids or font references, so the host painter needs no math font or MATH parser.

This host-neutral example composes the existing JavaScript API with a Canvas-like painter:

```js
const tex = '\\frac{a + b}{c}';
const measurements = engine.measure(tex, 'tex', { display: false });
const commands = engine.sceneToCommands(tex, { display: false, units: 'em', paint: 'theme' }, null);

const placeholder = {
  width: measurements.width,
  height: measurements.height,
  baseline: measurements.ascent,
  commands,
};

function paintPlaceholder(ctx, originX, baselineY, pxPerEm, textColor) {
  ctx.save();
  ctx.translate(originX, baselineY - placeholder.baseline * pxPerEm);
  ctx.scale(pxPerEm, pxPerEm);
  for (const item of placeholder.commands.items) {
    const path = new Path2D(item.d);
    if (item.fill) {
      ctx.fillStyle = item.fill === 'currentColor' ? textColor : item.fill;
      ctx.fill(path);
    }
    if (item.stroke) {
      ctx.strokeStyle = item.stroke === 'currentColor' ? textColor : item.stroke;
      ctx.lineWidth = item.stroke_width;
      ctx.stroke(path);
    }
  }
  ctx.restore();
}
```

Use `display: true` for a block formula and let the host own its centering and margins.
The C ABI follows the same recipe with `mw_engine_measure_json`, a laid-out Scene and `mw_scene_to_commands`.
No separate placeholder response schema is registered, and the existing `measurements/1` and `draw-commands/1` contracts are unchanged.

## Web

`<mathwright-formula>` is the inline and display adapter for HTML.
Its shadow CSS derives `vertical-align` from the descent, so prose keeps the formula baseline without extra layout code.
Use the inline form inside a paragraph and the `display` form as a block.

```html
<p>
  Since <mathwright-formula source="x^2 + 1 = 0"></mathwright-formula> has no real root,
  the curve never crosses the axis.
</p>

<mathwright-formula display source="\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}"></mathwright-formula>
```

See the live scientific note for prose with both forms at `/demos/article/` and `/ru/demos/article/`.
The Markdown demo shows the same pattern driven by document source at `/demos/notes/` and `/ru/demos/notes/`.

## Android TextView

Android paragraphs use `SpannableStringBuilder` and a custom `ReplacementSpan` for each inline formula.
`ReplacementSpan.getSize` reports the width and sets `FontMetricsInt` from the formula ascent and descent.
`ReplacementSpan.draw` draws the bitmap so its top sits at `baselineY - ascentPx`.

```kotlin
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.style.ReplacementSpan
import kotlin.math.roundToInt
import org.mathwright.android.LayoutOptions
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RgbaOptions

class FormulaSpan(
    private val bitmap: Bitmap,
    private val ascentPx: Int,
    private val descentPx: Int,
) : ReplacementSpan() {
    override fun getSize(
        paint: Paint,
        text: CharSequence,
        start: Int,
        end: Int,
        fm: Paint.FontMetricsInt?,
    ): Int {
        fm?.apply {
            ascent = -ascentPx
            descent = descentPx
            top = -ascentPx
            bottom = descentPx
        }
        return bitmap.width
    }

    override fun draw(
        canvas: Canvas,
        text: CharSequence,
        start: Int,
        end: Int,
        x: Float,
        top: Int,
        y: Int,
        bottom: Int,
        paint: Paint,
    ) {
        canvas.drawBitmap(bitmap, x, y - ascentPx.toFloat(), null)
    }
}

fun inlineParagraph(engine: MathwrightEngine, tex: String, textSizePx: Float): CharSequence {
    val builder = SpannableStringBuilder("The root satisfies ")
    val start = builder.length
    val span = engine.layout(tex, LayoutOptions.DEFAULT).use { scene ->
        val metrics = scene.metrics()
        val bitmap = engine.renderBitmap(
            tex,
            LayoutOptions.DEFAULT,
            RgbaOptions(textSizePx.toDouble(), 0x000000FF),
        )
        FormulaSpan(
            bitmap,
            (metrics.ascent() * textSizePx).roundToInt(),
            (metrics.descent() * textSizePx).roundToInt(),
        )
    }
    builder.append("x")
    builder.setSpan(span, start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
    builder.append(" and lies in the interval.")
    return builder
}
```

Set that `CharSequence` on a `TextView` with the desired text size.
Use a separate `ImageView` or a block view for a display formula, because a `ReplacementSpan` belongs to a text line.
The complete Java example lives in `demos/android/` as `MainActivity.java` and `FormulaSpan.java`.
The host owns line spacing and paragraph margins around the block.

## Apple attributed strings

UIKit and AppKit attributed strings place an inline formula with an `NSTextAttachment`.
`attachment.bounds` offsets the image upward by the formula descent so its baseline matches the surrounding text.

```swift
import CoreGraphics
import UIKit
import Mathwright

func formulaAttachment(
    tex: String,
    engine: MathwrightEngine,
    pxPerEm: Double
) throws -> NSTextAttachment {
    let scene = try engine.layout(tex, options: .inline)
    let metrics = try scene.metrics()
    let image = try scene.renderRgba(
        options: RgbaOptions(pxPerEm: pxPerEm, rgbaColor: 0x000000FF)
    )
    let cgImage = try image.makeCGImage()
    let attachment = NSTextAttachment()
    attachment.image = UIImage(cgImage: cgImage)
    attachment.bounds = CGRect(
        x: 0,
        y: -metrics.descent * pxPerEm,
        width: Double(cgImage.width),
        height: Double(cgImage.height)
    )
    return attachment
}
```

Build an `NSAttributedString` with `NSAttributedString(attachment:)` and append the prose runs around it.
On AppKit use an `NSTextAttachmentCell` backed by `NSImage`.
SwiftUI can render an attributed string through `Text(AttributedString(attributed))`, or it can interpolate `Image(decorative: cgImage, scale: 1.0)` inline when approximate alignment is enough.
Use the attachment path when exact baseline alignment matters.

## OpenHarmony ArkUI

ArkUI supports inline formulas with `Text` and `ImageSpan`.
Scale `layout` metrics by `pxPerEm` and lift the span by the formula descent with `baselineOffset`.
See [Embed on OpenHarmony](../embed-on-openharmony/) for the full `Text` and `ImageSpan` example and accessibility wiring.

## SkParagraph and Flutter hosts

SkParagraph and Flutter own paragraph shaping, line breaking and placeholder geometry.
Mathwright supplies the formula box and its rendering commands, not a paragraph engine.

Use these values for an inline placeholder:

```text
widthPx = metrics.width * pxPerEm
heightPx = (metrics.ascent + metrics.descent) * pxPerEm
baselineFromTopPx = metrics.ascent * pxPerEm
```

Create a SkParagraph placeholder run with that width and height and baseline alignment.
Use the paragraph API baseline offset field to place the formula baseline on the surrounding text baseline.
When the API measures the baseline offset from the placeholder bottom, pass `metrics.descent * pxPerEm`.
When it measures from the top, pass `baselineFromTopPx`.
After paragraph layout, find the placeholder rectangle and draw the formula there with `sceneToCommands` through Skia or blit a pre-rendered `renderRgba` image.
Use a separate paragraph block or line placeholder for a display formula and let the host control centering, margins and equation numbers.

The same contract fits other paragraph engines that accept inline placeholder boxes:
- measure one formula in `em`.
- scale the box with `pxPerEm`.
- align the formula baseline to the text baseline.
- paint the formula into the placeholder rectangle or insert it as an image span.
- let the paragraph engine handle line breaks, bidi, justification and selection of prose.

Mathwright does not implement a paragraph composer, Markdown tokenizer or document layout engine.
Those layers assemble formulas through `layout`, `measure`, `renderSvg`, `renderRgba`, `sceneToCommands` and the host paragraph APIs.
