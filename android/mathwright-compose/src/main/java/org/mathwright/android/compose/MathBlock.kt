package org.mathwright.android.compose

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.WrapAlign

private sealed interface MathBlockState {
    data object Loading : MathBlockState
    data class Ready(val result: MathRenderResult) : MathBlockState
    data class Failed(val error: MathError) : MathBlockState
}

internal fun TextStyle.fontSizePx(density: androidx.compose.ui.unit.Density): Float {
    val size = if (fontSize != TextUnit.Unspecified) fontSize else 16.sp
    return with(density) { size.toPx() }
}

internal fun resolveInkColor(style: TextStyle, color: Color): Color = when {
    color.isSpecified -> color
    style.color.isSpecified -> style.color
    else -> Color.Black
}

/**
 * Renders one vector formula from any supported Mathwright input format.
 *
 * The formula is drawn from `draw-commands/1` paths, so it stays sharp at any scale and follows
 * the supplied content color. Long-press invokes [onLongClick] and is also exposed as an
 * accessibility action.
 */
@Composable
fun MathBlock(
    source: String,
    format: InputFormat = InputFormat.TEX,
    display: Boolean = true,
    modifier: Modifier = Modifier,
    style: TextStyle = TextStyle.Default,
    color: Color = Color.Unspecified,
    engine: MathwrightEngine = LocalMathwrightEngine.current,
    preamble: String? = null,
    wrapWidth: Double? = null,
    wrapAlign: WrapAlign? = null,
    align: Alignment.Horizontal = Alignment.Start,
    onLongClick: ((FormulaInfo) -> Unit)? = null,
    onError: ((MathError) -> Unit)? = null,
) {
    val density = LocalDensity.current
    val inkColor = resolveInkColor(style, color)
    val pxPerEm = style.fontSizePx(density)
    val info = FormulaInfo(source, format, display, preamble, wrapWidth, wrapAlign)
    var state by remember { mutableStateOf<MathBlockState>(MathBlockState.Loading) }
    var lastReady by remember { mutableStateOf<MathRenderResult?>(null) }
    var speech by remember(info) { mutableStateOf(source) }

    LaunchedEffect(engine, source, format, display, preamble, wrapWidth, wrapAlign, pxPerEm) {
        if (source.isEmpty()) {
            lastReady = null
            state = MathBlockState.Loading
            return@LaunchedEffect
        }
        state = MathBlockState.Loading
        val outcome = withContext(Dispatchers.Default) {
            try {
                MathBlockState.Ready(renderMath(engine, info, pxPerEm))
            } catch (error: Exception) {
                val code = (error as? org.mathwright.android.MathwrightException)?.code()
                MathBlockState.Failed(MathError(error.message ?: "Mathwright render failed", code))
            }
        }
        state = outcome
        if (outcome is MathBlockState.Ready) {
            lastReady = outcome.result
        } else if (outcome is MathBlockState.Failed) {
            onError?.invoke(outcome.error)
        }
    }

    LaunchedEffect(engine, source, format, display, preamble, wrapWidth, wrapAlign) {
        speech = if (source.isEmpty()) {
            ""
        } else {
            withContext(Dispatchers.Default) { speechText(engine, info) }
        }
    }

    val active = when (val current = state) {
        is MathBlockState.Ready -> current.result
        else -> lastReady
    }
    val error = (state as? MathBlockState.Failed)?.error

    if (active == null) {
        val fallbackColor = if (error != null) Color(0xFFB42318) else inkColor
        val shownSource = if (source.length > 80) source.take(80) + "…" else source
        val fallbackModifier = modifier.semantics {
            contentDescription = if (error != null) {
                "Formula error: ${error.message}. Source: $shownSource"
            } else {
                speech
            }
        }
        if (error != null) {
            Column(modifier = fallbackModifier) {
                BasicText(
                    text = shownSource,
                    style = style.copy(fontFamily = FontFamily.Monospace, color = fallbackColor),
                )
                BasicText(
                    text = error.message,
                    modifier = Modifier.padding(top = 4.dp),
                    style = TextStyle(
                        fontFamily = FontFamily.Monospace,
                        fontSize = 12.sp,
                        color = fallbackColor,
                    ),
                )
            }
        } else {
            BasicText(
                text = shownSource,
                modifier = fallbackModifier,
                style = style.copy(fontFamily = FontFamily.Monospace, color = fallbackColor),
            )
        }
        return
    }

    val formulaModifier = modifier
        .then(
            if (onLongClick != null) {
                Modifier.pointerInput(info, onLongClick) {
                    detectTapGestures(onLongPress = { onLongClick(info) })
                }
            } else {
                Modifier
            },
        )
        .semantics {
            contentDescription = if (error != null) {
                "$speech. Error: ${error.message}"
            } else {
                speech
            }
            if (onLongClick != null) {
                customActions = listOf(
                    CustomAccessibilityAction("Formula actions") {
                        onLongClick(info)
                        true
                    },
                )
            }
        }

    Column(
        modifier = formulaModifier,
        horizontalAlignment = align,
    ) {
        Canvas(
            modifier = Modifier
                .width(with(density) { active.widthPx.toDp() })
                .height(with(density) { active.heightPx.toDp() }),
        ) {
            drawDisplayList(active.displayList, inkColor)
        }
        if (error != null) {
            BasicText(
                text = error.message,
                style = TextStyle(
                    fontFamily = FontFamily.Monospace,
                    fontSize = 12.sp,
                    color = Color(0xFFB42318),
                ),
            )
        }
    }
}
