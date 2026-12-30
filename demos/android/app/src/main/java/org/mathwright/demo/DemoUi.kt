package org.mathwright.demo

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.mathwright.android.InputFormat
import org.mathwright.android.compose.FormulaInfo
import org.mathwright.android.compose.FormulaTextFormat
import org.mathwright.android.compose.MathBlock

internal val Paper = Color(0xFFF6F1E7)
internal val Card = Color(0xFFFFFFFF)
internal val Border = Color(0xFFE3DACA)
internal val Ink = Color(0xFF11100D)
internal val Muted = Color(0xFF6B6458)
internal val Accent = Color(0xFF2563EB)
internal val AccentSoft = Color(0xFFE9F0FE)
internal val ErrorRed = Color(0xFFB42318)

internal fun formatTitle(format: InputFormat): String = when (format) {
    InputFormat.TEX -> "TeX"
    InputFormat.UNICODEMATH -> "UnicodeMath"
    InputFormat.TYPST_MATH -> "Typst math"
    InputFormat.MATHML -> "MathML"
    InputFormat.OMML -> "OMML"
    InputFormat.ASCIIMATH -> "AsciiMath"
    InputFormat.AST_JSON -> "AST JSON"
    InputFormat.AUTO -> "Авто"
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
    onClick: () -> Unit,
) {
    Surface(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        shape = RoundedCornerShape(12.dp),
        color = if (primary) Accent else Color.Transparent,
        border = if (primary) null else BorderStroke(1.dp, Border),
    ) {
        Text(
            text = label,
            modifier = Modifier.padding(horizontal = 16.dp, vertical = 13.dp),
            color = if (primary) Color.White else Ink,
            fontWeight = if (primary) FontWeight.SemiBold else FontWeight.Normal,
            fontSize = 15.sp,
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FormulaActionSheet(
    info: FormulaInfo,
    handler: FormulaActionHandler,
    onDismiss: () -> Unit,
) {
    var status by remember { mutableStateOf<String?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var showSource by remember { mutableStateOf(false) }
    var showMore by remember { mutableStateOf(false) }
    var shareMenu by remember { mutableStateOf(false) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = Card,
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
            Text("Формула", style = MaterialTheme.typography.titleLarge, color = Ink)
            Spacer(Modifier.height(4.dp))
            Text(
                text = "Входной формат: ${formatTitle(info.format)}",
                color = Muted,
                fontSize = 12.sp,
            )
            Spacer(Modifier.height(12.dp))

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(Paper, RoundedCornerShape(16.dp))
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
            FormulaActionButton("Копировать TeX", primary = true) {
                runCatching { handler.copyText(info, FormulaTextFormat.TEX) }
                    .onSuccess {
                        error = null
                        status = "Скопировано: TeX"
                    }
                    .onFailure { error = it.message ?: "Не удалось скопировать TeX" }
            }
            FormulaActionButton("Копировать картинкой") {
                runCatching { handler.copyImage(info) }
                    .onSuccess {
                        error = null
                        status = "Картинка PNG скопирована"
                    }
                    .onFailure { error = it.message ?: "Не удалось скопировать картинку" }
            }

            Box(Modifier.fillMaxWidth()) {
                FormulaActionButton("Поделиться") { shareMenu = true }
                DropdownMenu(
                    expanded = shareMenu,
                    onDismissRequest = { shareMenu = false },
                ) {
                    DropdownMenuItem(
                        text = { Text("PNG картинкой") },
                        onClick = {
                            shareMenu = false
                            runCatching { handler.shareImage(info, svg = false) }
                                .onSuccess {
                                    error = null
                                    status = "Открыт выбор приложения для PNG"
                                }
                                .onFailure { error = it.message ?: "Не удалось поделиться PNG" }
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("SVG") },
                        onClick = {
                            shareMenu = false
                            runCatching { handler.shareImage(info, svg = true) }
                                .onSuccess {
                                    error = null
                                    status = "Открыт выбор приложения для SVG"
                                }
                                .onFailure { error = it.message ?: "Не удалось поделиться SVG" }
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("Текст TeX") },
                        onClick = {
                            shareMenu = false
                            runCatching { handler.shareText(info, FormulaTextFormat.TEX) }
                                .onSuccess {
                                    error = null
                                    status = "Открыт выбор приложения для TeX"
                                }
                                .onFailure { error = it.message ?: "Не удалось поделиться TeX" }
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("Текст UnicodeMath") },
                        onClick = {
                            shareMenu = false
                            runCatching { handler.shareText(info, FormulaTextFormat.UNICODEMATH) }
                                .onSuccess {
                                    error = null
                                    status = "Открыт выбор приложения для UnicodeMath"
                                }
                                .onFailure { error = it.message ?: "Не удалось поделиться UnicodeMath" }
                        },
                    )
                }
            }

            FormulaActionButton(if (showMore) "Скрыть форматы" else "Ещё форматы") {
                showMore = !showMore
            }
            if (showMore) {
                FormulaActionButton("Копировать UnicodeMath") {
                    runCatching { handler.copyText(info, FormulaTextFormat.UNICODEMATH) }
                        .onSuccess {
                            error = null
                            status = "Скопировано: UnicodeMath"
                        }
                        .onFailure { error = it.message ?: "Не удалось скопировать UnicodeMath" }
                }
                FormulaActionButton("Копировать MathML") {
                    runCatching { handler.copyText(info, FormulaTextFormat.MATHML) }
                        .onSuccess {
                            error = null
                            status = "Скопировано: MathML"
                        }
                        .onFailure { error = it.message ?: "Не удалось скопировать MathML" }
                }
            }

            FormulaActionButton(if (showSource) "Скрыть исходник" else "Показать исходник") {
                showSource = !showSource
            }
            if (showSource) {
                BasicText(
                    text = info.source,
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(Paper, RoundedCornerShape(12.dp))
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
}
