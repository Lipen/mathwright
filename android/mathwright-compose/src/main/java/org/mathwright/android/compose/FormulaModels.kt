package org.mathwright.android.compose

import androidx.compose.runtime.staticCompositionLocalOf
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine

/** Description of one formula rendered by a Compose component. */
data class FormulaInfo(
    val source: String,
    val format: InputFormat = InputFormat.TEX,
    val display: Boolean = false,
    val preamble: String? = null,
)

/** Human-readable formula error reported by the Compose layer. */
data class MathError(
    val message: String,
    val code: String? = null,
)

/** Text export formats exposed by the Android engine and formula action layer. */
enum class FormulaTextFormat(val wireName: String, val title: String) {
    TEX("tex", "TeX"),
    UNICODEMATH("unicodemath", "UnicodeMath"),
    MATHML("mathml", "MathML"),
    OMML("omml", "OMML"),
}

/** Result of exporting one formula to a text or markup format. */
data class ConversionResult(
    val text: String,
    val losses: List<String>,
)

/** Composition-local engine supplied by the host application. */
val LocalMathwrightEngine = staticCompositionLocalOf<MathwrightEngine> {
    error("Provide LocalMathwrightEngine before rendering math")
}
