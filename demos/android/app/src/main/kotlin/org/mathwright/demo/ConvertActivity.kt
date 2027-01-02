package org.mathwright.demo

import android.app.Activity
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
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
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import org.mathwright.android.FontLoader
import org.mathwright.android.InputFormat
import org.mathwright.android.Limits
import org.mathwright.android.LimitsProfile
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.SpeechHelper
import org.mathwright.android.compose.ConversionResult
import org.mathwright.android.compose.FormulaInfo
import org.mathwright.android.compose.FormulaTextFormat
import org.mathwright.android.compose.LocalMathwrightEngine
import org.mathwright.android.compose.MathEditor

@Composable
private fun CompactSelector(label: String, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 4.dp, vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = label, color = Accent, fontSize = 12.sp)
        Spacer(Modifier.width(2.dp))
        Icon(
            painter = painterResource(R.drawable.ic_chevron_down),
            contentDescription = null,
            modifier = Modifier.size(14.dp),
            tint = Accent,
        )
    }
}

/**
 * Decides whether clipboard text is worth loading as a formula.
 *
 * Plain prose (letters, digits, spaces and common punctuation) is rejected, so a
 * copied sentence does not render as a row of italic single-letter identifiers.
 * Anything with markup characters, operators or non-ASCII math symbols passes.
 */
private fun looksLikeMathFormula(text: String): Boolean {
    if (text.length > 400) {
        return false
    }
    return text.any { char -> !char.isLetterOrDigit() && char !in " \t\r\n,.!?;:'\"()-" }
}

class ConvertActivity : ComponentActivity() {
    companion object {
        const val EXTRA_FROM_TILE = "from_tile"
    }

    private var engine: MathwrightEngine? = null
    private val clipboardState = mutableStateOf<String?>(null)
    private var clipboardRead = false
    private var fromTile = false
    private var sessionCounter = 0
    private val sessionState = mutableStateOf<ConvertSession?>(null)

    private data class ConvertSession(
        val id: Int,
        val initialText: String,
        val canReplace: Boolean,
        val fromTile: Boolean,
    )

    private fun parseSession(intent: Intent?): ConvertSession {
        val action = intent?.action
        val processText = action == Intent.ACTION_PROCESS_TEXT
        val send = action == Intent.ACTION_SEND
        val tile = intent?.getBooleanExtra(EXTRA_FROM_TILE, false) == true
        val initialText = when {
            processText -> intent?.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString().orEmpty()
            send -> intent?.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString().orEmpty()
            else -> ""
        }
        val readOnly = if (processText) {
            intent?.getBooleanExtra(Intent.EXTRA_PROCESS_TEXT_READONLY, false) == true
        } else {
            true
        }
        return ConvertSession(
            id = ++sessionCounter,
            initialText = initialText,
            canReplace = processText && !readOnly,
            fromTile = tile,
        )
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val session = parseSession(intent)
        fromTile = session.fromTile
        sessionState.value = session

        try {
            val loaded = MathwrightEngine()
            engine = loaded
            val font = FontLoader.readAsset(assets, "latinmodern-math.otf")
            val fontId = loaded.registerFont("latinmodern", font)
            loaded.setDefaultMathFont(fontId)
            val limits = runCatching {
                loaded.setLimitsProfile(LimitsProfile.UNTRUSTED)
                loaded.limits()
            }.getOrNull()
            setContent {
                CompositionLocalProvider(LocalMathwrightEngine provides loaded) {
                    MathwrightDemoTheme {
                        val current = sessionState.value
                        if (current != null) {
                            key(current.id) {
                                ConvertScreen(
                                    initialText = current.initialText,
                                    canReplace = current.canReplace,
                                    fromTile = current.fromTile,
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
                            Text("Could not open converter", color = ErrorRed, fontSize = 18.sp)
                            Spacer(Modifier.height(8.dp))
                            Text(error.message ?: "Unknown error", color = Ink, fontSize = 14.sp)
                            Spacer(Modifier.height(16.dp))
                            Button(onClick = { finish() }) {
                                Text("Close")
                            }
                        }
                    }
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        val session = parseSession(intent)
        fromTile = session.fromTile
        clipboardRead = false
        clipboardState.value = null
        sessionState.value = session
        if (session.fromTile) {
            readTileClipboard()
        }
    }

    private fun readTileClipboard() {
        if (!fromTile || clipboardRead || !hasWindowFocus()) {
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

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            readTileClipboard()
        }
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
    val speech = remember(context, engine) { SpeechHelper(context, engine) }
    DisposableEffect(speech) {
        onDispose { speech.close() }
    }
    var speaking by remember { mutableStateOf(false) }
    var source by remember { mutableStateOf(initialText) }
    var previewSource by remember { mutableStateOf(initialText) }
    var inputFormat by remember { mutableStateOf(InputFormat.AUTO) }
    var target by remember { mutableStateOf(FormulaTextFormat.TEX) }
    var display by remember { mutableStateOf(true) }
    var alignment by remember { mutableStateOf(FormulaAlignment.CENTER) }
    var inputMenu by remember { mutableStateOf(false) }
    var targetMenu by remember { mutableStateOf(false) }
    var shareMenu by remember { mutableStateOf(false) }
    var conversion by remember { mutableStateOf<ConversionResult?>(null) }
    var conversionError by remember { mutableStateOf<String?>(null) }
    var previewError by remember { mutableStateOf<String?>(null) }
    var actionStatus by remember { mutableStateOf<String?>(null) }
    var showOutput by remember { mutableStateOf(false) }
    var exportSettings by remember { mutableStateOf(ExportSettingsStore.load(context)) }
    var showExportSettings by remember { mutableStateOf(false) }
    var showExamples by remember { mutableStateOf(false) }

    LaunchedEffect(source) {
        if (source != previewSource) {
            delay(100)
            previewSource = source
        }
    }

    val resolvedFormat = remember(previewSource, inputFormat, handler) {
        if (previewSource.isBlank() || inputFormat != InputFormat.AUTO) {
            null
        } else {
            handler.resolveFormat(previewSource)
        }
    }

    LaunchedEffect(externalClipboard.value) {
        val clipboardText = externalClipboard.value
        if (fromTile && !clipboardText.isNullOrBlank() && source.isBlank()) {
            if (looksLikeMathFormula(clipboardText)) {
                source = clipboardText
                previewSource = clipboardText
                inputFormat = InputFormat.AUTO
            } else {
                actionStatus = "Clipboard text does not look like a formula"
            }
        }
    }

    LaunchedEffect(previewSource, inputFormat, display) {
        previewError = null
    }

    val effectiveFormat = when {
        inputFormat == InputFormat.AUTO -> resolvedFormat ?: InputFormat.AUTO
        else -> inputFormat
    }

    LaunchedEffect(previewSource, inputFormat, effectiveFormat, target, display) {
        conversionError = null
        if (previewSource.isBlank()) {
            conversion = null
            return@LaunchedEffect
        }
        val result = withContext(Dispatchers.Default) {
            runCatching {
                handler.convert(FormulaInfo(previewSource, effectiveFormat, display), target)
            }
        }
        result.onSuccess {
            conversion = it
            conversionError = null
        }.onFailure {
            conversion = null
            conversionError = it.message ?: "Could not parse the formula"
        }
    }

    val sourceFormat = if (inputFormat == InputFormat.AUTO) resolvedFormat else inputFormat
    val sameFormat = sourceFormat != null && sourceFormat.wireName() == target.wireName()
    val currentInfo: () -> FormulaInfo = {
        val formatForSource = if (inputFormat == InputFormat.AUTO) {
            handler.resolveFormat(source) ?: InputFormat.AUTO
        } else {
            inputFormat
        }
        FormulaInfo(source, formatForSource, display)
    }

    Box(modifier = Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.32f))) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .align(Alignment.BottomCenter),
            shape = RectangleShape,
            color = Card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 18.dp)
                    .padding(top = 12.dp, bottom = 16.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "Mathwright",
                        style = MaterialTheme.typography.titleLarge,
                        fontWeight = FontWeight.SemiBold,
                        color = Ink,
                    )
                    Spacer(Modifier.weight(1f))
                    Box {
                        IconButton(onClick = { shareMenu = true }) {
                            Icon(
                                painter = painterResource(R.drawable.ic_share),
                                contentDescription = "Share",
                                tint = Accent,
                            )
                        }
                        DropdownMenu(
                            expanded = shareMenu,
                            onDismissRequest = { shareMenu = false },
                        ) {
                            DropdownMenuItem(
                                text = { Text("Copy TeX") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.copyText(currentInfo(), FormulaTextFormat.TEX)
                                    }.onSuccess { actionStatus = "Copied: TeX" }
                                        .onFailure { actionStatus = it.message ?: "Could not copy TeX" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Copy UnicodeMath") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.copyText(currentInfo(), FormulaTextFormat.UNICODEMATH)
                                    }.onSuccess { actionStatus = "Copied: UnicodeMath" }
                                        .onFailure { actionStatus = it.message ?: "Could not copy UnicodeMath" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Copy MathML") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.copyText(currentInfo(), FormulaTextFormat.MATHML)
                                    }.onSuccess { actionStatus = "Copied: MathML" }
                                        .onFailure { actionStatus = it.message ?: "Could not copy MathML" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text(if (speaking) "Stop speaking" else "Speak formula") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    if (speaking) {
                                        speech.stop()
                                        speaking = false
                                        actionStatus = "Speech stopped"
                                    } else {
                                        val info = currentInfo()
                                        runCatching {
                                            speech.speak(
                                                info.source,
                                                handler.request(info),
                                                object : SpeechHelper.Listener {
                                                    override fun onStart() {
                                                        speaking = true
                                                        actionStatus = "Speaking formula"
                                                    }

                                                    override fun onDone() {
                                                        speaking = false
                                                        actionStatus = "Speech finished"
                                                    }

                                                    override fun onError(message: String) {
                                                        speaking = false
                                                        actionStatus = message
                                                    }
                                                },
                                            )
                                        }.onSuccess {
                                            speaking = true
                                            actionStatus = "Preparing speech"
                                        }.onFailure {
                                            speaking = false
                                            actionStatus = it.message ?: "Could not speak formula"
                                        }
                                    }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Copy PNG image") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.copyImage(currentInfo(), settings = exportSettings)
                                    }.onSuccess { actionStatus = "PNG image copied" }
                                        .onFailure { actionStatus = it.message ?: "Could not copy PNG" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Share PNG image") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.shareImage(currentInfo(), svg = false, settings = exportSettings)
                                    }.onSuccess { actionStatus = "Opened app chooser for PNG" }
                                        .onFailure { actionStatus = it.message ?: "Could not share PNG" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Share SVG") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.shareImage(currentInfo(), svg = true, settings = exportSettings)
                                    }.onSuccess { actionStatus = "Opened app chooser for SVG" }
                                        .onFailure { actionStatus = it.message ?: "Could not share SVG" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Share TeX") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    runCatching { handler.shareText(currentInfo(), FormulaTextFormat.TEX) }
                                        .onSuccess { actionStatus = "Opened app chooser for TeX" }
                                        .onFailure { actionStatus = it.message ?: "Could not share TeX" }
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Share UnicodeMath") },
                                enabled = source.isNotBlank(),
                                onClick = {
                                    shareMenu = false
                                    runCatching {
                                        handler.shareText(currentInfo(), FormulaTextFormat.UNICODEMATH)
                                    }.onSuccess { actionStatus = "Opened app chooser for UnicodeMath" }
                                        .onFailure { actionStatus = it.message ?: "Could not share UnicodeMath" }
                                },
                            )
                        }
                    }
                    IconButton(onClick = { showExportSettings = true }) {
                        Icon(
                            painter = painterResource(R.drawable.ic_settings),
                            contentDescription = "Export settings",
                            tint = Ink,
                        )
                    }
                    IconButton(onClick = onClose) {
                        Icon(
                            painter = painterResource(R.drawable.ic_close),
                            contentDescription = "Close",
                            tint = Muted,
                        )
                    }
                }

                Spacer(Modifier.height(8.dp))
                FormulaPreviewCard(
                    source = previewSource,
                    format = effectiveFormat,
                    display = display,
                    onDisplayChange = { display = it },
                    alignment = alignment,
                    onAlignmentChange = { alignment = it },
                    fontSize = 28.sp,
                    onPreviewError = { previewError = it },
                )
                Spacer(Modifier.height(10.dp))

                if (source.isBlank()) {
                    Text(
                        text = if (fromTile) {
                            "Copy a formula and tap the tile again, or paste it below."
                        } else {
                            "Paste or type a formula."
                        },
                        color = Muted,
                        fontSize = 12.sp,
                        modifier = Modifier.padding(bottom = 4.dp),
                    )
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "INPUT",
                        color = Muted,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.4.sp,
                    )
                    Spacer(Modifier.width(8.dp))
                    ExamplesButton { showExamples = true }
                    Spacer(Modifier.weight(1f))
                    Box {
                        val suffix = when {
                            inputFormat == InputFormat.AUTO && resolvedFormat != null ->
                                "${formatTitle(InputFormat.AUTO)} → ${formatTitle(resolvedFormat)}"
                            else -> formatTitle(inputFormat)
                        }
                        CompactSelector(label = suffix) { inputMenu = true }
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
                                        actionStatus = null
                                    },
                                )
                            }
                        }
                    }
                }
                MathEditor(
                    source = source,
                    onSourceChange = { source = it },
                    modifier = Modifier.fillMaxWidth(),
                    format = effectiveFormat,
                    display = display,
                    engine = engine,
                    textStyle = TextStyle(fontSize = 15.sp, color = Ink),
                    color = Ink,
                    readOnly = false,
                    showPreview = false,
                    singleLine = true,
                    emptyTrailing = {
                        PasteButton {
                            handler.readClipboardText()?.let { pasted ->
                                source = pasted
                                previewSource = pasted
                            }
                        }
                    },
                )

                conversionError?.takeIf { previewError == null || it != previewError }?.let {
                    Spacer(Modifier.height(6.dp))
                    Text(it, color = ErrorRed, fontSize = 12.sp)
                }

                Spacer(Modifier.height(8.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "PARSED",
                        color = Muted,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.4.sp,
                    )
                    Spacer(Modifier.weight(1f))
                    Box {
                        CompactSelector(label = target.title()) { targetMenu = true }
                        DropdownMenu(
                            expanded = targetMenu,
                            onDismissRequest = { targetMenu = false },
                        ) {
                            FormulaTextFormat.entries
                                .filter { it != FormulaTextFormat.OMML }
                                .forEach { option ->
                                    DropdownMenuItem(
                                        text = { Text(option.title()) },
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
                }
                conversion?.let { result ->
                    if (result.losses.isNotEmpty()) {
                        Spacer(Modifier.height(4.dp))
                        Text(
                            text = "Warnings: ${result.losses.joinToString("; ")}",
                            color = Color(0xFF9A6700),
                            fontSize = 12.sp,
                        )
                    }
                    Spacer(Modifier.height(6.dp))
                    val truncated = !showOutput && result.text.length > 400
                    val preview = if (truncated) "${result.text.take(400)}…" else result.text
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(Paper, RectangleShape)
                            .border(1.dp, Border, RectangleShape),
                    ) {
                        SelectionContainer {
                            BasicText(
                                text = preview,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(start = 12.dp, top = 10.dp, end = 44.dp, bottom = 10.dp),
                                style = TextStyle(
                                    fontFamily = FontFamily.Monospace,
                                    fontSize = 13.sp,
                                    color = Ink,
                                ),
                            )
                        }
                        Box(
                            modifier = Modifier
                                .align(Alignment.TopEnd)
                                .padding(2.dp),
                        ) {
                            CopyButton {
                                runCatching {
                                    handler.copyPlainText(result.text, "Mathwright ${target.title()}")
                                }.onSuccess {
                                    actionStatus = "Copied: ${target.title()}"
                                }.onFailure {
                                    actionStatus = it.message ?: "Could not copy"
                                }
                            }
                        }
                    }
                    if (truncated || showOutput) {
                        TextButton(onClick = { showOutput = !showOutput }) {
                            Text(if (showOutput) "Show less" else "Show all", color = Accent)
                        }
                    }
                }

                if (canReplace && !sameFormat) {
                    Spacer(Modifier.height(8.dp))
                    Button(
                        onClick = {
                            val info = currentInfo()
                            runCatching { handler.convert(info, target) }
                                .onSuccess { onReplace(it.text) }
                                .onFailure {
                                    actionStatus = it.message ?: "Could not convert the formula"
                                }
                        },
                        enabled = source.isNotBlank(),
                        shape = RectangleShape,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Icon(
                            painter = painterResource(R.drawable.ic_check),
                            contentDescription = null,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(Modifier.width(6.dp))
                        Text("Replace with ${target.title()}")
                    }
                }

                actionStatus?.let {
                    Spacer(Modifier.height(4.dp))
                    Text(it, color = Accent, fontSize = 12.sp)
                }
            }
        }
    }

    if (showExamples) {
        FormulaExamplesSheet(
            onSelect = { exampleSource, exampleFormat ->
                source = exampleSource
                previewSource = exampleSource
                inputFormat = exampleFormat
                showExamples = false
                showOutput = false
                actionStatus = null
            },
            onDismiss = { showExamples = false },
        )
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
