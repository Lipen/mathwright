package org.mathwright.android.compose

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitLongPressOrCancellation
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput

internal fun Modifier.formulaLongPress(
    key: Any?,
    onLongPress: () -> Unit,
): Modifier = pointerInput(key, onLongPress) {
    awaitEachGesture {
        val down = awaitFirstDown(requireUnconsumed = false)
        val press = awaitLongPressOrCancellation(down.id)
        if (press != null) {
            press.consume()
            onLongPress()
        }
    }
}
