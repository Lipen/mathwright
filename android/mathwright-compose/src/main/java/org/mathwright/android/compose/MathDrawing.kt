package org.mathwright.android.compose

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.translate
import org.json.JSONArray
import org.json.JSONObject
import org.mathwright.android.DrawOptions
import org.mathwright.android.DrawPaint
import org.mathwright.android.DrawUnits
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RequestOptions

internal data class DisplayItem(
    val path: Path,
    val fill: Color?,
    val fillCurrent: Boolean,
    val stroke: Color?,
    val strokeCurrent: Boolean,
    val strokeWidth: Float,
)

internal data class MathDisplayList(
    val items: List<DisplayItem>,
)

internal data class MathRenderResult(
    val widthPx: Float,
    val heightPx: Float,
    val ascentPx: Float,
    val descentPx: Float,
    val displayList: MathDisplayList,
)

internal fun renderMath(
    engine: MathwrightEngine,
    info: FormulaInfo,
    pxPerEm: Float,
): MathRenderResult {
    val request = RequestOptions(
        info.format,
        info.display,
        info.preamble,
        null,
        info.wrapWidth,
        info.wrapAlign,
    )
    engine.layout(info.source, request).use { scene ->
        val metrics = scene.metrics()
        val options = DrawOptions(
            pxPerEm.toDouble(),
            0xFF000000.toInt(),
            DrawUnits.PX,
            DrawPaint.THEME,
            4,
            false,
            null,
        )
        val commands = scene.toCommands(options)
        return MathRenderResult(
            widthPx = (metrics.width() * pxPerEm).toFloat(),
            heightPx = ((metrics.ascent() + metrics.descent()) * pxPerEm).toFloat(),
            ascentPx = (metrics.ascent() * pxPerEm).toFloat(),
            descentPx = (metrics.descent() * pxPerEm).toFloat(),
            displayList = parseDisplayList(commands),
        )
    }
}

private fun parseDisplayList(json: String): MathDisplayList {
    val root = JSONObject(json)
    val rawItems = root.optJSONArray("items") ?: JSONArray()
    val items = ArrayList<DisplayItem>(rawItems.length())
    for (index in 0 until rawItems.length()) {
        val raw = rawItems.optJSONObject(index) ?: continue
        val pathData = raw.optString("d", "")
        if (pathData.isEmpty()) {
            continue
        }
        val fill = parsePaintColor(raw, "fill")
        val stroke = parsePaintColor(raw, "stroke")
        items.add(
            DisplayItem(
                path = parseSvgPath(pathData),
                fill = fill?.first,
                fillCurrent = fill?.second ?: false,
                stroke = stroke?.first,
                strokeCurrent = stroke?.second ?: false,
                strokeWidth = if (raw.has("stroke_width")) raw.optDouble("stroke_width", 0.0).toFloat() else 0f,
            ),
        )
    }
    return MathDisplayList(items)
}

private fun parsePaintColor(raw: JSONObject, key: String): Pair<Color?, Boolean>? {
    if (!raw.has(key) || raw.isNull(key)) {
        return null
    }
    val value = raw.optString(key)
    if (value == "currentColor") {
        return null to true
    }
    return parseCssColor(value) to false
}

internal fun parseCssColor(value: String): Color? {
    val hex = value.removePrefix("#")
    return try {
        when (hex.length) {
            3 -> {
                val r = hex.substring(0, 1).repeat(2).toLong(16)
                val g = hex.substring(1, 2).repeat(2).toLong(16)
                val b = hex.substring(2, 3).repeat(2).toLong(16)
                Color(0xFF000000L or (r shl 16) or (g shl 8) or b)
            }
            6 -> Color(0xFF000000L or hex.toLong(16))
            8 -> {
                val r = hex.substring(0, 2).toLong(16)
                val g = hex.substring(2, 4).toLong(16)
                val b = hex.substring(4, 6).toLong(16)
                val a = hex.substring(6, 8).toLong(16)
                Color((a shl 24) or (r shl 16) or (g shl 8) or b)
            }
            else -> null
        }
    } catch (_: NumberFormatException) {
        null
    }
}

private fun parseSvgPath(data: String): Path {
    val path = Path()
    var index = 0
    val length = data.length

    fun skipSeparators() {
        while (index < length && (data[index].isWhitespace() || data[index] == ',')) {
            index++
        }
    }

    fun readNumber(): Float {
        skipSeparators()
        val start = index
        while (index < length) {
            val ch = data[index]
            if (ch.isDigit() || ch == '.' || ch == '-' || ch == '+' || ch == 'e' || ch == 'E') {
                index++
            } else {
                break
            }
        }
        return data.substring(start, index).toFloat()
    }

    while (true) {
        skipSeparators()
        if (index >= length) {
            break
        }
        when (val command = data[index++]) {
            'M' -> path.moveTo(readNumber(), readNumber())
            'm' -> path.relativeMoveTo(readNumber(), readNumber())
            'L' -> path.lineTo(readNumber(), readNumber())
            'l' -> path.relativeLineTo(readNumber(), readNumber())
            'Q' -> path.quadraticTo(readNumber(), readNumber(), readNumber(), readNumber())
            'q' -> path.relativeQuadraticTo(readNumber(), readNumber(), readNumber(), readNumber())
            'C' -> path.cubicTo(
                readNumber(), readNumber(),
                readNumber(), readNumber(),
                readNumber(), readNumber(),
            )
            'c' -> path.relativeCubicTo(
                readNumber(), readNumber(),
                readNumber(), readNumber(),
                readNumber(), readNumber(),
            )
            'Z', 'z' -> path.close()
            else -> {
                // Ignore unknown commands defensively; the renderer emits only M, L, Q, C and Z.
                if (command.isWhitespace()) {
                    continue
                }
            }
        }
    }
    return path
}

internal fun DrawScope.drawDisplayList(
    displayList: MathDisplayList,
    currentColor: Color,
    left: Float = 0f,
    top: Float = 0f,
) {
    translate(left, top) {
        for (item in displayList.items) {
            val fillColor = when {
                item.fillCurrent -> currentColor
                item.fill != null -> item.fill
                else -> null
            }
            if (fillColor != null) {
                drawPath(item.path, color = fillColor)
            }
            val strokeColor = when {
                item.strokeCurrent -> currentColor
                item.stroke != null -> item.stroke
                else -> null
            }
            if (strokeColor != null) {
                drawPath(
                    item.path,
                    color = strokeColor,
                    style = Stroke(width = item.strokeWidth.coerceAtLeast(0f)),
                )
            }
        }
    }
}
