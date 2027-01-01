package org.mathwright.android.compose

import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RequestOptions
import org.mathwright.android.SpeechHelper

internal fun speechText(engine: MathwrightEngine, info: FormulaInfo): String {
    val fallback = if (info.source.length > 80) info.source.take(80) + "…" else info.source
    return try {
        val request = RequestOptions(info.format, info.display, info.preamble, null, info.wrapWidth)
        SpeechHelper.describe(engine, info.source, request).text().ifBlank { fallback }
    } catch (_: Exception) {
        fallback
    }
}
