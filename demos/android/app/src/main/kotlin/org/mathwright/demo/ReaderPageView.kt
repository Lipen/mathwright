package org.mathwright.demo

import android.content.Context
import android.view.ViewGroup
import android.widget.FrameLayout
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.BottomSheetScaffold
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberBottomSheetScaffoldState
import androidx.compose.material3.rememberStandardBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlin.math.roundToInt
import org.mathwright.android.InputFormat
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RequestOptions
import org.mathwright.android.SpeechHelper
import org.mathwright.android.SpeechResult
import org.mathwright.android.compose.FormulaInfo
import org.mathwright.android.compose.LocalMathwrightEngine
import org.mathwright.android.compose.MathBlock
import org.mathwright.android.compose.MathText
import org.mathwright.android.compose.MathTextPart

private data class ReaderBlock(
    val parts: List<MathTextPart>? = null,
    val displaySource: String? = null,
    val spoken: String,
)

private fun readerSpeech(engine: MathwrightEngine, source: String, display: Boolean): String =
    try {
        SpeechHelper.describe(
            engine,
            source,
            RequestOptions(InputFormat.TEX, display, null, null),
        ).text().ifBlank { source }
    } catch (_: Exception) {
        source
    }

private fun readerParagraph(
    engine: MathwrightEngine,
    vararg parts: Pair<String, String?>,
): ReaderBlock {
    val textParts = ArrayList<MathTextPart>()
    val spoken = StringBuilder()
    for ((text, formula) in parts) {
        if (text.isNotEmpty()) {
            textParts.add(MathTextPart.Text(text))
            if (spoken.isNotEmpty()) spoken.append(' ')
            spoken.append(text)
        }
        if (formula != null) {
            textParts.add(MathTextPart.Formula(formula, InputFormat.TEX))
            if (spoken.isNotEmpty()) spoken.append(' ')
            spoken.append(readerSpeech(engine, formula, false))
        }
    }
    return ReaderBlock(parts = textParts, spoken = spoken.toString())
}

private fun readerDisplay(engine: MathwrightEngine, source: String): ReaderBlock =
    ReaderBlock(displaySource = source, spoken = readerSpeech(engine, source, true))

private fun buildReaderBlocks(engine: MathwrightEngine): List<ReaderBlock> = listOf(
    readerParagraph(
        engine,
        "The discriminant " to null,
        "" to "b^2 - 4ac",
        " decides whether the roots of a quadratic are real, repeated or complex. " +
            "A positive value gives two distinct real roots, zero gives one repeated root, " +
            "and a negative value gives a complex conjugate pair." to null,
    ),
    readerDisplay(engine, "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}"),
    readerParagraph(
        engine,
        "Complex roots appear as " to null,
        "" to "\\alpha \\pm i\\beta",
        " with " to null,
        "" to "\\beta = \\sqrt{4ac - b^2} / (2a)",
        ". The same algebra links exponentials to trigonometry through " to null,
        "" to "e^{i\\theta} = \\cos\\theta + i\\sin\\theta",
        ", so every root lies on a circle in the complex plane." to null,
    ),
    readerParagraph(
        engine,
        "Series turn a smooth function into infinitely many simple terms. " +
            "The exponential function converges for every real " to null,
        "" to "x",
        ", and its Taylor expansion is shown below. Mathwright keeps baselines, " +
            "scripts and delimiters in em units before any backend converts them to pixels, " +
            "so inline formulas such as " to null,
        "" to "\\frac{1}{1 - x}",
        " share the paragraph line height with ordinary text." to null,
    ),
    readerDisplay(engine, "e^x = \\sum_{n=0}^{\\infty} \\frac{x^n}{n!}"),
    readerParagraph(
        engine,
        "Probability uses the same toolkit. A normal density with mean " to null,
        "" to "\\mu",
        " and variance " to null,
        "" to "\\sigma^2",
        " integrates to one over the whole real line, which yields the Gaussian integral below." to null,
    ),
    readerDisplay(engine, "\\int_{-\\infty}^{\\infty} e^{-x^2}\\, dx = \\sqrt{\\pi}"),
    readerParagraph(
        engine,
        "Linear algebra adds a second dimension. An eigenvector " to null,
        "" to "\\mathbf{x}",
        " satisfies " to null,
        "" to "A\\mathbf{x} = \\lambda\\mathbf{x}",
        ", and the determinant of a matrix equals the product of its eigenvalues." to null,
    ),
)

private val READER_QUICK_SPEEDS = floatArrayOf(0.5f, 1.0f, 1.5f, 2.0f)

private fun readerSpeedLabel(rate: Float): String {
    val tenths = (rate * 10f).roundToInt()
    val whole = tenths / 10
    val fraction = tenths % 10
    return when {
        fraction == 0 -> "${whole}x"
        else -> "$whole.${fraction}x"
    }
}

private fun snapSpeechRate(rate: Float): Float =
    (rate.coerceIn(0.5f, 2.0f) * 10f).roundToInt() / 10f

class ReaderPageView(context: Context, private val engine: MathwrightEngine) : FrameLayout(context) {
    init {
        val compose = ComposeView(context)
        compose.setContent {
            CompositionLocalProvider(LocalMathwrightEngine provides engine) {
                MathwrightDemoTheme {
                    ReaderScreen(engine)
                }
            }
        }
        addView(
            compose,
            LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ReaderScreen(engine: MathwrightEngine) {
    val context = LocalContext.current
    val blocks = remember(engine) { buildReaderBlocks(engine) }
    val handler = remember(engine, context) { FormulaActionHandler(context, engine) }
    val speech = remember(context, engine) { SpeechHelper(context, engine) }
    var currentIndex by remember { mutableIntStateOf(0) }
    var playing by remember { mutableStateOf(false) }
    var status by remember { mutableStateOf("Press Play to read the article") }
    var error by remember { mutableStateOf<String?>(null) }
    var speechRate by remember { mutableStateOf(1.0f) }
    var speechRateBeforeDrag by remember { mutableStateOf<Float?>(null) }
    var showSpeedDialog by remember { mutableStateOf(false) }
    var showVoiceDialog by remember { mutableStateOf(false) }
    var showSpoken by remember { mutableStateOf(false) }
    var voices by remember { mutableStateOf(emptyList<SpeechHelper.VoiceInfo>()) }
    var voicesLoading by remember { mutableStateOf(false) }
    var voiceRefreshKey by remember { mutableIntStateOf(0) }
    var selectedVoice by remember { mutableStateOf<String?>(speech.selectedVoice()) }
    var selectedFormula by remember { mutableStateOf<FormulaInfo?>(null) }
    var playbackToken by remember { mutableIntStateOf(0) }
    val scope = rememberCoroutineScope()
    val sheetState = rememberStandardBottomSheetState(
        initialValue = SheetValue.Hidden,
        skipHiddenState = false,
    )
    val scaffoldState = rememberBottomSheetScaffoldState(bottomSheetState = sheetState)
    val sheetVisible = sheetState.currentValue != SheetValue.Hidden ||
        sheetState.targetValue != SheetValue.Hidden
    val readerActive = sheetVisible || playing
    val listState = rememberLazyListState()
    var scrollTarget by remember { mutableIntStateOf(0) }
    var scrollRequest by remember { mutableIntStateOf(0) }
    var listTopPx by remember { mutableIntStateOf(0) }
    var sheetTopPx by remember { mutableIntStateOf(0) }
    val sheetHandlePx = with(androidx.compose.ui.platform.LocalDensity.current) {
        24.dp.roundToPx()
    }

    LaunchedEffect(scrollRequest) {
        if (scrollRequest == 0) return@LaunchedEffect
        val index = scrollTarget
        if (!readerActive || index !in blocks.indices) return@LaunchedEffect
        withFrameNanos { }
        val targetIndex = index + 1
        val viewportEnd = listState.layoutInfo.viewportEndOffset
        val visibleBottom = if (sheetVisible) {
            (sheetTopPx - sheetHandlePx - listTopPx).coerceIn(0, viewportEnd)
        } else {
            viewportEnd
        }
        val target = listState.layoutInfo.visibleItemsInfo.firstOrNull {
            it.index == targetIndex
        }
        when {
            target == null || target.offset < 0 -> listState.animateScrollToItem(targetIndex)
            target.offset + target.size > visibleBottom ->
                listState.animateScrollBy(
                    (target.offset + target.size - visibleBottom).toFloat(),
                )
        }
    }

    BackHandler(enabled = sheetVisible) {
        scope.launch { sheetState.hide() }
    }

    DisposableEffect(speech) {
        onDispose { speech.close() }
    }
    LaunchedEffect(speechRate) {
        speech.setSpeechRate(speechRate)
    }
    LaunchedEffect(voiceRefreshKey) {
        if (voices.isNotEmpty() && voiceRefreshKey == 0) return@LaunchedEffect
        voicesLoading = true
        repeat(40) {
            val loaded = withContext(Dispatchers.IO) {
                if (voiceRefreshKey > 0) speech.refreshVoices() else speech.availableVoices()
            }
            if (loaded.isNotEmpty() || speech.isFailed()) {
                voices = loaded
                voicesLoading = false
                return@LaunchedEffect
            }
            delay(150)
        }
        voicesLoading = false
    }

    fun speakIndex(index: Int, token: Int) {
        if (index >= blocks.size) {
            playing = false
            currentIndex = 0
            status = "Finished reading"
            return
        }
        if (token != playbackToken) return
        currentIndex = index
        scrollTarget = index
        scrollRequest += 1
        val block = blocks[index]
        val result = SpeechResult(block.spoken, "{}", emptyList())
        try {
            speech.speak(
                result,
                object : SpeechHelper.Listener {
                    override fun onReady() {
                        if (token == playbackToken) status = "Preparing speech"
                    }

                    override fun onStart() {
                        if (token == playbackToken) {
                            status = "Reading ${index + 1} of ${blocks.size}"
                            error = null
                        }
                    }

                    override fun onDone() {
                        if (playing && token == playbackToken) {
                            speakIndex(index + 1, token)
                        }
                    }

                    override fun onError(message: String) {
                        if (token == playbackToken) {
                            playing = false
                            error = message
                            status = "Speech stopped"
                        }
                    }
                },
            )
        } catch (exception: Exception) {
            playing = false
            error = exception.message ?: "Could not start speech"
        }
    }

    fun restartPlayback() {
        if (!playing) return
        playbackToken += 1
        speech.stop()
        val token = playbackToken
        speakIndex(currentIndex, token)
    }

    fun previewSpeechRate(rate: Float) {
        if (speechRateBeforeDrag == null) {
            speechRateBeforeDrag = speechRate
        }
        val snapped = snapSpeechRate(rate)
        if (snapped == speechRate) return
        speechRate = snapped
        speech.setSpeechRate(snapped)
    }

    fun finishSpeechRateDrag() {
        val before = speechRateBeforeDrag
        speechRateBeforeDrag = null
        if (before != null && before != speechRate) {
            restartPlayback()
        }
    }

    fun applySpeechRate(rate: Float) {
        val snapped = snapSpeechRate(rate)
        if (snapped == speechRate) return
        speechRate = snapped
        speech.setSpeechRate(snapped)
        restartPlayback()
    }

    fun selectVoice(name: String?) {
        if (speech.setVoice(name)) {
            selectedVoice = name
            error = null
            restartPlayback()
        } else {
            error = "Voice is not available"
        }
    }

    fun togglePlayback() {
        playbackToken += 1
        if (playing) {
            speech.stop()
            playing = false
            status = "Paused"
        } else {
            playing = true
            error = null
            val token = playbackToken
            speakIndex(currentIndex, token)
        }
    }

    fun stopPlayback() {
        playbackToken += 1
        speech.stop()
        playing = false
        currentIndex = 0
        status = "Stopped"
    }

    fun selectPassage(index: Int) {
        val target = index.coerceIn(0, blocks.lastIndex)
        currentIndex = target
        error = null
        if (playing) {
            playbackToken += 1
            speech.stop()
            val token = playbackToken
            speakIndex(target, token)
        } else {
            scrollTarget = target
            scrollRequest += 1
            status = "Passage ${target + 1} of ${blocks.size} selected"
        }
    }

    BottomSheetScaffold(
        scaffoldState = scaffoldState,
        sheetPeekHeight = 92.dp,
        sheetContainerColor = Card,
        sheetShape = RectangleShape,
        sheetDragHandle = { BottomSheetDefaults.DragHandle(color = Border) },
        containerColor = Paper,
        sheetContent = {
            Box(
                modifier = Modifier.onGloballyPositioned {
                    sheetTopPx = it.positionInWindow().y.roundToInt()
                },
            ) {
                ReaderDock(
                    blocks = blocks,
                    currentIndex = currentIndex,
                    playing = playing,
                    status = status,
                    error = error,
                    speechRate = speechRate,
                    showSpoken = showSpoken,
                    selectedVoice = selectedVoice,
                    voices = voices,
                    voicesLoading = voicesLoading,
                    speechFailed = speech.isFailed(),
                    onPlayPause = { togglePlayback() },
                    onStop = { stopPlayback() },
                    onPrevious = {
                        if (currentIndex > 0) selectPassage(currentIndex - 1)
                    },
                    onNext = {
                        if (currentIndex < blocks.lastIndex) selectPassage(currentIndex + 1)
                    },
                    onToggleSpoken = { showSpoken = !showSpoken },
                    onOpenSpeedPicker = { showSpeedDialog = true },
                    onOpenVoicePicker = { showVoiceDialog = true },
                    onExpand = {
                        scope.launch { scaffoldState.bottomSheetState.expand() }
                    },
                    onCollapse = {
                        scope.launch { scaffoldState.bottomSheetState.partialExpand() }
                    },
                )
            }
        },
    ) {
        LazyColumn(
            state = listState,
            modifier = Modifier
                .fillMaxSize()
                .background(Paper)
                .onGloballyPositioned {
                    listTopPx = it.positionInWindow().y.roundToInt()
                },
            contentPadding = PaddingValues(
                start = 20.dp,
                end = 20.dp,
                top = 20.dp,
                bottom = if (sheetVisible) 128.dp else 32.dp,
            ),
        ) {
            item {
                Column {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = "READER",
                            color = Accent,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = 2.sp,
                        )
                        Spacer(Modifier.weight(1f))
                        ReaderOpenSheetButton(
                            onClick = {
                                scope.launch { sheetState.partialExpand() }
                            },
                        )
                    }
                    Spacer(Modifier.height(8.dp))
                    Text(
                        text = "Selectable running text",
                        color = Ink,
                        fontSize = 27.sp,
                        fontWeight = FontWeight.Bold,
                        lineHeight = 32.sp,
                    )
                    Spacer(Modifier.height(8.dp))
                    Text(
                        text = "A short article with inline formulas on the text baseline. " +
                            "Long-press a formula for actions, select prose as usual, " +
                            "or press Listen to read it aloud and pick a passage.",
                        color = Muted,
                        fontSize = 14.sp,
                        lineHeight = 20.sp,
                    )
                    Spacer(Modifier.height(18.dp))
                }
            }

            itemsIndexed(blocks) { index, block ->
                val active = readerActive && index == currentIndex
                val blockModifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 5.dp)
                val content: @Composable () -> Unit = {
                    when {
                        block.displaySource != null -> MathBlock(
                            source = block.displaySource,
                            format = InputFormat.TEX,
                            display = true,
                            modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                            style = TextStyle(fontSize = 24.sp, color = Ink),
                            color = Ink,
                            engine = engine,
                            onLongClick = {
                                selectedFormula = it
                            },
                        )
                        else -> MathText(
                            parts = block.parts.orEmpty(),
                            modifier = Modifier.fillMaxWidth().padding(6.dp),
                            style = TextStyle(fontSize = 18.sp, color = Ink),
                            color = Ink,
                            engine = engine,
                            selectable = true,
                            onFormulaLongClick = {
                                selectedFormula = it
                            },
                        )
                    }
                }
                if (readerActive) {
                    Surface(
                        onClick = { selectPassage(index) },
                        modifier = blockModifier,
                        shape = RectangleShape,
                        color = if (active && playing) AccentSoft else if (active) Card else Color.Transparent,
                        border = if (active) BorderStroke(1.dp, if (playing) Accent else Border) else null,
                    ) {
                        content()
                    }
                } else {
                    Surface(
                        modifier = blockModifier,
                        shape = RectangleShape,
                        color = Color.Transparent,
                    ) {
                        content()
                    }
                }
            }
        }
    }

    if (showSpeedDialog) {
        ReaderSpeedDialog(
            speechRate = speechRate,
            onRateChanged = { previewSpeechRate(it) },
            onRateChangeFinished = { finishSpeechRateDrag() },
            onRateSelected = { applySpeechRate(it) },
            onDismiss = { showSpeedDialog = false },
        )
    }

    if (showVoiceDialog) {
        ReaderVoiceDialog(
            selectedVoice = selectedVoice,
            voices = voices,
            voicesLoading = voicesLoading,
            speechFailed = speech.isFailed(),
            onVoiceSelected = { name ->
                selectVoice(name)
                showVoiceDialog = false
            },
            onRefreshVoices = {
                voices = emptyList()
                voiceRefreshKey += 1
            },
            onDismiss = { showVoiceDialog = false },
        )
    }

    selectedFormula?.let { info ->
        FormulaActionSheet(
            info = info,
            handler = handler,
            onDismiss = { selectedFormula = null },
        )
    }
}

@Composable
private fun ReaderOpenSheetButton(onClick: () -> Unit) {
    Surface(
        onClick = onClick,
        modifier = Modifier.semantics {
            contentDescription = "Open reader controls"
        },
        shape = RectangleShape,
        color = Card,
        border = BorderStroke(1.dp, Border),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 9.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                painter = painterResource(R.drawable.ic_speak),
                contentDescription = null,
                modifier = Modifier.size(16.dp),
                tint = Accent,
            )
            Spacer(Modifier.width(6.dp))
            Text(
                text = "Listen",
                color = Accent,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
            )
        }
    }
}

@Composable
private fun ReaderListenButton(
    playing: Boolean,
    onClick: () -> Unit,
) {
    val tint = if (playing) Color.White else Accent
    Surface(
        onClick = onClick,
        modifier = Modifier.semantics {
            contentDescription = if (playing) "Pause reading" else "Read article aloud"
        },
        shape = RectangleShape,
        color = if (playing) Accent else Card,
        border = if (playing) null else BorderStroke(1.dp, Border),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 9.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                painter = painterResource(
                    if (playing) R.drawable.ic_pause else R.drawable.ic_play,
                ),
                contentDescription = null,
                modifier = Modifier.size(16.dp),
                tint = tint,
            )
            Spacer(Modifier.width(6.dp))
            Text(
                text = if (playing) "Pause" else "Play",
                color = tint,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
            )
        }
    }
}

@Composable
private fun ReaderDock(
    blocks: List<ReaderBlock>,
    currentIndex: Int,
    playing: Boolean,
    status: String,
    error: String?,
    speechRate: Float,
    showSpoken: Boolean,
    selectedVoice: String?,
    voices: List<SpeechHelper.VoiceInfo>,
    voicesLoading: Boolean,
    speechFailed: Boolean,
    onPlayPause: () -> Unit,
    onStop: () -> Unit,
    onPrevious: () -> Unit,
    onNext: () -> Unit,
    onToggleSpoken: () -> Unit,
    onOpenSpeedPicker: () -> Unit,
    onOpenVoicePicker: () -> Unit,
    onExpand: () -> Unit,
    onCollapse: () -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 20.dp)
            .padding(bottom = 14.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().height(48.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ReaderListenButton(
                playing = playing,
                onClick = onPlayPause,
            )
            Spacer(Modifier.width(10.dp))
            Text(
                text = error ?: if (playing) {
                    "Reading ${currentIndex + 1} of ${blocks.size}"
                } else {
                    "Passage ${currentIndex + 1} of ${blocks.size}"
                },
                color = if (error != null) ErrorRed else Muted,
                fontSize = 12.sp,
                lineHeight = 16.sp,
                maxLines = 2,
                modifier = Modifier.weight(1f),
            )
            Spacer(Modifier.width(8.dp))
            Row(
                modifier = Modifier
                    .clickable(role = Role.Button, onClick = onExpand)
                    .semantics { contentDescription = "Open reader settings" }
                    .padding(horizontal = 4.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    painter = painterResource(R.drawable.ic_settings),
                    contentDescription = null,
                    modifier = Modifier.size(15.dp),
                    tint = Accent,
                )
                Spacer(Modifier.width(4.dp))
                Text(
                    text = "Settings",
                    color = Accent,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }
        Spacer(Modifier.height(10.dp))
        Column(modifier = Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    text = "READER PLAYER",
                    color = Accent,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = 1.4.sp,
                )
                Spacer(Modifier.weight(1f))
                Text(
                    text = "Collapse",
                    color = Accent,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                    modifier = Modifier
                        .clickable(role = Role.Button, onClick = onCollapse)
                        .padding(horizontal = 4.dp, vertical = 4.dp),
                )
            }
            Spacer(Modifier.height(6.dp))
            ReaderPlayerSection(
                blocks = blocks,
                currentIndex = currentIndex,
                playing = playing,
                status = status,
                error = error,
                speechRate = speechRate,
                showSpoken = showSpoken,
                onPlayPause = onPlayPause,
                onStop = onStop,
                onPrevious = onPrevious,
                onNext = onNext,
                onToggleSpoken = onToggleSpoken,
                onOpenSpeedPicker = onOpenSpeedPicker,
            )
            Spacer(Modifier.height(12.dp))
            ReaderVoiceSelector(
                selectedVoice = selectedVoice,
                voices = voices,
                voiceIsLoading = voicesLoading,
                speechFailed = speechFailed,
                onOpenPicker = onOpenVoicePicker,
            )
        }
    }
}

@Composable
private fun ReaderPlayerSection(
    blocks: List<ReaderBlock>,
    currentIndex: Int,
    playing: Boolean,
    status: String,
    error: String?,
    speechRate: Float,
    showSpoken: Boolean,
    onPlayPause: () -> Unit,
    onStop: () -> Unit,
    onPrevious: () -> Unit,
    onNext: () -> Unit,
    onToggleSpoken: () -> Unit,
    onOpenSpeedPicker: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ReaderControl(
                label = "Previous",
                modifier = Modifier.weight(0.9f),
                enabled = currentIndex > 0,
                description = "Previous passage",
                onClick = onPrevious,
            )
            ReaderControl(
                label = if (playing) "Pause" else "Play",
                modifier = Modifier.weight(1.2f),
                primary = true,
                description = if (playing) "Pause reading" else "Read article aloud",
                onClick = onPlayPause,
            )
            ReaderControl(
                label = "Next",
                modifier = Modifier.weight(0.9f),
                enabled = currentIndex < blocks.lastIndex,
                description = "Next passage",
                onClick = onNext,
            )
        }
        Spacer(Modifier.height(6.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ReaderControl(
                label = "Stop",
                modifier = Modifier.weight(1f),
                description = "Stop reading",
                onClick = onStop,
            )
            ReaderControl(
                label = readerSpeedLabel(speechRate),
                modifier = Modifier.weight(1f),
                description = "Reading speed ${readerSpeedLabel(speechRate)}, tap to change",
                onClick = onOpenSpeedPicker,
            )
            ReaderControl(
                label = "Text",
                modifier = Modifier.weight(1f),
                description = if (showSpoken) "Hide spoken text" else "Show spoken text",
                onClick = onToggleSpoken,
            )
        }
        Spacer(Modifier.height(6.dp))
        Text(
            text = error ?: status,
            color = if (error != null) ErrorRed else Muted,
            fontSize = 12.sp,
            maxLines = 1,
        )
        if (showSpoken) {
            Spacer(Modifier.height(4.dp))
            Text(
                text = blocks.getOrNull(currentIndex)?.spoken ?: "",
                color = Ink,
                fontSize = 13.sp,
                lineHeight = 18.sp,
                maxLines = 3,
            )
        }
    }
}

@Composable
private fun ReaderVoiceSelector(
    selectedVoice: String?,
    voices: List<SpeechHelper.VoiceInfo>,
    voiceIsLoading: Boolean,
    speechFailed: Boolean,
    onOpenPicker: () -> Unit,
) {
    val selectedInfo = voices.firstOrNull { it.name() == selectedVoice }
    Column(modifier = Modifier.fillMaxWidth()) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = "VOICE",
                color = Muted,
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 1.2.sp,
            )
            Spacer(Modifier.weight(1f))
            if (voices.isNotEmpty()) {
                Text(
                    text = "${voices.size} engine voices",
                    color = Muted,
                    fontSize = 11.sp,
                )
            }
        }
        Spacer(Modifier.height(4.dp))
        Surface(
            onClick = onOpenPicker,
            modifier = Modifier
                .fillMaxWidth()
                .semantics { contentDescription = "Choose voice" },
            shape = RectangleShape,
            color = Card,
            border = BorderStroke(1.dp, Border),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = selectedVoice ?: "System default",
                        color = Ink,
                        fontSize = 14.sp,
                        fontWeight = FontWeight.SemiBold,
                    )
                    Text(
                        text = when {
                            selectedInfo != null -> readerVoiceDetails(selectedInfo)
                            voiceIsLoading -> "Loading voices..."
                            selectedVoice != null -> "Selected voice"
                            speechFailed -> "TextToSpeech failed to initialize"
                            else -> "Engine default voice"
                        },
                        color = Muted,
                        fontSize = 11.sp,
                        lineHeight = 15.sp,
                    )
                }
                Text(
                    text = "Change",
                    color = Accent,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }
    }
}

@Composable
private fun ReaderVoiceDialog(
    selectedVoice: String?,
    voices: List<SpeechHelper.VoiceInfo>,
    voicesLoading: Boolean,
    speechFailed: Boolean,
    onVoiceSelected: (String?) -> Unit,
    onRefreshVoices: () -> Unit,
    onDismiss: () -> Unit,
) {
    var query by remember { mutableStateOf("") }
    var englishOnly by remember { mutableStateOf(true) }
    var offlineOnly by remember { mutableStateOf(true) }
    val trimmedQuery = query.trim()
    val filteredVoices = remember(voices, trimmedQuery, englishOnly, offlineOnly) {
        voices
            .filter { voice ->
                (!englishOnly || isEnglishVoice(voice)) &&
                    (!offlineOnly || !voice.requiresNetwork()) &&
                    (
                        trimmedQuery.isEmpty() ||
                            voice.name().contains(trimmedQuery, ignoreCase = true) ||
                            readerVoiceDetails(voice).contains(trimmedQuery, ignoreCase = true)
                        )
            }
            .sortedWith(
                compareBy<SpeechHelper.VoiceInfo> { it.requiresNetwork() }
                    .thenByDescending { it.quality() }
                    .thenBy { it.locale() }
                    .thenBy { it.name() },
            )
    }
    val selectedVoiceInfo = voices.firstOrNull { it.name() == selectedVoice }
    val selectedOutsideFilter = selectedVoiceInfo?.takeIf { info ->
        filteredVoices.none { it.name() == info.name() }
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Card,
        shape = RectangleShape,
        title = {
            Text(
                text = "Choose voice",
                color = Ink,
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
            )
        },
        text = {
            LazyColumn(
                modifier = Modifier.fillMaxWidth().height(420.dp),
                contentPadding = PaddingValues(bottom = 12.dp),
            ) {
                item {
                    Column {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = "VOICE",
                                color = Muted,
                                fontSize = 11.sp,
                                fontWeight = FontWeight.Bold,
                                letterSpacing = 1.2.sp,
                            )
                            Spacer(Modifier.weight(1f))
                            if (voices.isNotEmpty()) {
                                Text(
                                    text = "${filteredVoices.size} of ${voices.size} voices",
                                    color = Muted,
                                    fontSize = 11.sp,
                                )
                            }
                        }
                        Spacer(Modifier.height(4.dp))
                        if (voices.isNotEmpty()) {
                            ReaderSearchField(
                                value = query,
                                onValueChange = { query = it },
                            )
                            Spacer(Modifier.height(6.dp))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                ReaderOption(
                                    label = "English",
                                    selected = englishOnly,
                                    modifier = Modifier.weight(1f),
                                    description = "Filter to English voices",
                                    onClick = { englishOnly = true },
                                )
                                ReaderOption(
                                    label = "All languages",
                                    selected = !englishOnly,
                                    modifier = Modifier.weight(1f),
                                    description = "Show voices in all languages",
                                    onClick = { englishOnly = false },
                                )
                            }
                            Spacer(Modifier.height(6.dp))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                ReaderOption(
                                    label = "Offline",
                                    selected = offlineOnly,
                                    modifier = Modifier.weight(1f),
                                    description = "Filter to offline voices",
                                    onClick = { offlineOnly = true },
                                )
                                ReaderOption(
                                    label = "Include network",
                                    selected = !offlineOnly,
                                    modifier = Modifier.weight(1f),
                                    description = "Include voices that need a network connection",
                                    onClick = { offlineOnly = false },
                                )
                            }
                        }
                        Spacer(Modifier.height(8.dp))
                    }
                }
                if (voices.isEmpty()) {
                    item {
                        Column {
                            Text(
                                text = when {
                                    speechFailed -> "TextToSpeech failed to initialize."
                                    voicesLoading -> "Loading voices..."
                                    else -> "No voices reported by TextToSpeech."
                                },
                                color = Muted,
                                fontSize = 13.sp,
                            )
                            Spacer(Modifier.height(6.dp))
                            ReaderControl(
                                label = "Refresh voices",
                                modifier = Modifier.fillMaxWidth(),
                                description = "Refresh TextToSpeech voices",
                                onClick = onRefreshVoices,
                            )
                        }
                    }
                } else {
                    item {
                        ReaderVoiceRow(
                            name = "System default",
                            detail = "Engine default voice",
                            selected = selectedVoice == null,
                            onClick = { onVoiceSelected(null) },
                        )
                    }
                    if (selectedOutsideFilter != null) {
                        item(key = "selected-${selectedOutsideFilter.name()}") {
                            ReaderVoiceRow(
                                name = selectedOutsideFilter.name(),
                                detail = readerVoiceDetails(selectedOutsideFilter),
                                selected = true,
                                onClick = { onVoiceSelected(selectedOutsideFilter.name()) },
                            )
                        }
                    }
                    if (filteredVoices.isEmpty()) {
                        item {
                            Column {
                                Text(
                                    text = "No voices match these filters.",
                                    color = Muted,
                                    fontSize = 13.sp,
                                )
                                Spacer(Modifier.height(6.dp))
                                ReaderControl(
                                    label = "Show all voices",
                                    modifier = Modifier.fillMaxWidth(),
                                    description = "Show voices without filters",
                                    onClick = {
                                        query = ""
                                        englishOnly = false
                                        offlineOnly = false
                                    },
                                )
                            }
                        }
                    } else {
                        items(filteredVoices, key = { it.name() }) { voice ->
                            ReaderVoiceRow(
                                name = voice.name(),
                                detail = readerVoiceDetails(voice),
                                selected = selectedVoice == voice.name(),
                                onClick = { onVoiceSelected(voice.name()) },
                            )
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text(
                    text = "Close",
                    color = Accent,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        },
    )
}

@Composable
private fun ReaderSpeedDialog(
    speechRate: Float,
    onRateChanged: (Float) -> Unit,
    onRateChangeFinished: () -> Unit,
    onRateSelected: (Float) -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Card,
        shape = RectangleShape,
        title = {
            Text(
                text = "Reading speed",
                color = Ink,
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
            )
        },
        text = {
            Column(modifier = Modifier.fillMaxWidth()) {
                Text(
                    text = readerSpeedLabel(speechRate),
                    color = Accent,
                    fontSize = 26.sp,
                    fontWeight = FontWeight.Bold,
                )
                Spacer(Modifier.height(6.dp))
                Slider(
                    value = speechRate,
                    onValueChange = onRateChanged,
                    onValueChangeFinished = onRateChangeFinished,
                    valueRange = 0.5f..2.0f,
                    steps = 14,
                    colors = SliderDefaults.colors(
                        thumbColor = Accent,
                        activeTrackColor = Accent,
                        inactiveTrackColor = Border,
                    ),
                )
                Spacer(Modifier.height(8.dp))
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    READER_QUICK_SPEEDS.forEach { rate ->
                        ReaderOption(
                            label = readerSpeedLabel(rate),
                            selected = kotlin.math.abs(speechRate - rate) < 0.01f,
                            modifier = Modifier.weight(1f),
                            description = "Set reading speed ${readerSpeedLabel(rate)}",
                            onClick = { onRateSelected(rate) },
                        )
                    }
                }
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
private fun ReaderSearchField(
    value: String,
    onValueChange: (String) -> Unit,
) {
    Surface(
        shape = RectangleShape,
        color = Card,
        border = BorderStroke(1.dp, Border),
    ) {
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            singleLine = true,
            textStyle = TextStyle(color = Ink, fontSize = 13.sp),
            cursorBrush = SolidColor(Accent),
            modifier = Modifier.fillMaxWidth(),
            decorationBox = { innerTextField ->
                Row(
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(modifier = Modifier.weight(1f)) {
                        if (value.isEmpty()) {
                            Text(
                                text = "Search voice name or locale",
                                color = Muted,
                                fontSize = 13.sp,
                            )
                        }
                        innerTextField()
                    }
                    if (value.isNotEmpty()) {
                        Text(
                            text = "Clear",
                            color = Accent,
                            fontSize = 11.sp,
                            fontWeight = FontWeight.SemiBold,
                            modifier = Modifier
                                .clickable { onValueChange("") }
                                .padding(start = 8.dp),
                        )
                    }
                }
            },
        )
    }
}

@Composable
private fun ReaderOption(
    label: String,
    selected: Boolean,
    modifier: Modifier = Modifier,
    description: String,
    onClick: () -> Unit,
) {
    Surface(
        onClick = onClick,
        modifier = modifier
            .height(42.dp)
            .semantics { contentDescription = description },
        shape = RectangleShape,
        color = if (selected) AccentSoft else Card,
        border = BorderStroke(1.dp, if (selected) Accent else Border),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 6.dp),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = label,
                color = if (selected) Accent else Ink,
                fontSize = 12.sp,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
            )
        }
    }
}

@Composable
private fun ReaderVoiceRow(
    name: String,
    detail: String,
    selected: Boolean,
    onClick: () -> Unit,
) {
    Surface(
        onClick = onClick,
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 3.dp)
            .semantics {
                contentDescription = if (selected) "$name, selected" else name
            },
        shape = RectangleShape,
        color = if (selected) AccentSoft else Card,
        border = BorderStroke(1.dp, if (selected) Accent else Border),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = name,
                    color = Ink,
                    fontSize = 14.sp,
                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                )
                Text(
                    text = detail,
                    color = Muted,
                    fontSize = 11.sp,
                    lineHeight = 15.sp,
                )
            }
            if (selected) {
                Icon(
                    painter = painterResource(R.drawable.ic_check),
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                    tint = Accent,
                )
            }
        }
    }
}

private fun isEnglishVoice(voice: SpeechHelper.VoiceInfo): Boolean {
    val language = voice.locale().substringBefore('-').substringBefore('_').lowercase()
    return language == "en" || language == "eng"
}

private fun readerVoiceDetails(voice: SpeechHelper.VoiceInfo): String {
    val quality = when {
        voice.quality() >= 500 -> "very high quality"
        voice.quality() >= 400 -> "high quality"
        voice.quality() >= 300 -> "normal quality"
        voice.quality() >= 200 -> "low quality"
        else -> "very low quality"
    }
    val locale = voice.locale().ifBlank { "unknown locale" }
    return if (voice.requiresNetwork()) {
        "$locale, $quality, network"
    } else {
        "$locale, $quality, offline"
    }
}

@Composable
private fun ReaderControl(
    label: String,
    modifier: Modifier,
    primary: Boolean = false,
    enabled: Boolean = true,
    description: String,
    onClick: () -> Unit,
) {
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier
            .height(44.dp)
            .semantics { contentDescription = description },
        shape = RectangleShape,
        color = if (primary) Accent else Card,
        border = if (primary) null else BorderStroke(1.dp, Border),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 6.dp),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = label,
                color = if (primary) Color.White else if (enabled) Ink else Muted.copy(alpha = 0.5f),
                fontSize = 12.sp,
                fontWeight = if (primary) FontWeight.SemiBold else FontWeight.Normal,
            )
        }
    }
}
