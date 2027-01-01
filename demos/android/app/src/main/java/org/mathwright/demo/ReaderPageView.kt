package org.mathwright.demo

import android.content.Context
import android.view.ViewGroup
import android.widget.FrameLayout
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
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

private val READER_SPEEDS = floatArrayOf(0.75f, 1.0f, 1.25f, 1.5f)

private fun readerSpeedLabel(index: Int): String = when (index) {
    0 -> "0.75x"
    1 -> "1x"
    2 -> "1.25x"
    else -> "1.5x"
}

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
    var speedIndex by remember { mutableIntStateOf(1) }
    var showSpoken by remember { mutableStateOf(false) }
    var playerOpen by remember { mutableStateOf(false) }
    var selectedFormula by remember { mutableStateOf<FormulaInfo?>(null) }
    var playbackToken by remember { mutableIntStateOf(0) }

    DisposableEffect(speech) {
        onDispose { speech.close() }
    }
    LaunchedEffect(speedIndex) {
        speech.setSpeechRate(READER_SPEEDS[speedIndex])
    }

    fun speakIndex(index: Int, token: Int) {
        if (index >= blocks.size) {
            playing = false
            status = "Finished reading"
            return
        }
        if (token != playbackToken) return
        currentIndex = index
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

    Column(modifier = Modifier.fillMaxSize().background(Paper)) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp)
                .padding(top = 20.dp, bottom = 18.dp),
        ) {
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
                ReaderListenButton(
                    playing = playing,
                    onClick = { playerOpen = true },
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
                    "Long-press a formula for actions, or tap Listen to read the article aloud.",
                color = Muted,
                fontSize = 14.sp,
                lineHeight = 20.sp,
            )
            Spacer(Modifier.height(18.dp))

            blocks.forEachIndexed { index, block ->
                val active = index == currentIndex
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 5.dp),
                    shape = RectangleShape,
                    color = if (active && playing) AccentSoft else Color.Transparent,
                    border = if (active && playing) BorderStroke(1.dp, Accent) else null,
                ) {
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
            }
        }
    }

    if (playerOpen) {
        ModalBottomSheet(
            onDismissRequest = { playerOpen = false },
            containerColor = Card,
            shape = RectangleShape,
        ) {
            ReaderPlayerPanel(
                blocks = blocks,
                currentIndex = currentIndex,
                playing = playing,
                status = status,
                error = error,
                speedIndex = speedIndex,
                showSpoken = showSpoken,
                onPlayPause = {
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
                },
                onStop = {
                    playbackToken += 1
                    speech.stop()
                    playing = false
                    currentIndex = 0
                    status = "Stopped"
                },
                onCycleSpeed = {
                    speedIndex = (speedIndex + 1) % READER_SPEEDS.size
                },
                onToggleSpoken = { showSpoken = !showSpoken },
            )
        }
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
private fun ReaderListenButton(
    playing: Boolean,
    onClick: () -> Unit,
) {
    val tint = if (playing) Color.White else Accent
    Surface(
        onClick = onClick,
        modifier = Modifier.semantics {
            contentDescription = if (playing) "Open reader player, reading aloud" else "Open reader player"
        },
        shape = RectangleShape,
        color = if (playing) Accent else Card,
        border = if (playing) null else BorderStroke(1.dp, Border),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                painter = painterResource(R.drawable.ic_speak),
                contentDescription = null,
                modifier = Modifier.size(16.dp),
                tint = tint,
            )
            Spacer(Modifier.width(6.dp))
            Text(
                text = if (playing) "Playing" else "Listen",
                color = tint,
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
            )
        }
    }
}

@Composable
private fun ReaderPlayerPanel(
    blocks: List<ReaderBlock>,
    currentIndex: Int,
    playing: Boolean,
    status: String,
    error: String?,
    speedIndex: Int,
    showSpoken: Boolean,
    onPlayPause: () -> Unit,
    onStop: () -> Unit,
    onCycleSpeed: () -> Unit,
    onToggleSpoken: () -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .navigationBarsPadding()
            .padding(horizontal = 20.dp)
            .padding(bottom = 28.dp),
    ) {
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
                text = "${currentIndex + 1}/${blocks.size}",
                color = Muted,
                fontSize = 12.sp,
            )
        }
        Spacer(Modifier.height(8.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ReaderControl(
                label = if (playing) "Pause" else "Play",
                modifier = Modifier.weight(1.2f),
                primary = true,
                description = if (playing) "Pause reading" else "Read article aloud",
                onClick = onPlayPause,
            )
            ReaderControl(
                label = "Stop",
                modifier = Modifier.weight(0.8f),
                description = "Stop reading",
                onClick = onStop,
            )
            ReaderControl(
                label = readerSpeedLabel(speedIndex),
                modifier = Modifier.weight(0.8f),
                description = "Reading speed ${READER_SPEEDS[speedIndex]}",
                onClick = onCycleSpeed,
            )
            ReaderControl(
                label = "Text",
                modifier = Modifier.weight(0.8f),
                description = if (showSpoken) "Hide spoken text" else "Show spoken text",
                onClick = onToggleSpoken,
            )
        }
        Spacer(Modifier.height(8.dp))
        Text(
            text = error ?: status,
            color = if (error != null) ErrorRed else Muted,
            fontSize = 12.sp,
        )
        if (showSpoken) {
            Spacer(Modifier.height(6.dp))
            Text(
                text = blocks.getOrNull(currentIndex)?.spoken ?: "",
                color = Ink,
                fontSize = 13.sp,
                lineHeight = 18.sp,
            )
        }
    }
}

@Composable
private fun ReaderControl(
    label: String,
    modifier: Modifier,
    primary: Boolean = false,
    description: String,
    onClick: () -> Unit,
) {
    Surface(
        onClick = onClick,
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
                color = if (primary) Color.White else Ink,
                fontSize = 12.sp,
                fontWeight = if (primary) FontWeight.SemiBold else FontWeight.Normal,
            )
        }
    }
}
