package org.mathwright.demo

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.net.Uri
import androidx.core.content.FileProvider
import java.io.File
import java.io.FileOutputStream
import kotlin.math.ceil
import kotlin.math.roundToInt
import org.json.JSONArray
import org.json.JSONObject
import org.mathwright.android.BitmapHelper
import org.mathwright.android.ColorMode
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.MathwrightScene
import org.mathwright.android.RenderOptions
import org.mathwright.android.RequestOptions
import org.mathwright.android.Viewport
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

    /**
     * Resolves Auto input for the demo UI.
     *
     * Core Auto detection stays strict for its stable probe contract. If deterministic probes
     * find nothing, the demo attempts TeX only, matching the familiar default without guessing
     * across formats that TeX could accept as a wrong expression.
     */
    fun resolveFormat(source: String): InputFormat? {
        if (source.isBlank()) {
            return null
        }
        detectFormat(source)?.let { return it }
        return try {
            engine.parse(source, RequestOptions(InputFormat.TEX, false, null, limits))
            InputFormat.TEX
        } catch (_: Exception) {
            null
        }
    }

    fun readClipboardText(): String? {
        val clip = clipboard.primaryClip ?: return null
        if (clip.itemCount == 0) {
            return null
        }
        return clip.getItemAt(0)
            .coerceToText(context)
            .toString()
            .takeIf { it.isNotBlank() }
    }

    private fun copyPlainText(text: String, label: String) {
        clipboard.setPrimaryClip(ClipData.newPlainText(label, text))
    }

    fun copyText(info: FormulaInfo, target: FormulaTextFormat): ConversionResult {
        val result = convert(info, target)
        copyPlainText(result.text, "Mathwright ${target.title}")
        return result
    }

    fun copyImage(
        info: FormulaInfo,
        settings: ExportSettings = ExportSettingsStore.load(context),
    ): Uri {
        val file = createPngFile(info, settings)
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", file)
        val clip = ClipData.newUri(context.contentResolver, "Mathwright formula", uri)
        clipboard.setPrimaryClip(clip)
        return uri
    }

    fun shareImage(
        info: FormulaInfo,
        svg: Boolean = false,
        settings: ExportSettings = ExportSettingsStore.load(context),
    ) {
        val file = if (svg) createSvgFile(info, settings) else createPngFile(info, settings)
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

    private fun createPngFile(info: FormulaInfo, settings: ExportSettings): File {
        val scene = engine.layout(info.source, request(info))
        val image = try {
            scene.renderRgba(exportRenderOptions(scene, settings))
        } finally {
            scene.close()
        }
        val bitmap = BitmapHelper.toBitmap(image)
        val file = newShareFile("png")
        FileOutputStream(file).use { output ->
            bitmap.compress(Bitmap.CompressFormat.PNG, 100, output)
        }
        bitmap.recycle()
        return file
    }

    private fun createSvgFile(info: FormulaInfo, settings: ExportSettings): File {
        val scene = engine.layout(info.source, request(info))
        val svg = try {
            scene.renderSvg(exportRenderOptions(scene, settings))
        } finally {
            scene.close()
        }
        val file = newShareFile("svg")
        file.writeText(svg, Charsets.UTF_8)
        return file
    }

    private fun exportRenderOptions(scene: MathwrightScene, settings: ExportSettings): RenderOptions {
        val metrics = scene.metrics()
        val pxPerEm = settings.scale.pxPerEm
        val marginPx = (pxPerEm * settings.margin.em).roundToInt()
        val naturalWidthPx = ceil(metrics.width() * pxPerEm).toInt()
        val naturalHeightPx = ceil((metrics.ascent() + metrics.descent()) * pxPerEm).toInt()
        val viewport = Viewport(
            -marginPx.toDouble(),
            -marginPx.toDouble(),
            (naturalWidthPx + marginPx * 2).toDouble(),
            (naturalHeightPx + marginPx * 2).toDouble(),
        )
        return RenderOptions(
            pxPerEm,
            INK_RGBA,
            ColorMode.RESOLVED,
            settings.background.rgba,
            3,
            0,
            0,
            false,
            true,
            true,
            viewport,
        )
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
    }
}
