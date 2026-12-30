package org.mathwright.android.compose

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.InlineTextContent
import androidx.compose.foundation.text.appendInlineContent
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.Placeholder
import androidx.compose.ui.text.PlaceholderVerticalAlign
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.sp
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

private data class RenderedFormula(
    val id: String,
    val result: MathRenderResult,
    val info: FormulaInfo,
)

private data class MathTextDocument(
    val text: AnnotatedString,
    val formulas: List<RenderedFormula>,
    val description: String,
)

private const val INLINE_PLACEHOLDER = "\u25A1"

private fun buildDocument(
    parts: List<MathTextPart>,
    engine: MathwrightEngine,
    pxPerEm: Float,
): MathTextDocument {
    val builder = AnnotatedString.Builder()
    val formulas = ArrayList<RenderedFormula>()
    val speech = StringBuilder()
    var formulaIndex = 0
    for (part in parts) {
        when (part) {
            is MathTextPart.Text -> {
                builder.append(part.value)
                speech.append(part.value)
            }
            is MathTextPart.Formula -> {
                val info = FormulaInfo(part.source, part.format, display = false, preamble = part.preamble)
                val rendered = try {
                    renderMath(engine, info, pxPerEm)
                } catch (_: Exception) {
                    builder.pushStyle(
                        SpanStyle(
                            fontFamily = FontFamily.Monospace,
                            color = Color(0xFFB42318),
                        ),
                    )
                    builder.append(part.source)
                    builder.pop()
                    speech.append(part.source)
                    continue
                }
                val id = "mw-${formulaIndex++}"
                builder.appendInlineContent(id, INLINE_PLACEHOLDER)
                formulas.add(RenderedFormula(id, rendered, info))
                speech.append(speechText(engine, info))
            }
        }
    }
    return MathTextDocument(
        text = builder.toAnnotatedString(),
        formulas = formulas,
        description = speech.toString(),
    )
}

/**
 * Draws mixed paragraph text with inline vector formulas on the shared text flow.
 *
 * With [selectable] enabled, prose can be selected through Compose's [SelectionContainer] and
 * copied. Formula placeholders remain accessible through [onFormulaLongClick], which hosts use
 * to open the formula action sheet and copy canonical TeX.
 *
 * @param onFormulaLongClick invoked by long-pressing a formula; it also works while [selectable]
 * is enabled because Compose 1.11 exposes no public selection-copy hook for inline content.
 * @param selectable wraps the paragraph in a [SelectionContainer] so prose can be selected.
 */
@Composable
fun MathText(
    parts: List<MathTextPart>,
    modifier: Modifier = Modifier,
    style: TextStyle = TextStyle.Default,
    color: Color = Color.Unspecified,
    engine: MathwrightEngine = LocalMathwrightEngine.current,
    onFormulaLongClick: ((FormulaInfo) -> Unit)? = null,
    selectable: Boolean = false,
) {
    val density = LocalDensity.current
    val inkColor = resolveInkColor(style, color)
    val effectiveStyle = if (style.color.isSpecified) style else style.copy(color = inkColor)
    val pxPerEm = style.fontSizePx(density)
    val textMeasurer = rememberTextMeasurer()
    val baseMetrics = remember(effectiveStyle, textMeasurer) {
        textMeasurer.measure("Ag", effectiveStyle)
    }
    val baseDescent = (
        baseMetrics.size.height -
            (baseMetrics.firstBaseline.takeIf { it.isFinite() } ?: baseMetrics.size.height.toFloat())
        ).coerceAtLeast(0f)
    val document = remember(parts, engine, pxPerEm) {
        buildDocument(parts, engine, pxPerEm)
    }

    val inlineContent = linkedMapOf<String, InlineTextContent>()
    for (formula in document.formulas) {
        val widthSp = with(density) { formula.result.widthPx.toSp() }
        val heightSp = with(density) { formula.result.heightPx.toSp() }
        val offsetY = formula.result.descentPx - baseDescent
        inlineContent[formula.id] = InlineTextContent(
            Placeholder(
                width = widthSp,
                height = heightSp,
                placeholderVerticalAlign = PlaceholderVerticalAlign.Bottom,
            ),
        ) {
            val interaction = if (onFormulaLongClick != null) {
                Modifier.pointerInput(formula.info, onFormulaLongClick) {
                    detectTapGestures(
                        onLongPress = { onFormulaLongClick(formula.info) },
                    )
                }
            } else {
                Modifier
            }
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .graphicsLayer { translationY = offsetY }
                    .then(interaction),
            ) {
                Canvas(Modifier.fillMaxSize()) {
                    drawDisplayList(formula.result.displayList, inkColor)
                }
            }
        }
    }

    val description = document.description
    val semanticsModifier = Modifier.semantics { contentDescription = description }
    if (selectable) {
        SelectionContainer(modifier = modifier.then(semanticsModifier)) {
            BasicText(
                text = document.text,
                modifier = Modifier.fillMaxWidth(),
                style = effectiveStyle,
                inlineContent = inlineContent,
            )
        }
    } else {
        BasicText(
            text = document.text,
            modifier = modifier.fillMaxWidth().then(semanticsModifier),
            style = effectiveStyle,
            inlineContent = inlineContent,
        )
    }
}
