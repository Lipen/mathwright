package org.mathwright.android.compose

import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RequestOptions
import org.mathwright.android.SpeechHelper

internal fun speechText(engine: MathwrightEngine, info: FormulaInfo): String {
    return try {
        val request = RequestOptions(info.format, info.display, info.preamble, null)
        SpeechHelper.describe(engine, info.source, request).text().ifBlank { info.source }
    } catch (_: Exception) {
        info.source
    }
}
