package org.mathwright.android.compose

import androidx.compose.runtime.staticCompositionLocalOf
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.WrapAlign

/** Description of one formula rendered by a Compose component. */
data class FormulaInfo(
    val source: String,
    val format: InputFormat = InputFormat.TEX,
    val display: Boolean = false,
    val preamble: String? = null,
    val wrapWidth: Double? = null,
    val wrapAlign: WrapAlign? = null,
)

/** Human-readable formula error reported by the Compose layer. */
data class MathError(
    val message: String,
    val code: String? = null,
)

/** Text export formats exposed by the Android engine and formula action layer. */
typealias FormulaTextFormat = org.mathwright.android.FormulaTextFormat

/** Result of exporting one formula to a text or markup format. */
typealias ConversionResult = org.mathwright.android.FormulaConversion

/** Composition-local engine supplied by the host application. */
val LocalMathwrightEngine = staticCompositionLocalOf<MathwrightEngine> {
    error("Provide LocalMathwrightEngine before rendering math")
}
