package org.mathwright.demo

import android.content.Context
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.text.BasicText
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.mathwright.android.InputFormat
import org.mathwright.android.SpeechHelper
import org.mathwright.android.compose.FormulaInfo
import org.mathwright.android.compose.FormulaTextFormat
import org.mathwright.android.compose.LocalMathwrightEngine
import org.mathwright.android.compose.MathBlock

internal val Paper = Color(0xFFF6F1E7)
internal val Card = Color(0xFFFFFFFF)
internal val Border = Color(0xFFE3DACA)
internal val Ink = Color(0xFF11100D)
internal val Muted = Color(0xFF6B6458)
internal val Accent = Color(0xFF2563EB)
internal val AccentSoft = Color(0xFFE9F0FE)
internal val ErrorRed = Color(0xFFB42318)

internal enum class FormulaAlignment(val title: String, val iconRes: Int) {
    LEFT("Left", R.drawable.ic_align_left),
    CENTER("Center", R.drawable.ic_align_center),
    RIGHT("Right", R.drawable.ic_align_right),
}

enum class ExportBackground(val title: String, val rgba: Int?) {
    WHITE("White", 0xFFFFFFFF.toInt()),
    PAPER("Paper", 0xF6F1E7FF.toInt()),
    TRANSPARENT("Transparent", null),
}

enum class ExportScale(val title: String, val pxPerEm: Double) {
    SMALL("Small", 32.0),
    STANDARD("Standard", 48.0),
    LARGE("Large", 64.0),
}

enum class ExportMargin(val title: String, val em: Double) {
    TIGHT("Tight", 0.25),
    STANDARD("Standard", 0.5),
    WIDE("Wide", 0.75),
}

data class ExportSettings(
    val background: ExportBackground = ExportBackground.WHITE,
    val scale: ExportScale = ExportScale.STANDARD,
    val margin: ExportMargin = ExportMargin.STANDARD,
)

internal object ExportSettingsStore {
    private const val PREFS = "mathwright_demo_export"
    private const val KEY_BACKGROUND = "background"
    private const val KEY_SCALE = "scale"
    private const val KEY_MARGIN = "margin"

    fun load(context: Context): ExportSettings {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        return ExportSettings(
            background = enumValue(prefs.getString(KEY_BACKGROUND, null), ExportBackground.WHITE),
            scale = enumValue(prefs.getString(KEY_SCALE, null), ExportScale.STANDARD),
            margin = enumValue(prefs.getString(KEY_MARGIN, null), ExportMargin.STANDARD),
        )
    }

    fun save(context: Context, settings: ExportSettings) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_BACKGROUND, settings.background.name)
            .putString(KEY_SCALE, settings.scale.name)
            .putString(KEY_MARGIN, settings.margin.name)
            .apply()
    }

    private inline fun <reified T : Enum<T>> enumValue(raw: String?, fallback: T): T =
        enumValues<T>().firstOrNull { it.name == raw } ?: fallback
}

internal fun formatTitle(format: InputFormat): String = when (format) {
    InputFormat.TEX -> "TeX"
    InputFormat.UNICODEMATH -> "UnicodeMath"
    InputFormat.TYPST_MATH -> "Typst math"
    InputFormat.MATHML -> "MathML"
    InputFormat.OMML -> "OMML"
    InputFormat.ASCIIMATH -> "AsciiMath"
    InputFormat.AST_JSON -> "AST JSON"
    InputFormat.AUTO -> "Auto"
}

@Composable
fun MathwrightDemoTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = lightColorScheme(
            primary = Accent,
            onPrimary = Color.White,
            primaryContainer = AccentSoft,
            onPrimaryContainer = Ink,
            background = Paper,
            onBackground = Ink,
            surface = Card,
            onSurface = Ink,
            outline = Border,
            error = ErrorRed,
        ),
        content = content,
    )
}

@Composable
internal fun FormulaActionButton(
    label: String,
    primary: Boolean = false,
    iconRes: Int? = null,
    onClick: () -> Unit,
) {
    val contentColor = if (primary) Color.White else Ink
    Surface(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        shape = RectangleShape,
        color = if (primary) Accent else Color.Transparent,
        border = if (primary) null else BorderStroke(1.dp, Border),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 13.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (iconRes != null) {
                Icon(
                    painter = painterResource(iconRes),
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                    tint = contentColor,
                )
                Spacer(Modifier.width(10.dp))
            }
            Text(
                text = label,
                color = contentColor,
                fontWeight = if (primary) FontWeight.SemiBold else FontWeight.Normal,
                fontSize = 15.sp,
            )
        }
    }
}

@Composable
internal fun ExamplesButton(onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 4.dp, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            painter = painterResource(R.drawable.ic_list),
            contentDescription = null,
            modifier = Modifier.size(16.dp),
            tint = Accent,
        )
        Spacer(Modifier.width(4.dp))
        Text(
            text = "Examples",
            color = Accent,
            fontSize = 12.sp,
            fontWeight = FontWeight.SemiBold,
        )
    }
}

@Composable
internal fun PasteButton(onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .size(36.dp)
            .clickable(role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            painter = painterResource(R.drawable.ic_paste),
            contentDescription = "Paste from clipboard",
            modifier = Modifier.size(20.dp),
            tint = Muted.copy(alpha = 0.55f),
        )
    }
}

@Composable
internal fun CopyButton(onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .size(36.dp)
            .clickable(role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            painter = painterResource(R.drawable.ic_copy),
            contentDescription = "Copy parsed output",
            modifier = Modifier.size(18.dp),
            tint = Muted.copy(alpha = 0.55f),
        )
    }
}

/**
 * Preview-first formula card with display/inline and alignment controls.
 *
 * Long-press invokes [onLongClick] when provided.
 */
@Composable
internal fun FormulaPreviewCard(
    source: String,
    format: InputFormat,
    display: Boolean,
    onDisplayChange: (Boolean) -> Unit,
    alignment: FormulaAlignment,
    onAlignmentChange: (FormulaAlignment) -> Unit,
    modifier: Modifier = Modifier,
    fontSize: TextUnit = 28.sp,
    onLongClick: ((FormulaInfo) -> Unit)? = null,
    onPreviewError: ((String?) -> Unit)? = null,
) {
    val engine = LocalMathwrightEngine.current
    val horizontalAlignment = when (alignment) {
        FormulaAlignment.LEFT -> Alignment.Start
        FormulaAlignment.CENTER -> Alignment.CenterHorizontally
        FormulaAlignment.RIGHT -> Alignment.End
    }

    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = RectangleShape,
        color = Paper,
        border = BorderStroke(1.dp, Border),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(min = 124.dp),
        ) {
            Box(
                modifier = Modifier
                    .align(Alignment.Center)
                    .fillMaxWidth()
                    .padding(start = 16.dp, top = 14.dp, end = 16.dp, bottom = 52.dp),
                contentAlignment = Alignment.Center,
            ) {
                if (source.isBlank()) {
                    Text("Formula preview", color = Muted, fontSize = 14.sp)
                } else {
                    MathBlock(
                        source = source,
                        format = format,
                        display = display,
                        modifier = Modifier.fillMaxWidth(),
                        style = TextStyle(fontSize = fontSize, color = Ink),
                        color = Ink,
                        engine = engine,
                        align = horizontalAlignment,
                        onLongClick = onLongClick,
                        onError = { onPreviewError?.invoke(it.message) },
                    )
                }
            }
            Row(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .fillMaxWidth()
                    .padding(start = 12.dp, end = 12.dp, bottom = 10.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val modeBackground = if (display) Accent else AccentSoft
                val modeBorder = Accent
                val modeText = if (display) Color.White else Ink
                Box(
                    modifier = Modifier
                        .height(34.dp)
                        .background(modeBackground, RectangleShape)
                        .border(1.dp, modeBorder, RectangleShape)
                        .toggleable(
                            value = display,
                            role = Role.Switch,
                            onValueChange = onDisplayChange,
                        ),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = if (display) "Display" else "Inline",
                        modifier = Modifier.padding(horizontal = 12.dp),
                        color = modeText,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 11.sp,
                    )
                }
                val nextAlignment =
                    FormulaAlignment.entries[(alignment.ordinal + 1) % FormulaAlignment.entries.size]
                Box(
                    modifier = Modifier
                        .height(34.dp)
                        .background(Card, RectangleShape)
                        .border(1.dp, Border, RectangleShape)
                        .semantics {
                            contentDescription = "Alignment"
                            stateDescription = alignment.title
                        }
                        .clickable(role = Role.Button) { onAlignmentChange(nextAlignment) }
                        .padding(horizontal = 12.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        painter = painterResource(alignment.iconRes),
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                        tint = Ink,
                    )
                }
            }
        }
    }
}

private data class DemoExample(
    val title: String,
    val format: InputFormat,
    val source: String,
)

private val QUICK_EXAMPLES = listOf(
    DemoExample("Fraction and root", InputFormat.TEX, "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}"),
    DemoExample("Quadratic formula", InputFormat.TEX, "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}"),
    DemoExample("Gaussian integral", InputFormat.TEX, "\\int_{-\\infty}^{\\infty} e^{-x^2} dx = \\sqrt{\\pi}"),
    DemoExample("Matrix", InputFormat.TEX, "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}"),
    DemoExample("Euler identity", InputFormat.TEX, "e^{i\\pi} + 1 = 0"),
    DemoExample("Unicode fraction", InputFormat.UNICODEMATH, "(a+b)/c = √(x² + y²)"),
    DemoExample("Unicode integral", InputFormat.UNICODEMATH, "int_0^1 x² dx = 1/3"),
    DemoExample("Unicode sum", InputFormat.UNICODEMATH, "∑_(k=1)^n k = (n(n+1))/2"),
    DemoExample("Typst fraction", InputFormat.TYPST_MATH, "frac(a + b, c) = sqrt(x^2 + y^2)"),
    DemoExample("Typst integral", InputFormat.TYPST_MATH, "integral_0^1 x^2 d x = 1/3"),
    DemoExample("AsciiMath fraction", InputFormat.ASCIIMATH, "(a+b)/c = sqrt(x^2 + y^2)"),
    DemoExample("AsciiMath matrix", InputFormat.ASCIIMATH, "[[a,b],[c,d]]"),
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun FormulaExamplesSheet(
    onSelect: (source: String, format: InputFormat) -> Unit,
    onDismiss: () -> Unit,
) {
    val engine = LocalMathwrightEngine.current
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = Card,
        shape = RectangleShape,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .padding(horizontal = 20.dp)
                .padding(bottom = 28.dp),
        ) {
            Text("Examples", style = MaterialTheme.typography.titleLarge, color = Ink)
            Spacer(Modifier.height(4.dp))
            Text(
                text = "Rendered previews across supported formats. Tap one to load it into the editor.",
                color = Muted,
                fontSize = 12.sp,
            )
            Spacer(Modifier.height(14.dp))
            QUICK_EXAMPLES.forEach { example ->
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(bottom = 8.dp)
                        .clickable(role = Role.Button) {
                            onSelect(example.source, example.format)
                        },
                    shape = RectangleShape,
                    color = Card,
                    border = BorderStroke(1.dp, Border),
                ) {
                    Column(modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp)) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                text = example.title,
                                color = Ink,
                                fontSize = 13.sp,
                                fontWeight = FontWeight.SemiBold,
                            )
                            Spacer(Modifier.weight(1f))
                            Text(
                                text = formatTitle(example.format),
                                color = Muted,
                                fontSize = 10.sp,
                                fontWeight = FontWeight.Bold,
                                letterSpacing = 1.sp,
                            )
                        }
                        Spacer(Modifier.height(6.dp))
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .background(Paper, RectangleShape)
                                .padding(horizontal = 10.dp, vertical = 8.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            MathBlock(
                                source = example.source,
                                format = example.format,
                                display = true,
                                modifier = Modifier.fillMaxWidth(),
                                style = TextStyle(fontSize = 18.sp, color = Ink),
                                color = Ink,
                                engine = engine,
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
internal fun ExportSettingsDialog(
    settings: ExportSettings,
    onSettingsChange: (ExportSettings) -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Card,
        shape = RectangleShape,
        title = {
            Text(
                text = "Export settings",
                style = MaterialTheme.typography.titleLarge,
                color = Ink,
            )
        },
        text = {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState()),
            ) {
                Text(
                    text = "Applies to PNG and SVG exports across the demo.",
                    color = Muted,
                    fontSize = 12.sp,
                )
                Spacer(Modifier.height(14.dp))
                ExportChoiceRow(
                    title = "BACKGROUND",
                    options = ExportBackground.entries,
                    selected = settings.background,
                    label = { it.title },
                    onSelect = { onSettingsChange(settings.copy(background = it)) },
                )
                Spacer(Modifier.height(14.dp))
                ExportChoiceRow(
                    title = "RESOLUTION",
                    options = ExportScale.entries,
                    selected = settings.scale,
                    label = { it.title },
                    onSelect = { onSettingsChange(settings.copy(scale = it)) },
                )
                Spacer(Modifier.height(14.dp))
                ExportChoiceRow(
                    title = "MARGIN",
                    options = ExportMargin.entries,
                    selected = settings.margin,
                    label = { it.title },
                    onSelect = { onSettingsChange(settings.copy(margin = it)) },
                )
                Spacer(Modifier.height(14.dp))
                Text(
                    text = "PNG and SVG use the same pixel viewport, ink and background. Transparent drops the background fill.",
                    color = Muted,
                    fontSize = 12.sp,
                    lineHeight = 18.sp,
                )
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text(
                    text = "Done",
                    color = Accent,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        },
    )
}

@Composable
private fun <T> ExportChoiceRow(
    title: String,
    options: List<T>,
    selected: T,
    label: (T) -> String,
    onSelect: (T) -> Unit,
) {
    Text(
        text = title,
        color = Accent,
        fontSize = 10.sp,
        fontWeight = FontWeight.Bold,
        letterSpacing = 1.4.sp,
    )
    Spacer(Modifier.height(8.dp))
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        options.forEach { option ->
            val active = option == selected
            Surface(
                shape = RectangleShape,
                color = if (active) Accent else Card,
                border = BorderStroke(1.dp, if (active) Accent else Border),
                modifier = Modifier
                    .weight(1f)
                    .selectable(
                        selected = active,
                        role = Role.RadioButton,
                        onClick = { onSelect(option) },
                    ),
            ) {
                Box(
                    modifier = Modifier.padding(horizontal = 6.dp, vertical = 10.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = label(option),
                        color = if (active) Color.White else Ink,
                        fontSize = 12.sp,
                        fontWeight = if (active) FontWeight.SemiBold else FontWeight.Normal,
                    )
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FormulaActionSheet(
    info: FormulaInfo,
    handler: FormulaActionHandler,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val engine = LocalMathwrightEngine.current
    val speech = remember(context, engine) { SpeechHelper(context, engine) }
    DisposableEffect(speech) {
        onDispose { speech.close() }
    }
    var status by remember { mutableStateOf<String?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var showSource by remember { mutableStateOf(false) }
    var showMore by remember { mutableStateOf(false) }
    var shareMenu by remember { mutableStateOf(false) }
    var showExportSettings by remember { mutableStateOf(false) }
    var speaking by remember { mutableStateOf(false) }
    var exportSettings by remember { mutableStateOf(ExportSettingsStore.load(context)) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = Card,
        shape = RectangleShape,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .imePadding()
                .padding(horizontal = 24.dp)
                .padding(bottom = 28.dp),
        ) {
            Text("Formula", style = MaterialTheme.typography.titleLarge, color = Ink)
            Spacer(Modifier.height(4.dp))
            Text(
                text = "Input format: ${formatTitle(info.format)}",
                color = Muted,
                fontSize = 12.sp,
            )
            Spacer(Modifier.height(12.dp))

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(Paper, RectangleShape)
                    .horizontalScroll(rememberScrollState())
                    .padding(16.dp),
                contentAlignment = Alignment.Center,
            ) {
                MathBlock(
                    source = info.source,
                    format = info.format,
                    display = info.display,
                    style = TextStyle(fontSize = 20.sp, color = Ink),
                    color = Ink,
                )
            }

            Spacer(Modifier.height(14.dp))
            FormulaActionButton("Copy TeX", primary = true, iconRes = R.drawable.ic_copy) {
                runCatching { handler.copyText(info, FormulaTextFormat.TEX) }
                    .onSuccess {
                        error = null
                        status = "Copied: TeX"
                    }
                    .onFailure { error = it.message ?: "Could not copy TeX" }
            }
            FormulaActionButton(
                label = if (speaking) "Stop speaking" else "Speak formula",
                iconRes = R.drawable.ic_speak,
            ) {
                if (speaking) {
                    speech.stop()
                    speaking = false
                    status = "Speech stopped"
                } else {
                    runCatching {
                        speech.speak(
                            info.source,
                            handler.request(info),
                            object : SpeechHelper.Listener {
                                override fun onStart() {
                                    speaking = true
                                    status = "Speaking formula"
                                }

                                override fun onDone() {
                                    speaking = false
                                    status = "Speech finished"
                                }

                                override fun onError(message: String) {
                                    speaking = false
                                    error = message
                                }
                            },
                        )
                    }.onSuccess {
                        error = null
                        speaking = true
                        status = "Preparing speech"
                    }.onFailure {
                        speaking = false
                        error = it.message ?: "Could not speak formula"
                    }
                }
            }
            FormulaActionButton("Copy as image", iconRes = R.drawable.ic_image) {
                runCatching { handler.copyImage(info, settings = exportSettings) }
                    .onSuccess {
                        error = null
                        status = "PNG image copied"
                    }
                    .onFailure { error = it.message ?: "Could not copy image" }
            }

            Box(Modifier.fillMaxWidth()) {
                FormulaActionButton("Share", iconRes = R.drawable.ic_share) { shareMenu = true }
                DropdownMenu(
                    expanded = shareMenu,
                    onDismissRequest = { shareMenu = false },
                ) {
                    DropdownMenuItem(
                        text = { Text("PNG image") },
                        onClick = {
                            shareMenu = false
                            runCatching {
                                handler.shareImage(info, svg = false, settings = exportSettings)
                            }
                                .onSuccess {
                                    error = null
                                    status = "Opened app chooser for PNG"
                                }
                                .onFailure { error = it.message ?: "Could not share PNG" }
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("SVG") },
                        onClick = {
                            shareMenu = false
                            runCatching {
                                handler.shareImage(info, svg = true, settings = exportSettings)
                            }
                                .onSuccess {
                                    error = null
                                    status = "Opened app chooser for SVG"
                                }
                                .onFailure { error = it.message ?: "Could not share SVG" }
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("TeX text") },
                        onClick = {
                            shareMenu = false
                            runCatching { handler.shareText(info, FormulaTextFormat.TEX) }
                                .onSuccess {
                                    error = null
                                    status = "Opened app chooser for TeX"
                                }
                                .onFailure { error = it.message ?: "Could not share TeX" }
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("UnicodeMath text") },
                        onClick = {
                            shareMenu = false
                            runCatching { handler.shareText(info, FormulaTextFormat.UNICODEMATH) }
                                .onSuccess {
                                    error = null
                                    status = "Opened app chooser for UnicodeMath"
                                }
                                .onFailure { error = it.message ?: "Could not share UnicodeMath" }
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("Export settings") },
                        onClick = {
                            shareMenu = false
                            showExportSettings = true
                        },
                    )
                }
            }

            FormulaActionButton(
                label = if (showMore) "Hide formats" else "More formats",
                iconRes = R.drawable.ic_more,
            ) {
                showMore = !showMore
            }
            if (showMore) {
                FormulaActionButton("Copy UnicodeMath", iconRes = R.drawable.ic_copy) {
                    runCatching { handler.copyText(info, FormulaTextFormat.UNICODEMATH) }
                        .onSuccess {
                            error = null
                            status = "Copied: UnicodeMath"
                        }
                        .onFailure { error = it.message ?: "Could not copy UnicodeMath" }
                }
                FormulaActionButton("Copy MathML", iconRes = R.drawable.ic_copy) {
                    runCatching { handler.copyText(info, FormulaTextFormat.MATHML) }
                        .onSuccess {
                            error = null
                            status = "Copied: MathML"
                        }
                        .onFailure { error = it.message ?: "Could not copy MathML" }
                }
            }

            FormulaActionButton(
                label = if (showSource) "Hide source" else "Show source",
                iconRes = R.drawable.ic_code,
            ) {
                showSource = !showSource
            }
            if (showSource) {
                BasicText(
                    text = info.source,
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(Paper, RectangleShape)
                        .padding(12.dp),
                    style = TextStyle(
                        fontFamily = FontFamily.Monospace,
                        fontSize = 13.sp,
                        color = Ink,
                    ),
                )
            }

            status?.let {
                Spacer(Modifier.height(10.dp))
                Text(it, color = Accent, fontSize = 13.sp)
            }
            error?.let {
                Spacer(Modifier.height(10.dp))
                Text(it, color = ErrorRed, fontSize = 13.sp)
            }
        }
    }

    if (showExportSettings) {
        ExportSettingsDialog(
            settings = exportSettings,
            onSettingsChange = { updated ->
                exportSettings = updated
                ExportSettingsStore.save(context, updated)
            },
            onDismiss = { showExportSettings = false },
        )
    }
}
