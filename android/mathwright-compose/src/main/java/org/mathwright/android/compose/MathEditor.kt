package org.mathwright.android.compose

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine

/**
 * Source editor with debounced live vector preview and error recovery.
 *
 * The last valid preview remains visible while the user fixes a broken formula.
 */
@Composable
fun MathEditor(
    source: String,
    onSourceChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    format: InputFormat = InputFormat.TEX,
    display: Boolean = true,
    preamble: String? = null,
    engine: MathwrightEngine = LocalMathwrightEngine.current,
    textStyle: TextStyle = TextStyle.Default,
    color: Color = Color.Unspecified,
    debounceMillis: Long = 100L,
    readOnly: Boolean = false,
    onLongClick: ((FormulaInfo) -> Unit)? = null,
    onError: ((MathError) -> Unit)? = null,
) {
    val density = LocalDensity.current
    val inkColor = resolveInkColor(textStyle, color)
    var debouncedSource by remember(source) { mutableStateOf(source) }
    var error by remember(source, format, display, preamble) { mutableStateOf<MathError?>(null) }

    LaunchedEffect(source, format, display, preamble) {
        error = null
    }

    LaunchedEffect(source, debounceMillis) {
        if (debounceMillis > 0) {
            delay(debounceMillis)
        }
        debouncedSource = source
    }

    val editorStyle = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontSize = 15.sp,
        color = inkColor,
    )

    BoxWithConstraints(modifier = modifier.fillMaxWidth()) {
        val wide = maxWidth >= 560.dp
        val preview: @Composable (Modifier) -> Unit = { previewModifier ->
            MathBlock(
                source = debouncedSource,
                format = format,
                display = display,
                modifier = previewModifier,
                style = textStyle,
                color = inkColor,
                engine = engine,
                preamble = preamble,
                onLongClick = onLongClick,
                onError = {
                    error = it
                    onError?.invoke(it)
                },
            )
        }
        val editor: @Composable (Modifier) -> Unit = { editorModifier ->
            Column(modifier = editorModifier) {
                BasicTextField(
                    value = source,
                    onValueChange = onSourceChange,
                    modifier = Modifier.fillMaxWidth(),
                    readOnly = readOnly,
                    textStyle = editorStyle,
                    cursorBrush = SolidColor(inkColor),
                    decorationBox = { innerTextField ->
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .border(1.dp, Color(0xFFE3DACA), androidx.compose.foundation.shape.RoundedCornerShape(12.dp))
                                .padding(12.dp),
                        ) {
                            if (source.isEmpty()) {
                                BasicText(
                                    text = "Введите формулу...",
                                    style = editorStyle.copy(color = Color(0xFF6B6458)),
                                )
                            }
                            innerTextField()
                        }
                    },
                )
                error?.let { current ->
                    BasicText(
                        text = current.message,
                        modifier = Modifier.padding(top = 8.dp),
                        style = TextStyle(
                            fontFamily = FontFamily.Monospace,
                            fontSize = 12.sp,
                            color = Color(0xFFB42318),
                        ),
                    )
                }
            }
        }

        if (wide) {
            Row(modifier = Modifier.fillMaxWidth()) {
                editor(Modifier.weight(1f).padding(end = 16.dp))
                preview(Modifier.weight(1f))
            }
        } else {
            Column(modifier = Modifier.fillMaxWidth()) {
                preview(Modifier.fillMaxWidth().padding(bottom = 12.dp))
                editor(Modifier.fillMaxWidth())
            }
        }
    }
}
