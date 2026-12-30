package org.mathwright.android.compose

import org.json.JSONObject
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RequestOptions

internal fun speechText(engine: MathwrightEngine, info: FormulaInfo): String {
    return try {
        val request = RequestOptions(info.format, info.display, info.preamble, null)
        JSONObject(engine.speech(info.source, request)).optString("text").ifBlank { info.source }
    } catch (_: Exception) {
        info.source
    }
}
