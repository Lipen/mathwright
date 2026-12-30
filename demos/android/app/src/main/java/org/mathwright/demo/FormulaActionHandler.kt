package org.mathwright.demo

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.net.Uri
import androidx.core.content.FileProvider
import java.io.File
import java.io.FileOutputStream
import java.util.Locale
import kotlin.math.roundToInt
import org.json.JSONArray
import org.json.JSONObject
import org.mathwright.android.BitmapHelper
import org.mathwright.android.ColorMode
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RgbaOptions
import org.mathwright.android.RequestOptions
import org.mathwright.android.SvgOptions
import org.mathwright.android.compose.ConversionResult
import org.mathwright.android.compose.FormulaInfo
import org.mathwright.android.compose.FormulaTextFormat

/** Executes clipboard, replace and share actions for formulas in the Android demo. */
class FormulaActionHandler(
    private val context: Context,
    private val engine: MathwrightEngine,
    private val limits: org.mathwright.android.Limits? = null,
) {
    private val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager

    fun request(info: FormulaInfo): RequestOptions = RequestOptions(
        info.format,
        info.display,
        info.preamble,
        limits,
    )

    fun convert(info: FormulaInfo, target: FormulaTextFormat): ConversionResult {
        val request = request(info)
        if (target == FormulaTextFormat.MATHML) {
            val result = engine.renderMathml(info.source, request)
            return ConversionResult(result.markup(), emptyList())
        }
        val raw = engine.exportText(target.wireName, info.source, request)
        val json = JSONObject(raw)
        val losses = ArrayList<String>()
        val rawLosses: JSONArray = json.optJSONArray("losses") ?: JSONArray()
        for (index in 0 until rawLosses.length()) {
            val item = rawLosses.optJSONObject(index)
            losses.add(item?.optString("message")?.takeIf { it.isNotBlank() } ?: item?.toString() ?: "loss")
        }
        return ConversionResult(json.optString("text"), losses)
    }

    fun detectFormat(source: String): InputFormat? {
        return try {
            val request = RequestOptions(InputFormat.AUTO, false, null, limits)
            val json = JSONObject(engine.parse(source, request))
            val wire = json.optString("format")
            InputFormat.entries.firstOrNull { it.wireName() == wire }
        } catch (_: Exception) {
            null
        }
    }

    fun copyPlainText(text: String, label: String) {
        clipboard.setPrimaryClip(ClipData.newPlainText(label, text))
    }

    fun copyText(info: FormulaInfo, target: FormulaTextFormat): ConversionResult {
        val result = convert(info, target)
        copyPlainText(result.text, "Mathwright ${target.title}")
        return result
    }

    fun copyImage(info: FormulaInfo): Uri {
        val file = createPngFile(info)
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", file)
        val clip = ClipData.newUri(context.contentResolver, "Mathwright formula", uri)
        clipboard.setPrimaryClip(clip)
        return uri
    }

    fun shareImage(info: FormulaInfo, svg: Boolean = false) {
        val file = if (svg) createSvgFile(info) else createPngFile(info)
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", file)
        val mime = if (svg) "image/svg+xml" else "image/png"
        val send = Intent(Intent.ACTION_SEND).apply {
            type = mime
            putExtra(Intent.EXTRA_STREAM, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        val chooser = Intent.createChooser(send, "Share formula")
        if (context !is Activity) {
            chooser.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(chooser)
    }

    fun shareText(info: FormulaInfo, target: FormulaTextFormat) {
        val result = convert(info, target)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_TEXT, result.text)
        }
        val chooser = Intent.createChooser(send, "Share formula")
        if (context !is Activity) {
            chooser.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(chooser)
    }

    private fun createPngFile(info: FormulaInfo): File {
        val options = RgbaOptions(
            EXPORT_PX_PER_EM,
            INK_RGBA,
            0,
            0,
            false,
            PAPER_RGBA,
        )
        val image = engine.renderRgba(info.source, request(info), options)
        val tight = BitmapHelper.toBitmap(image)
        val margin = exportMarginPx()
        val padded = Bitmap.createBitmap(
            tight.width + margin * 2,
            tight.height + margin * 2,
            Bitmap.Config.ARGB_8888,
        )
        val canvas = Canvas(padded)
        canvas.drawColor(PAPER_ARGB)
        canvas.drawBitmap(tight, margin.toFloat(), margin.toFloat(), null)
        tight.recycle()
        val file = newShareFile("png")
        FileOutputStream(file).use { output ->
            padded.compress(Bitmap.CompressFormat.PNG, 100, output)
        }
        padded.recycle()
        return file
    }

    private fun createSvgFile(info: FormulaInfo): File {
        val options = SvgOptions(
            EXPORT_PX_PER_EM,
            INK_RGBA,
            ColorMode.RESOLVED,
            PAPER_RGBA,
            3,
            true,
            true,
        )
        val raw = engine.renderSvg(info.source, request(info), options)
        val svg = withSvgMargin(raw, exportMarginPx())
        val file = newShareFile("svg")
        file.writeText(svg, Charsets.UTF_8)
        return file
    }

    private fun exportMarginPx(): Int = (EXPORT_PX_PER_EM * EXPORT_MARGIN_EM).roundToInt()

    private fun withSvgMargin(svg: String, margin: Int): String {
        val rootMatch = Regex("<svg\\b[^>]*>").find(svg) ?: return svg
        val root = rootMatch.value
        val widthText = Regex("\\bwidth=\"([^\"]+)\"").find(root)?.groupValues?.get(1) ?: return svg
        val heightText = Regex("\\bheight=\"([^\"]+)\"").find(root)?.groupValues?.get(1) ?: return svg
        val width = widthText.toDoubleOrNull() ?: return svg
        val height = heightText.toDoubleOrNull() ?: return svg
        val outWidth = width + margin * 2
        val outHeight = height + margin * 2
        val format = { value: Double ->
            if (value % 1.0 == 0.0) value.toInt().toString() else String.format(Locale.US, "%.2f", value)
        }
        val outWidthText = format(outWidth)
        val outHeightText = format(outHeight)
        val newRoot = root
            .replaceFirst(Regex("\\bwidth=\"[^\"]+\""), "width=\"$outWidthText\"")
            .replaceFirst(Regex("\\bheight=\"[^\"]+\""), "height=\"$outHeightText\"")
            .replaceFirst(Regex("\\bviewBox=\"[^\"]+\""), "viewBox=\"0 0 $outWidthText $outHeightText\"")
        val close = svg.lastIndexOf("</svg>")
        if (close < 0) return svg
        val rest = svg.substring(rootMatch.range.last + 1, close)
        val titleMatch = Regex("<title>.*?</title>\\s*", RegexOption.DOT_MATCHES_ALL).find(rest)
        val title = titleMatch?.value.orEmpty()
        val body = if (titleMatch != null) rest.removeRange(titleMatch.range) else rest
        val prefix = svg.substring(0, rootMatch.range.first)
        return buildString {
            append(prefix)
            append(newRoot)
            append('\n')
            append(title)
            append("<rect x=\"0\" y=\"0\" width=\"$outWidthText\" height=\"$outHeightText\" fill=\"$PAPER_HEX\"/>\n")
            append("<g transform=\"translate($margin $margin)\">\n")
            append(body.trimStart('\n'))
            append("\n</g>\n</svg>\n")
        }
    }

    private fun newShareFile(extension: String): File {
        val directory = File(context.cacheDir, "mathwright-shared")
        if (!directory.exists()) {
            directory.mkdirs()
        }
        directory.listFiles()?.forEach { it.delete() }
        return File(directory, "formula-${System.currentTimeMillis()}.$extension")
    }

    private companion object {
        const val INK_RGBA = 0x11100DFF.toInt()
        const val PAPER_RGBA = 0xF6F1E7FF.toInt()
        const val PAPER_ARGB = 0xFFF6F1E7.toInt()
        const val PAPER_HEX = "#F6F1E7"
        const val EXPORT_PX_PER_EM = 48.0
        const val EXPORT_MARGIN_EM = 0.5
    }
}
