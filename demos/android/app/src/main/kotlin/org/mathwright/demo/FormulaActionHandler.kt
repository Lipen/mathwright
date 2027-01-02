package org.mathwright.demo

import android.content.Context
import android.net.Uri
import org.mathwright.android.FormulaActions
import org.mathwright.android.FormulaConversion
import org.mathwright.android.FormulaExportOptions
import org.mathwright.android.FormulaTextFormat
import org.mathwright.android.InputFormat
import org.mathwright.android.Limits
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RequestOptions
import org.mathwright.android.compose.FormulaInfo

/** Demo wrapper over the public Android FormulaActions helper. */
class FormulaActionHandler(
    private val context: Context,
    engine: MathwrightEngine,
    private val limits: Limits? = null,
) {
    private val actions = FormulaActions(context, engine, limits)

    fun request(info: FormulaInfo): RequestOptions = RequestOptions(
        info.format,
        info.display,
        info.preamble,
        limits,
    )

    fun convert(info: FormulaInfo, target: FormulaTextFormat): FormulaConversion =
        actions.convert(info.source, request(info), target)

    fun detectFormat(source: String): InputFormat? = actions.detectFormat(source)

    fun resolveFormat(source: String): InputFormat? = actions.resolveFormat(source)

    fun readClipboardText(): String? = actions.readClipboardText()

    fun copyPlainText(text: String, label: String) = actions.copyPlainText(text, label)

    fun copyText(info: FormulaInfo, target: FormulaTextFormat): FormulaConversion =
        actions.copyText(info.source, request(info), target)

    fun copyImage(
        info: FormulaInfo,
        settings: ExportSettings = ExportSettingsStore.load(context),
    ): Uri = actions.copyImage(info.source, request(info), settings.toFormulaExportOptions())

    fun shareImage(
        info: FormulaInfo,
        svg: Boolean = false,
        settings: ExportSettings = ExportSettingsStore.load(context),
    ) = actions.shareImage(info.source, request(info), svg, settings.toFormulaExportOptions())

    fun shareText(info: FormulaInfo, target: FormulaTextFormat) =
        actions.shareText(info.source, request(info), target)
}

internal fun ExportSettings.toFormulaExportOptions(): FormulaExportOptions =
    FormulaExportOptions(background.rgba, scale.pxPerEm, margin.em)
