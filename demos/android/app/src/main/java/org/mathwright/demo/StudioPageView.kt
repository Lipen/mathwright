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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.platform.LocalContext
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
    StudioExample("Дробь и корень", "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}"),
    StudioExample("Гауссов интеграл", "\\int_0^\\infty e^{-x^2} dx = \\frac{\\sqrt{\\pi}}{2}"),
    StudioExample("Сумма ряда", "\\sum_{k=1}^{n} k = \\frac{n(n+1)}{2}"),
    StudioExample("Матрица", "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}"),
    StudioExample("Тождество Эйлера", "e^{i\\pi} + 1 = 0"),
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
    var format by remember { mutableStateOf(InputFormat.TEX) }
    var display by remember { mutableStateOf(true) }
    var selectedInfo by remember { mutableStateOf<FormulaInfo?>(null) }
    var formatMenu by remember { mutableStateOf(false) }
    var showExamples by remember { mutableStateOf(false) }
    var showShare by remember { mutableStateOf(false) }
    var status by remember { mutableStateOf<String?>(null) }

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
                text = "Телефонный плейграунд",
                color = Ink,
                fontSize = 27.sp,
                fontWeight = FontWeight.Bold,
                lineHeight = 32.sp,
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = "Набери формулу, увидь векторное превью и поделись результатом в мессенджер или скопируй TeX.",
                color = Muted,
                fontSize = 14.sp,
                lineHeight = 20.sp,
            )
            Spacer(Modifier.height(14.dp))

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(Card, RoundedCornerShape(16.dp))
                    .border(1.dp, Border, RoundedCornerShape(16.dp))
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
                        MathTextPart.Text("Формула "),
                        MathTextPart.Formula("e^{i\\pi} + 1 = 0"),
                        MathTextPart.Text(" живёт в строке на общей baseline. Долгое нажатие на неё открывает действия."),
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
                        Text("${formatTitle(format)} ▾", color = Accent)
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
                    Text("Примеры", color = Accent)
                }
                TextButton(onClick = { display = !display }) {
                    Text(if (display) "Display" else "Inline", color = Muted)
                }
            }

            Spacer(Modifier.height(4.dp))
            MathEditor(
                source = source,
                onSourceChange = { source = it },
                modifier = Modifier.fillMaxWidth(),
                format = format,
                display = display,
                engine = engine,
                textStyle = TextStyle(fontSize = 18.sp, color = Ink),
                color = Ink,
                onLongClick = { selectedInfo = it },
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
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Поделиться")
                    }
                    OutlinedButton(
                        onClick = {
                            runCatching {
                                handler.copyText(
                                    FormulaInfo(source, format, display),
                                    FormulaTextFormat.TEX,
                                )
                            }.onSuccess {
                                status = "Скопировано: TeX"
                            }.onFailure {
                                status = it.message ?: "Ошибка копирования"
                            }
                        },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Копировать TeX")
                    }
                }
            }
        }
    }

    if (showExamples) {
        ModalBottomSheet(
            onDismissRequest = { showExamples = false },
            containerColor = Card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .padding(horizontal = 24.dp)
                    .padding(bottom = 28.dp),
            ) {
                Text("Примеры", style = MaterialTheme.typography.titleLarge, color = Ink)
                Spacer(Modifier.height(8.dp))
                STUDIO_EXAMPLES.forEach { example ->
                    FormulaActionButton(example.title) {
                        source = example.source
                        format = InputFormat.TEX
                        display = true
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
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .padding(horizontal = 24.dp)
                    .padding(bottom = 28.dp),
            ) {
                Text("Поделиться формулой", style = MaterialTheme.typography.titleLarge, color = Ink)
                Spacer(Modifier.height(8.dp))
                Text("Картинка", color = Muted, fontSize = 12.sp)
                FormulaActionButton("PNG картинкой", primary = true) {
                    runCatching {
                        handler.shareImage(FormulaInfo(source, format, display), svg = false)
                    }.onSuccess {
                        showShare = false
                        status = "Открыт выбор приложения для PNG"
                    }.onFailure {
                        status = it.message ?: "Не удалось поделиться PNG"
                    }
                }
                FormulaActionButton("SVG") {
                    runCatching {
                        handler.shareImage(FormulaInfo(source, format, display), svg = true)
                    }.onSuccess {
                        showShare = false
                        status = "Открыт выбор приложения для SVG"
                    }.onFailure {
                        status = it.message ?: "Не удалось поделиться SVG"
                    }
                }
                Spacer(Modifier.height(4.dp))
                Text("Текст", color = Muted, fontSize = 12.sp)
                FormulaActionButton("TeX") {
                    runCatching {
                        handler.shareText(FormulaInfo(source, format, display), FormulaTextFormat.TEX)
                    }.onSuccess {
                        showShare = false
                        status = "Открыт выбор приложения для TeX"
                    }.onFailure {
                        status = it.message ?: "Не удалось поделиться TeX"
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
                        status = "Открыт выбор приложения для UnicodeMath"
                    }.onFailure {
                        status = it.message ?: "Не удалось поделиться UnicodeMath"
                    }
                }
                FormulaActionButton("MathML для веба") {
                    runCatching {
                        handler.shareText(FormulaInfo(source, format, display), FormulaTextFormat.MATHML)
                    }.onSuccess {
                        showShare = false
                        status = "Открыт выбор приложения для MathML"
                    }.onFailure {
                        status = it.message ?: "Не удалось поделиться MathML"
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
