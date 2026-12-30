package org.mathwright.android.compose

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp
import kotlin.math.roundToInt
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine

/** One text or inline formula part of a [MathText] paragraph. */
sealed interface MathTextPart {
    /** Ordinary paragraph text. */
    data class Text(val value: String) : MathTextPart

    /** Inline formula rendered in the paragraph flow. */
    data class Formula(
        val source: String,
        val format: InputFormat = InputFormat.TEX,
        val preamble: String? = null,
    ) : MathTextPart
}

private sealed interface InlineRun {
    data class TextRun(val layout: TextLayoutResult) : InlineRun
    data class FormulaRun(val result: MathRenderResult, val info: FormulaInfo) : InlineRun
}

private data class LineItem(
    val run: InlineRun,
    val x: Float,
    val width: Float,
    val ascent: Float,
    val descent: Float,
)

private class Line(
    val items: MutableList<LineItem> = ArrayList(),
    var ascent: Float,
    var descent: Float,
)

internal data class TextPlacement(val layout: TextLayoutResult, val x: Float, val top: Float)

internal data class FormulaPlacement(
    val result: MathRenderResult,
    val info: FormulaInfo,
    val x: Float,
    val top: Float,
) {
    fun contains(offset: Offset): Boolean {
        return offset.x >= x && offset.x <= x + result.widthPx &&
            offset.y >= top && offset.y <= top + result.heightPx
    }
}

internal data class InlineLayout(
    val height: Float,
    val texts: List<TextPlacement>,
    val formulas: List<FormulaPlacement>,
    val description: String,
)

private fun layoutMathText(
    parts: List<MathTextPart>,
    style: TextStyle,
    inkColor: Color,
    engine: MathwrightEngine,
    textMeasurer: TextMeasurer,
    pxPerEm: Float,
    maxWidthPx: Int,
): InlineLayout {
    val effectiveStyle = if (style.color.isSpecified) style else style.copy(color = inkColor)
    val baseLayout = textMeasurer.measure("Ag", effectiveStyle)
    val baseAscent = baseLayout.firstBaseline.toFloat().takeIf { it.isFinite() } ?: baseLayout.size.height.toFloat()
    val baseDescent = (baseLayout.size.height - baseAscent).coerceAtLeast(0f)

    val lines = ArrayList<Line>()
    lines.add(Line(ascent = baseAscent, descent = baseDescent))
    var current = lines.last()
    var x = 0f

    fun startNewLine() {
        current = Line(ascent = baseAscent, descent = baseDescent)
        lines.add(current)
        x = 0f
    }

    fun addRun(run: InlineRun, width: Float, ascent: Float, descent: Float) {
        if (current.items.isNotEmpty() && x + width > maxWidthPx) {
            startNewLine()
        }
        current.items.add(LineItem(run, x, width, ascent, descent))
        current.ascent = maxOf(current.ascent, ascent)
        current.descent = maxOf(current.descent, descent)
        x += width
    }

    fun layoutTextToken(token: String, allowBreakBefore: Boolean) {
        if (token.isEmpty()) {
            return
        }
        val measured = textMeasurer.measure(token, effectiveStyle)
        val width = measured.size.width.toFloat()
        if (width <= 0f) {
            return
        }
        val ascent = measured.firstBaseline.toFloat().takeIf { it.isFinite() } ?: measured.size.height.toFloat()
        val descent = (measured.size.height - ascent).coerceAtLeast(0f)
        if (allowBreakBefore && !token.all { it.isWhitespace() } && current.items.isNotEmpty() && x + width > maxWidthPx) {
            startNewLine()
        }
        if (token.all { it.isWhitespace() } && current.items.isEmpty()) {
            return
        }
        addRun(InlineRun.TextRun(measured), width, ascent, descent)
    }

    val speechParts = ArrayList<String>()
    for (part in parts) {
        when (part) {
            is MathTextPart.Text -> {
                speechParts.add(part.value)
                val text = part.value
                var index = 0
                while (index < text.length) {
                    val ch = text[index]
                    when {
                        ch == '\n' -> {
                            startNewLine()
                            index++
                        }
                        ch.isWhitespace() -> {
                            val start = index
                            while (index < text.length && text[index].isWhitespace() && text[index] != '\n') {
                                index++
                            }
                            layoutTextToken(text.substring(start, index), allowBreakBefore = false)
                        }
                        else -> {
                            val start = index
                            while (index < text.length && !text[index].isWhitespace()) {
                                index++
                            }
                            layoutTextToken(text.substring(start, index), allowBreakBefore = true)
                        }
                    }
                }
            }
            is MathTextPart.Formula -> {
                val info = FormulaInfo(part.source, part.format, display = false, preamble = part.preamble)
                val rendered = try {
                    renderMath(engine, info, pxPerEm)
                } catch (_: Exception) {
                    val fallbackStyle = effectiveStyle.copy(
                        fontFamily = FontFamily.Monospace,
                        color = Color(0xFFB42318),
                    )
                    val measured = textMeasurer.measure(part.source, fallbackStyle)
                    val width = measured.size.width.toFloat()
                    val ascent = measured.firstBaseline.toFloat().takeIf { it.isFinite() } ?: measured.size.height.toFloat()
                    val descent = (measured.size.height - ascent).coerceAtLeast(0f)
                    addRun(InlineRun.TextRun(measured), width, ascent, descent)
                    speechParts.add(part.source)
                    continue
                }
                speechParts.add(speechText(engine, info))
                if (current.items.isNotEmpty() && x + rendered.widthPx > maxWidthPx) {
                    startNewLine()
                }
                addRun(
                    InlineRun.FormulaRun(rendered, info),
                    rendered.widthPx,
                    rendered.ascentPx,
                    rendered.descentPx,
                )
            }
        }
    }

    val textPlacements = ArrayList<TextPlacement>()
    val formulaPlacements = ArrayList<FormulaPlacement>()
    var y = 0f
    for (line in lines) {
        val baseline = y + line.ascent
        for (item in line.items) {
            val top = baseline - item.ascent
            when (val run = item.run) {
                is InlineRun.TextRun -> textPlacements.add(TextPlacement(run.layout, item.x, top))
                is InlineRun.FormulaRun -> formulaPlacements.add(FormulaPlacement(run.result, run.info, item.x, top))
            }
        }
        y += line.ascent + line.descent
    }

    return InlineLayout(
        height = y.coerceAtLeast(1f),
        texts = textPlacements,
        formulas = formulaPlacements,
        description = speechParts.joinToString(""),
    )
}

/**
 * Draws mixed paragraph text with inline vector formulas on a shared text baseline.
 *
 * Formulas wrap as indivisible atoms and preserve their own ascent and descent.
 */
@Composable
fun MathText(
    parts: List<MathTextPart>,
    modifier: Modifier = Modifier,
    style: TextStyle = TextStyle.Default,
    color: Color = Color.Unspecified,
    engine: MathwrightEngine = LocalMathwrightEngine.current,
    onFormulaLongClick: ((FormulaInfo) -> Unit)? = null,
) {
    val density = LocalDensity.current
    val inkColor = resolveInkColor(style, color)
    val textMeasurer = rememberTextMeasurer()
    val pxPerEm = style.fontSizePx(density)

    BoxWithConstraints(modifier = modifier) {
        val rawWidth = with(density) { maxWidth.toPx() }
        val maxWidthPx = if (maxWidth == Dp.Infinity || !rawWidth.isFinite()) {
            100_000
        } else {
            rawWidth.roundToInt().coerceAtLeast(1)
        }
        val layout = remember(parts, style, inkColor, engine, textMeasurer, pxPerEm, maxWidthPx) {
            layoutMathText(parts, style, inkColor, engine, textMeasurer, pxPerEm, maxWidthPx)
        }
        val interaction = Modifier
            .semantics { contentDescription = layout.description }
            .then(
                if (onFormulaLongClick != null) {
                    Modifier.pointerInput(layout, onFormulaLongClick) {
                        detectTapGestures(
                            onLongPress = { offset ->
                                layout.formulas.firstOrNull { it.contains(offset) }?.let { hit ->
                                    onFormulaLongClick(hit.info)
                                }
                            },
                        )
                    }
                } else {
                    Modifier
                },
            )
        Canvas(
            modifier = Modifier
                .fillMaxWidth()
                .height(with(density) { layout.height.toDp() })
                .then(interaction),
        ) {
            for (placement in layout.texts) {
                drawText(
                    textLayoutResult = placement.layout,
                    color = inkColor,
                    topLeft = Offset(placement.x, placement.top),
                )
            }
            for (placement in layout.formulas) {
                drawDisplayList(placement.result.displayList, inkColor, placement.x, placement.top)
            }
        }
    }
}
