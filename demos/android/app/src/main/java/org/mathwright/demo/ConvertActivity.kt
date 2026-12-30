package org.mathwright.demo

import android.app.Activity
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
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
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.mathwright.android.FontLoader
import org.mathwright.android.InputFormat
import org.mathwright.android.Limits
import org.mathwright.android.LimitsProfile
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.compose.ConversionResult
import org.mathwright.android.compose.FormulaInfo
import org.mathwright.android.compose.FormulaTextFormat
import org.mathwright.android.compose.LocalMathwrightEngine
import org.mathwright.android.compose.MathEditor

class ConvertActivity : ComponentActivity() {
    companion object {
        const val EXTRA_FROM_TILE = "from_tile"
    }

    private var engine: MathwrightEngine? = null
    private val clipboardState = mutableStateOf<String?>(null)
    private var clipboardRead = false
    private var fromTile = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val action = intent?.action
        val processText = action == Intent.ACTION_PROCESS_TEXT
        val send = action == Intent.ACTION_SEND
        fromTile = intent?.getBooleanExtra(EXTRA_FROM_TILE, false) == true
        val initialText = when {
            processText -> intent?.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString().orEmpty()
            send -> intent?.getStringExtra(Intent.EXTRA_TEXT).orEmpty()
            else -> ""
        }
        val readOnly = if (processText) {
            intent?.getBooleanExtra(Intent.EXTRA_PROCESS_TEXT_READONLY, false) == true
        } else {
            true
        }
        val canReplace = processText && !readOnly

        try {
            val loaded = MathwrightEngine()
            engine = loaded
            val font = FontLoader.readAsset(assets, "latinmodern-math.otf")
            val fontId = loaded.registerFont("latinmodern", font)
            loaded.setDefaultMathFont(fontId)
            val limits = runCatching { MathwrightEngine.limitsForProfile(LimitsProfile.UNTRUSTED) }.getOrNull()
            setContent {
                CompositionLocalProvider(LocalMathwrightEngine provides loaded) {
                    MathwrightDemoTheme {
                        ConvertScreen(
                            initialText = initialText,
                            canReplace = canReplace,
                            fromTile = fromTile,
                            externalClipboard = clipboardState,
                            limits = limits,
                            onReplace = { converted ->
                                setResult(
                                    Activity.RESULT_OK,
                                    Intent().putExtra(Intent.EXTRA_PROCESS_TEXT, converted),
                                )
                                finish()
                            },
                            onClose = { finish() },
                        )
                    }
                }
            }
        } catch (error: Exception) {
            setContent {
                MathwrightDemoTheme {
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .background(Paper)
                            .padding(24.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Column {
                            Text("Не удалось открыть конвертер", color = ErrorRed, fontSize = 18.sp)
                            Spacer(Modifier.height(8.dp))
                            Text(error.message ?: "Неизвестная ошибка", color = Ink, fontSize = 14.sp)
                            Spacer(Modifier.height(16.dp))
                            Button(onClick = { finish() }) {
                                Text("Закрыть")
                            }
                        }
                    }
                }
            }
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus || !fromTile || clipboardRead) {
            return
        }
        clipboardRead = true
        val manager = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        val clip = manager.primaryClip
        val text = if (clip != null && clip.itemCount > 0) {
            clip.getItemAt(0).coerceToText(this).toString()
        } else {
            ""
        }
        clipboardState.value = text
    }

    override fun onDestroy() {
        engine?.close()
        engine = null
        super.onDestroy()
    }
}

@Composable
private fun ConvertScreen(
    initialText: String,
    canReplace: Boolean,
    fromTile: Boolean,
    externalClipboard: androidx.compose.runtime.MutableState<String?>,
    limits: Limits?,
    onReplace: (String) -> Unit,
    onClose: () -> Unit,
) {
    val context = LocalContext.current
    val engine = LocalMathwrightEngine.current
    val handler = remember(engine, context, limits) { FormulaActionHandler(context, engine, limits) }
    var source by remember { mutableStateOf(initialText) }
    var inputFormat by remember { mutableStateOf(InputFormat.AUTO) }
    var target by remember { mutableStateOf(FormulaTextFormat.TEX) }
    var inputMenu by remember { mutableStateOf(false) }
    var targetMenu by remember { mutableStateOf(false) }
    var shareMenu by remember { mutableStateOf(false) }
    var conversion by remember { mutableStateOf<ConversionResult?>(null) }
    var conversionError by remember { mutableStateOf<String?>(null) }
    var previewError by remember { mutableStateOf<String?>(null) }
    var actionStatus by remember { mutableStateOf<String?>(null) }
    var showOutput by remember { mutableStateOf(false) }

    val detected = remember(source, inputFormat, handler) {
        if (source.isBlank() || inputFormat != InputFormat.AUTO) {
            null
        } else {
            handler.detectFormat(source)
        }
    }

    LaunchedEffect(externalClipboard.value) {
        val clipboardText = externalClipboard.value
        if (fromTile && !clipboardText.isNullOrBlank() && source.isBlank()) {
            source = clipboardText
            inputFormat = InputFormat.AUTO
        }
    }

    LaunchedEffect(source, inputFormat, target) {
        conversionError = null
        previewError = null
        if (source.isBlank()) {
            conversion = null
            return@LaunchedEffect
        }
        val requestFormat = if (inputFormat == InputFormat.AUTO) InputFormat.AUTO else inputFormat
        val result = withContext(Dispatchers.Default) {
            runCatching {
                handler.convert(FormulaInfo(source, requestFormat, display = false), target)
            }
        }
        result.onSuccess {
            conversion = it
            conversionError = null
        }.onFailure {
            conversion = null
            conversionError = it.message ?: "Не удалось разобрать формулу"
        }
    }

    val sourceFormat = if (inputFormat == InputFormat.AUTO) detected else inputFormat
    val sameFormat = sourceFormat != null && sourceFormat.wireName() == target.wireName
    val primaryLabel = when {
        canReplace && !sameFormat -> "Заменить на ${target.title}"
        else -> "Скопировать ${target.title}"
    }

    Box(modifier = Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.32f))) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .align(Alignment.BottomCenter),
            shape = RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp),
            color = Card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 20.dp, vertical = 18.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text("Формула", style = MaterialTheme.typography.titleLarge, color = Ink)
                    TextButton(onClick = onClose) {
                        Text("Закрыть", color = Muted)
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Box {
                        TextButton(onClick = { inputMenu = true }) {
                            val suffix = if (inputFormat == InputFormat.AUTO && detected != null) {
                                "Авто → ${formatTitle(detected)}"
                            } else {
                                formatTitle(inputFormat)
                            }
                            Text("Вход: $suffix ▾", color = Accent)
                        }
                        DropdownMenu(
                            expanded = inputMenu,
                            onDismissRequest = { inputMenu = false },
                        ) {
                            InputFormat.entries.forEach { option ->
                                DropdownMenuItem(
                                    text = { Text(formatTitle(option)) },
                                    onClick = {
                                        inputFormat = option
                                        inputMenu = false
                                    },
                                )
                            }
                        }
                    }
                }

                if (source.isBlank()) {
                    Text(
                        text = if (fromTile) {
                            "Скопируйте формулу и нажмите плитку Mathwright ещё раз, либо вставьте текст в поле ниже."
                        } else {
                            "Вставьте или наберите формулу."
                        },
                        color = Muted,
                        fontSize = 14.sp,
                        lineHeight = 20.sp,
                        modifier = Modifier.padding(vertical = 12.dp),
                    )
                }

                MathEditor(
                    source = source,
                    onSourceChange = { source = it },
                    modifier = Modifier.fillMaxWidth(),
                    format = if (inputFormat == InputFormat.AUTO) InputFormat.AUTO else inputFormat,
                    display = false,
                    engine = engine,
                    textStyle = TextStyle(fontSize = 18.sp, color = Ink),
                    color = Ink,
                    readOnly = false,
                    onError = { previewError = it.message },
                )

                conversionError?.takeIf { previewError == null || it != previewError }?.let {
                    Spacer(Modifier.height(10.dp))
                    Text("Ошибка: $it", color = ErrorRed, fontSize = 13.sp)
                }

                conversion?.let { result ->
                    if (result.losses.isNotEmpty()) {
                        Spacer(Modifier.height(10.dp))
                        Text(
                            text = "Предупреждения: ${result.losses.joinToString("; ")}",
                            color = Color(0xFF9A6700),
                            fontSize = 12.sp,
                        )
                    }
                    Spacer(Modifier.height(10.dp))
                    Text("Результат", color = Muted, fontSize = 12.sp)
                    Spacer(Modifier.height(4.dp))
                    val preview = if (showOutput) result.text else result.text.take(240).let {
                        if (result.text.length > 240) "$it…" else it
                    }
                    BasicText(
                        text = preview,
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
                    if (result.text.length > 240) {
                        TextButton(onClick = { showOutput = !showOutput }) {
                            Text(if (showOutput) "Свернуть результат" else "Показать полностью", color = Accent)
                        }
                    }
                }

                Spacer(Modifier.height(12.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(modifier = Modifier.weight(0.8f)) {
                        OutlinedButton(
                            onClick = { targetMenu = true },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text("${target.title} ▾")
                        }
                        DropdownMenu(
                            expanded = targetMenu,
                            onDismissRequest = { targetMenu = false },
                        ) {
                            FormulaTextFormat.entries
                                .filter { it != FormulaTextFormat.OMML }
                                .forEach { option ->
                                    DropdownMenuItem(
                                        text = { Text(option.title) },
                                        onClick = {
                                            target = option
                                            targetMenu = false
                                            actionStatus = null
                                            showOutput = false
                                        },
                                    )
                                }
                        }
                    }
                    Button(
                        onClick = {
                            val result = conversion
                            if (result == null) {
                                actionStatus = conversionError ?: "Формула пока не готова"
                            } else if (canReplace && !sameFormat) {
                                onReplace(result.text)
                            } else {
                                runCatching {
                                    handler.copyPlainText(result.text, "Mathwright ${target.title}")
                                }.onSuccess {
                                    actionStatus = if (sameFormat) {
                                        "Уже ${target.title}. Скопировано: ${target.title}"
                                    } else {
                                        "Скопировано: ${target.title}"
                                    }
                                }.onFailure {
                                    actionStatus = it.message ?: "Не удалось скопировать"
                                }
                            }
                        },
                        enabled = source.isNotBlank(),
                        modifier = Modifier.weight(1.2f),
                    ) {
                        Text(primaryLabel)
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.End,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box {
                        TextButton(onClick = { shareMenu = true }) {
                            Text("Поделиться", color = Accent)
                        }
                        DropdownMenu(
                            expanded = shareMenu,
                            onDismissRequest = { shareMenu = false },
                        ) {
                            DropdownMenuItem(
                                text = { Text("PNG картинкой") },
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.shareImage(
                                            FormulaInfo(source, if (inputFormat == InputFormat.AUTO) InputFormat.AUTO else inputFormat, false),
                                            svg = false,
                                        )
                                    }.onSuccess { actionStatus = "Открыт выбор приложения для PNG" }
                                        .onFailure { actionStatus = it.message ?: "Не удалось поделиться PNG" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("SVG") },
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.shareImage(
                                            FormulaInfo(source, if (inputFormat == InputFormat.AUTO) InputFormat.AUTO else inputFormat, false),
                                            svg = true,
                                        )
                                    }.onSuccess { actionStatus = "Открыт выбор приложения для SVG" }
                                        .onFailure { actionStatus = it.message ?: "Не удалось поделиться SVG" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Текст TeX") },
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.shareText(
                                            FormulaInfo(source, if (inputFormat == InputFormat.AUTO) InputFormat.AUTO else inputFormat, false),
                                            FormulaTextFormat.TEX,
                                        )
                                    }.onSuccess { actionStatus = "Открыт выбор приложения для TeX" }
                                        .onFailure { actionStatus = it.message ?: "Не удалось поделиться TeX" }
                                },
                            )
                        }
                    }
                }

                actionStatus?.let {
                    Text(it, color = Accent, fontSize = 13.sp)
                }
            }
        }
    }
}
