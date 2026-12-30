package org.mathwright.demo

import android.content.Context
import android.graphics.RectF
import android.view.ViewGroup
import android.widget.FrameLayout
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.compose.FormulaInfo
import org.mathwright.android.compose.FormulaTextFormat
import org.mathwright.android.compose.LocalMathwrightEngine
import org.mathwright.android.compose.MathEditor
import org.mathwright.android.compose.MathText
import org.mathwright.android.compose.MathTextPart

private data class PlaygroundExample(val title: String, val source: String)

private data class PlaygroundFormula(val id: Int, val source: String, val format: InputFormat)

private val PLAYGROUND_FORMATS = listOf(
    InputFormat.TEX,
    InputFormat.AUTO,
    InputFormat.UNICODEMATH,
    InputFormat.TYPST_MATH,
    InputFormat.ASCIIMATH,
)

private val PLAYGROUND_CONCEPTS = listOf(
    "Fraction and root",
    "Integral",
    "Series sum",
    "Matrix",
    "Euler identity",
)

private val PLAYGROUND_SOURCES = mapOf(
    InputFormat.TEX to listOf(
        "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
        "\\int_0^1 x^2\\,dx = \\frac{1}{3}",
        "\\sum_{k=1}^{n} k = \\frac{n(n+1)}{2}",
        "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}",
        "e^{i\\pi} + 1 = 0",
    ),
    InputFormat.UNICODEMATH to listOf(
        "(a+b)/c = √(x² + y²)",
        "int_0^1 x² dx = 1/3",
        "∑_(k=1)^n k = (n(n+1))/2",
        "■(a&b@c&d)",
        "e^(iπ) + 1 = 0",
    ),
    InputFormat.TYPST_MATH to listOf(
        "frac(a + b, c) = sqrt(x^2 + y^2)",
        "integral_0^1 x^2 d x = 1/3",
        "sum_(k=1)^n k = (n(n+1))/2",
        "mat(a, b; c, d)",
        "e^(i pi) + 1 = 0",
    ),
    InputFormat.ASCIIMATH to listOf(
        "(a+b)/c = sqrt(x^2 + y^2)",
        "int_0^1 x^2 dx = 1/3",
        "sum_(k=1)^n k = (n(n+1))/2",
        "[[a,b],[c,d]]",
        "e^(i pi) + 1 = 0",
    ),
)

private fun playgroundExampleFormat(format: InputFormat): InputFormat =
    if (format == InputFormat.AUTO) InputFormat.TEX else format

private fun playgroundExamples(format: InputFormat): List<PlaygroundExample> {
    val sources = PLAYGROUND_SOURCES[playgroundExampleFormat(format)] ?: PLAYGROUND_SOURCES.getValue(InputFormat.TEX)
    return PLAYGROUND_CONCEPTS.zip(sources) { title, source -> PlaygroundExample(title, source) }
}

class PlaygroundPageView(context: Context, private val engine: MathwrightEngine) : FrameLayout(context) {
    private var focusSignal by mutableStateOf(0)
    private var requestCounter = 0
    private var pendingFormula by mutableStateOf<PlaygroundFormula?>(null)
    private val formatRowBounds = RectF()

    init {
        val compose = ComposeView(context)
        compose.setContent {
            CompositionLocalProvider(LocalMathwrightEngine provides engine) {
                MathwrightDemoTheme {
                    PlaygroundScreen(
                        engine = engine,
                        focusSignal = focusSignal,
                        pendingFormula = pendingFormula,
                        onFormatRowBounds = { left, top, right, bottom ->
                            formatRowBounds.set(left, top, right, bottom)
                        },
                    )
                }
            }
        }
        addView(
            compose,
            LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT),
        )
    }

    /** Drops editor focus when the page becomes visible or the tab is left. */
    fun clearEditorFocus() {
        focusSignal += 1
    }

    /** Returns whether a page-local touch point starts on the horizontally scrollable format row. */
    fun isInFormatRow(x: Float, y: Float): Boolean = formatRowBounds.contains(x, y)

    /** Loads one formula into the editor and preview. */
    fun openFormula(source: String, format: InputFormat = InputFormat.TEX) {
        requestCounter += 1
        pendingFormula = PlaygroundFormula(requestCounter, source, format)
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun PlaygroundScreen(
    engine: MathwrightEngine,
    focusSignal: Int,
    pendingFormula: PlaygroundFormula?,
    onFormatRowBounds: (Float, Float, Float, Float) -> Unit,
) {
    val context = LocalContext.current
    val focusManager = LocalFocusManager.current
    val handler = remember(engine, context) { FormulaActionHandler(context, engine) }
    val initial = playgroundExamples(InputFormat.TEX).first().source
    var source by remember { mutableStateOf(initial) }
    var previewSource by remember { mutableStateOf(initial) }
    var format by remember { mutableStateOf(InputFormat.TEX) }
    var exampleIndex by remember { mutableStateOf(0) }
    var exampleFormat by remember { mutableStateOf(InputFormat.TEX) }
    var examplePristine by remember { mutableStateOf(true) }
    var display by remember { mutableStateOf(true) }
    var alignment by remember { mutableStateOf(FormulaAlignment.CENTER) }
    var selectedInfo by remember { mutableStateOf<FormulaInfo?>(null) }
    var formatMenu by remember { mutableStateOf(false) }
    var showExamples by remember { mutableStateOf(false) }
    var showShare by remember { mutableStateOf(false) }
    var status by remember { mutableStateOf<String?>(null) }
    var exportSettings by remember { mutableStateOf(ExportSettingsStore.load(context)) }
    var showExportSettings by remember { mutableStateOf(false) }

    val examples = remember(format) { playgroundExamples(format) }
    val renderFormat = remember(previewSource, format, handler) {
        if (format == InputFormat.AUTO) {
            handler.resolveFormat(previewSource) ?: InputFormat.AUTO
        } else {
            format
        }
    }

    LaunchedEffect(source) {
        if (source != previewSource) {
            delay(100)
            previewSource = source
        }
    }

    LaunchedEffect(focusSignal) {
        if (focusSignal > 0) {
            focusManager.clearFocus(force = true)
        }
    }

    LaunchedEffect(pendingFormula) {
        val request = pendingFormula ?: return@LaunchedEffect
        source = request.source
        previewSource = request.source
        format = request.format
        exampleIndex = -1
        exampleFormat = request.format
        examplePristine = false
        display = true
        status = null
    }

    LaunchedEffect(status) {
        if (status != null) {
            delay(1800)
            status = null
        }
    }

    Column(modifier = Modifier.fillMaxSize().background(Paper)) {
        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp)
                .padding(top = 20.dp, bottom = 24.dp),
        ) {
            Text(
                text = "PLAYGROUND",
                color = Accent,
                fontSize = 12.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 2.sp,
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = "Formula workbench",
                color = Ink,
                fontSize = 27.sp,
                fontWeight = FontWeight.Bold,
                lineHeight = 32.sp,
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = "An offline workbench: type once, inspect display and inline math, then export.",
                color = Muted,
                fontSize = 14.sp,
                lineHeight = 20.sp,
            )
            Spacer(Modifier.height(18.dp))

            WorkbenchSection("01", "PREVIEW")
            Spacer(Modifier.height(8.dp))
            FormulaPreviewCard(
                source = previewSource,
                format = renderFormat,
                display = display,
                onDisplayChange = { display = it },
                alignment = alignment,
                onAlignmentChange = { alignment = it },
                fontSize = 28.sp,
                onLongClick = { selectedInfo = it },
            )
            Spacer(Modifier.height(20.dp))

            WorkbenchSection("02", "SOURCE")
            Spacer(Modifier.height(8.dp))
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(Card, RectangleShape)
                    .border(1.dp, Border, RectangleShape)
                    .padding(14.dp),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .onGloballyPositioned { coordinates ->
                            val position = coordinates.positionInRoot()
                            onFormatRowBounds(
                                position.x,
                                position.y,
                                position.x + coordinates.size.width,
                                position.y + coordinates.size.height,
                            )
                        }
                        .horizontalScroll(rememberScrollState()),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Box {
                        TextButton(onClick = { formatMenu = true }) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text(
                                    text = if (format == InputFormat.AUTO && renderFormat != InputFormat.AUTO) {
                                        "${formatTitle(format)} → ${formatTitle(renderFormat)}"
                                    } else {
                                        formatTitle(format)
                                    },
                                    color = Accent,
                                )
                                Icon(
                                    painter = painterResource(R.drawable.ic_chevron_down),
                                    contentDescription = null,
                                    modifier = Modifier.size(16.dp),
                                    tint = Accent,
                                )
                            }
                        }
                        DropdownMenu(
                            expanded = formatMenu,
                            onDismissRequest = { formatMenu = false },
                        ) {
                            PLAYGROUND_FORMATS.forEach { item ->
                                DropdownMenuItem(
                                    text = { Text(formatTitle(item)) },
                                    onClick = {
                                        formatMenu = false
                                        status = null
                                        if (item == format) {
                                            return@DropdownMenuItem
                                        }
                                        format = item
                                        if (item != InputFormat.AUTO && examplePristine) {
                                            val target = playgroundExamples(item).getOrNull(exampleIndex)
                                            if (target != null) {
                                                source = target.source
                                                previewSource = target.source
                                                exampleFormat = item
                                            }
                                        }
                                    },
                                )
                            }
                        }
                    }
                    TextButton(onClick = { showExamples = true }) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Icon(
                                painter = painterResource(R.drawable.ic_list),
                                contentDescription = null,
                                modifier = Modifier.size(16.dp),
                                tint = Accent,
                            )
                            Spacer(Modifier.width(6.dp))
                            Text("Examples", color = Accent)
                        }
                    }
                }
                Spacer(Modifier.height(6.dp))
                MathEditor(
                    source = source,
                    onSourceChange = { updated ->
                        if (updated != source) {
                            source = updated
                            val expected = playgroundExamples(exampleFormat)
                                .getOrNull(exampleIndex)
                                ?.source
                            examplePristine = expected != null && updated == expected
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                    format = renderFormat,
                    display = display,
                    engine = engine,
                    textStyle = TextStyle(fontSize = 15.sp, color = Ink),
                    color = Ink,
                    showPreview = false,
                    emptyTrailing = {
                        PasteButton {
                            handler.readClipboardText()?.let { pasted ->
                                source = pasted
                                previewSource = pasted
                                val expected = playgroundExamples(exampleFormat)
                                    .getOrNull(exampleIndex)
                                    ?.source
                                examplePristine = expected != null && pasted == expected
                            }
                        }
                    },
                )
                Spacer(Modifier.height(14.dp))
                Text(
                    text = "LIVE INLINE",
                    color = Muted,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = 1.4.sp,
                )
                Spacer(Modifier.height(8.dp))
                if (previewSource.isBlank()) {
                    Text(
                        text = "Inline preview appears here.",
                        color = Muted,
                        fontSize = 14.sp,
                    )
                } else {
                    MathText(
                        parts = listOf(
                            MathTextPart.Text("Inline math "),
                            MathTextPart.Formula(previewSource, format = renderFormat),
                            MathTextPart.Text(" shares the text baseline and follows the source."),
                        ),
                        modifier = Modifier.fillMaxWidth(),
                        style = TextStyle(fontSize = 17.sp, color = Ink, lineHeight = 25.sp),
                        color = Ink,
                        engine = engine,
                        onFormulaLongClick = { selectedInfo = it },
                    )
                }
            }
            Spacer(Modifier.height(16.dp))
            Text(
                text = "Long-press any formula to open its action sheet.",
                color = Muted,
                fontSize = 12.sp,
                lineHeight = 18.sp,
            )
        }

        Surface(
            color = Card,
            modifier = Modifier.fillMaxWidth().imePadding(),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 10.dp),
            ) {
                status?.let {
                    Text(
                        text = it,
                        color = Accent,
                        fontSize = 12.sp,
                        modifier = Modifier.padding(bottom = 4.dp),
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Button(
                        onClick = { showShare = true },
                        shape = RectangleShape,
                        enabled = source.isNotBlank(),
                        modifier = Modifier.weight(1f),
                    ) {
                        Icon(
                            painter = painterResource(R.drawable.ic_share),
                            contentDescription = null,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(Modifier.width(6.dp))
                        Text("Share")
                    }
                    Surface(
                        shape = RectangleShape,
                        color = Card,
                        border = BorderStroke(1.dp, Border),
                        modifier = Modifier
                            .size(48.dp)
                            .clickable(role = Role.Button) { showExportSettings = true },
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                painter = painterResource(R.drawable.ic_settings),
                                contentDescription = "Export settings",
                                modifier = Modifier.size(20.dp),
                                tint = Ink,
                            )
                        }
                    }
                    OutlinedButton(
                        onClick = {
                            runCatching {
                                handler.copyText(
                                    FormulaInfo(source, renderFormat, display),
                                    FormulaTextFormat.TEX,
                                )
                            }.onSuccess {
                                status = "Copied: TeX"
                            }.onFailure {
                                status = it.message ?: "Copy failed"
                            }
                        },
                        enabled = source.isNotBlank(),
                        modifier = Modifier.weight(1f),
                        shape = RectangleShape,
                    ) {
                        Icon(
                            painter = painterResource(R.drawable.ic_copy),
                            contentDescription = null,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(Modifier.width(6.dp))
                        Text("Copy TeX")
                    }
                }
            }
        }
    }

    if (showExamples) {
        ModalBottomSheet(
            onDismissRequest = { showExamples = false },
            containerColor = Card,
            shape = RectangleShape,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .padding(horizontal = 24.dp)
                    .padding(bottom = 28.dp),
            ) {
                Text(
                    text = "Examples · ${formatTitle(format)}",
                    style = MaterialTheme.typography.titleLarge,
                    color = Ink,
                )
                Spacer(Modifier.height(8.dp))
                examples.forEachIndexed { index, example ->
                    FormulaActionButton(
                        label = example.title,
                        primary = index == exampleIndex && examplePristine,
                        iconRes = R.drawable.ic_code,
                    ) {
                        source = example.source
                        previewSource = example.source
                        exampleIndex = index
                        exampleFormat = playgroundExampleFormat(format)
                        examplePristine = true
                        showExamples = false
                    }
                }
            }
        }
    }

    if (showShare) {
        ModalBottomSheet(
            onDismissRequest = { showShare = false },
            containerColor = Card,
            shape = RectangleShape,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .padding(horizontal = 24.dp)
                    .padding(bottom = 28.dp),
            ) {
                Text("Share & export", style = MaterialTheme.typography.titleLarge, color = Ink)
                Spacer(Modifier.height(4.dp))
                Text(
                    text = "Current look: ${exportSettings.background.title} background, "
                        + "${exportSettings.scale.title.lowercase()} resolution.",
                    color = Muted,
                    fontSize = 12.sp,
                )
                Spacer(Modifier.height(8.dp))
                Text("Image", color = Muted, fontSize = 12.sp)
                FormulaActionButton(
                    label = "PNG image",
                    primary = true,
                    iconRes = R.drawable.ic_image,
                ) {
                    runCatching {
                        handler.shareImage(
                            FormulaInfo(source, renderFormat, display),
                            svg = false,
                            settings = exportSettings,
                        )
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for PNG"
                    }.onFailure {
                        status = it.message ?: "Could not share PNG"
                    }
                }
                FormulaActionButton("SVG", iconRes = R.drawable.ic_image) {
                    runCatching {
                        handler.shareImage(
                            FormulaInfo(source, renderFormat, display),
                            svg = true,
                            settings = exportSettings,
                        )
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for SVG"
                    }.onFailure {
                        status = it.message ?: "Could not share SVG"
                    }
                }
                Spacer(Modifier.height(4.dp))
                Text("Text", color = Muted, fontSize = 12.sp)
                FormulaActionButton("TeX", iconRes = R.drawable.ic_code) {
                    runCatching {
                        handler.shareText(FormulaInfo(source, renderFormat, display), FormulaTextFormat.TEX)
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for TeX"
                    }.onFailure {
                        status = it.message ?: "Could not share TeX"
                    }
                }
                FormulaActionButton("UnicodeMath", iconRes = R.drawable.ic_code) {
                    runCatching {
                        handler.shareText(
                            FormulaInfo(source, renderFormat, display),
                            FormulaTextFormat.UNICODEMATH,
                        )
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for UnicodeMath"
                    }.onFailure {
                        status = it.message ?: "Could not share UnicodeMath"
                    }
                }
                FormulaActionButton("MathML for web", iconRes = R.drawable.ic_code) {
                    runCatching {
                        handler.shareText(FormulaInfo(source, renderFormat, display), FormulaTextFormat.MATHML)
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for MathML"
                    }.onFailure {
                        status = it.message ?: "Could not share MathML"
                    }
                }
                Spacer(Modifier.height(4.dp))
                FormulaActionButton("Export settings", iconRes = R.drawable.ic_settings) {
                    showShare = false
                    showExportSettings = true
                }
            }
        }
    }

    if (showExportSettings) {
        ExportSettingsSheet(
            settings = exportSettings,
            onSettingsChange = { updated ->
                exportSettings = updated
                ExportSettingsStore.save(context, updated)
            },
            onDismiss = { showExportSettings = false },
        )
    }

    selectedInfo?.let { info ->
        FormulaActionSheet(
            info = info,
            handler = handler,
            onDismiss = { selectedInfo = null },
        )
    }
}

@Composable
private fun WorkbenchSection(index: String, title: String) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = index,
            color = Accent,
            fontSize = 11.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = 1.2.sp,
        )
        Spacer(Modifier.width(10.dp))
        Text(
            text = title,
            color = Ink,
            fontSize = 11.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = 1.4.sp,
        )
        Spacer(Modifier.width(10.dp))
        Box(
            modifier = Modifier
                .weight(1f)
                .height(1.dp)
                .background(Border),
        )
    }
}
