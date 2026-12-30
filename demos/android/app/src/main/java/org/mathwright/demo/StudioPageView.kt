package org.mathwright.demo

import android.content.Context
import android.view.ViewGroup
import android.widget.FrameLayout
import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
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

private data class StudioExample(val title: String, val source: String)

private val STUDIO_EXAMPLES = listOf(
    StudioExample("Fraction and root", "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}"),
    StudioExample("Gaussian integral", "\\int_0^\\infty e^{-x^2} dx = \\frac{\\sqrt{\\pi}}{2}"),
    StudioExample("Series sum", "\\sum_{k=1}^{n} k = \\frac{n(n+1)}{2}"),
    StudioExample("Matrix", "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}"),
    StudioExample("Euler identity", "e^{i\\pi} + 1 = 0"),
)

class StudioPageView(context: Context, private val engine: MathwrightEngine) : FrameLayout(context) {
    init {
        val compose = ComposeView(context)
        compose.setContent {
            CompositionLocalProvider(LocalMathwrightEngine provides engine) {
                MathwrightDemoTheme {
                    StudioScreen(engine)
                }
            }
        }
        addView(
            compose,
            LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT),
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun StudioScreen(engine: MathwrightEngine) {
    val context = LocalContext.current
    val handler = remember(engine, context) { FormulaActionHandler(context, engine) }
    var source by remember { mutableStateOf(STUDIO_EXAMPLES.first().source) }
    var previewSource by remember { mutableStateOf(STUDIO_EXAMPLES.first().source) }
    var format by remember { mutableStateOf(InputFormat.TEX) }
    var display by remember { mutableStateOf(true) }
    var alignment by remember { mutableStateOf(FormulaAlignment.CENTER) }
    var selectedInfo by remember { mutableStateOf<FormulaInfo?>(null) }
    var formatMenu by remember { mutableStateOf(false) }
    var showExamples by remember { mutableStateOf(false) }
    var showShare by remember { mutableStateOf(false) }
    var status by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(source) {
        if (source != previewSource) {
            delay(100)
            previewSource = source
        }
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
                text = "STUDIO",
                color = Accent,
                fontSize = 12.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 2.sp,
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = "Phone playground",
                color = Ink,
                fontSize = 27.sp,
                fontWeight = FontWeight.Bold,
                lineHeight = 32.sp,
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = "Type a formula, inspect the vector preview and share the result or copy TeX.",
                color = Muted,
                fontSize = 14.sp,
                lineHeight = 20.sp,
            )
            Spacer(Modifier.height(14.dp))

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(Card, RectangleShape)
                    .border(1.dp, Border, RectangleShape)
                    .padding(14.dp),
            ) {
                Text(
                    text = "INLINE MATHTEXT",
                    color = Muted,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = 1.4.sp,
                )
                Spacer(Modifier.height(8.dp))
                MathText(
                    parts = listOf(
                        MathTextPart.Text("The identity "),
                        MathTextPart.Formula("e^{i\\pi} + 1 = 0"),
                        MathTextPart.Text(" lives on the text baseline. Long-press it to open actions."),
                    ),
                    modifier = Modifier.fillMaxWidth(),
                    style = TextStyle(fontSize = 17.sp, color = Ink, lineHeight = 25.sp),
                    color = Ink,
                    engine = engine,
                    onFormulaLongClick = { selectedInfo = it },
                )
            }
            Spacer(Modifier.height(14.dp))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                Box {
                    TextButton(onClick = { formatMenu = true }) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(formatTitle(format), color = Accent)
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
                        InputFormat.entries.filter { it != InputFormat.AUTO }.forEach { item ->
                            DropdownMenuItem(
                                text = { Text(formatTitle(item)) },
                                onClick = {
                                    format = item
                                    formatMenu = false
                                    status = null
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

            Spacer(Modifier.height(4.dp))
            FormulaPreviewCard(
                source = previewSource,
                format = format,
                display = display,
                onDisplayChange = { display = it },
                alignment = alignment,
                onAlignmentChange = { alignment = it },
                fontSize = 28.sp,
                onLongClick = { selectedInfo = it },
            )
            Spacer(Modifier.height(10.dp))
            MathEditor(
                source = source,
                onSourceChange = { source = it },
                modifier = Modifier.fillMaxWidth(),
                format = format,
                display = display,
                engine = engine,
                textStyle = TextStyle(fontSize = 15.sp, color = Ink),
                color = Ink,
                showPreview = false,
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
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Button(
                        onClick = { showShare = true },
                        shape = RectangleShape,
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
                    OutlinedButton(
                        onClick = {
                            runCatching {
                                handler.copyText(
                                    FormulaInfo(source, format, display),
                                    FormulaTextFormat.TEX,
                                )
                            }.onSuccess {
                                status = "Copied: TeX"
                            }.onFailure {
                                status = it.message ?: "Copy failed"
                            }
                        },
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
                Text("Examples", style = MaterialTheme.typography.titleLarge, color = Ink)
                Spacer(Modifier.height(8.dp))
                STUDIO_EXAMPLES.forEach { example ->
                    FormulaActionButton(example.title) {
                        source = example.source
                        previewSource = example.source
                        format = InputFormat.TEX
                        display = true
                        alignment = FormulaAlignment.CENTER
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
                Text("Share formula", style = MaterialTheme.typography.titleLarge, color = Ink)
                Spacer(Modifier.height(8.dp))
                Text("Image", color = Muted, fontSize = 12.sp)
                FormulaActionButton("PNG image", primary = true) {
                    runCatching {
                        handler.shareImage(FormulaInfo(source, format, display), svg = false)
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for PNG"
                    }.onFailure {
                        status = it.message ?: "Could not share PNG"
                    }
                }
                FormulaActionButton("SVG") {
                    runCatching {
                        handler.shareImage(FormulaInfo(source, format, display), svg = true)
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for SVG"
                    }.onFailure {
                        status = it.message ?: "Could not share SVG"
                    }
                }
                Spacer(Modifier.height(4.dp))
                Text("Text", color = Muted, fontSize = 12.sp)
                FormulaActionButton("TeX") {
                    runCatching {
                        handler.shareText(FormulaInfo(source, format, display), FormulaTextFormat.TEX)
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for TeX"
                    }.onFailure {
                        status = it.message ?: "Could not share TeX"
                    }
                }
                FormulaActionButton("UnicodeMath") {
                    runCatching {
                        handler.shareText(
                            FormulaInfo(source, format, display),
                            FormulaTextFormat.UNICODEMATH,
                        )
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for UnicodeMath"
                    }.onFailure {
                        status = it.message ?: "Could not share UnicodeMath"
                    }
                }
                FormulaActionButton("MathML for web") {
                    runCatching {
                        handler.shareText(FormulaInfo(source, format, display), FormulaTextFormat.MATHML)
                    }.onSuccess {
                        showShare = false
                        status = "Opened app chooser for MathML"
                    }.onFailure {
                        status = it.message ?: "Could not share MathML"
                    }
                }
            }
        }
    }

    selectedInfo?.let { info ->
        FormulaActionSheet(
            info = info,
            handler = handler,
            onDismiss = { selectedInfo = null },
        )
    }
}
