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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.WrapAlign

/**
 * Source editor with debounced live vector preview and error recovery.
 *
 * The last valid preview remains visible while the user fixes a broken formula.
 *
 * @param emptyTrailing composable trailing content shown inside the field only while the source is empty.
 * @param singleLine keep long formulas on one horizontally scrollable line.
 * @param maxLines maximum visible lines before the editor scrolls internally.
 */
@Composable
fun MathEditor(
    source: String,
    onSourceChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    format: InputFormat = InputFormat.TEX,
    display: Boolean = true,
    preamble: String? = null,
    wrapWidth: Double? = null,
    wrapAlign: WrapAlign? = null,
    engine: MathwrightEngine = LocalMathwrightEngine.current,
    textStyle: TextStyle = TextStyle.Default,
    color: Color = Color.Unspecified,
    debounceMillis: Long = 100L,
    readOnly: Boolean = false,
    showPreview: Boolean = true,
    onLongClick: ((FormulaInfo) -> Unit)? = null,
    onError: ((MathError) -> Unit)? = null,
    emptyTrailing: (@Composable () -> Unit)? = null,
    singleLine: Boolean = false,
    maxLines: Int = Int.MAX_VALUE,
) {
    val inkColor = resolveInkColor(textStyle, color)
    var debouncedSource by remember { mutableStateOf(source) }
    var fieldValue by remember {
        mutableStateOf(TextFieldValue(source, selection = TextRange(source.length)))
    }
    val currentValue = if (fieldValue.text == source) {
        fieldValue
    } else {
        TextFieldValue(source, selection = TextRange(source.length))
    }
    var error by remember(engine, source, format, display, preamble) { mutableStateOf<MathError?>(null) }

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
            wrapWidth = wrapWidth,
            wrapAlign = wrapAlign,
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
                value = currentValue,
                onValueChange = { updated ->
                    fieldValue = updated
                    if (updated.text != source) {
                        onSourceChange(updated.text)
                    }
                },
                modifier = Modifier.fillMaxWidth(),
                readOnly = readOnly,
                singleLine = singleLine,
                maxLines = maxLines,
                textStyle = editorStyle,
                cursorBrush = SolidColor(inkColor),
                decorationBox = { innerTextField ->
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .border(1.dp, Color(0xFFE3DACA), RectangleShape)
                            .padding(12.dp),
                    ) {
                        if (source.isEmpty()) {
                            BasicText(
                                text = "Enter a formula...",
                                style = editorStyle.copy(color = Color(0xFF6B6458)),
                            )
                        }
                        innerTextField()
                        if (source.isEmpty() && emptyTrailing != null) {
                            Box(
                                modifier = Modifier.align(Alignment.CenterEnd),
                                contentAlignment = Alignment.Center,
                            ) {
                                emptyTrailing()
                            }
                        }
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

    if (!showPreview) {
        editor(modifier.fillMaxWidth())
        return
    }

    BoxWithConstraints(modifier = modifier.fillMaxWidth()) {
        val wide = maxWidth >= 560.dp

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
