package org.mathwright.demo

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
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
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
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
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.mathwright.android.InputFormat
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
        Column(modifier = Modifier.fillMaxWidth()) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 128.dp)
                    .padding(horizontal = 16.dp, vertical = 14.dp),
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
                    .fillMaxWidth()
                    .padding(start = 12.dp, end = 12.dp, bottom = 10.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        text = "Inline",
                        modifier = Modifier.clickable { onDisplayChange(false) },
                        color = if (display) Muted else Ink,
                        fontWeight = if (display) FontWeight.Normal else FontWeight.SemiBold,
                        fontSize = 12.sp,
                    )
                    Spacer(Modifier.width(4.dp))
                    Switch(
                        checked = display,
                        onCheckedChange = onDisplayChange,
                        modifier = Modifier.semantics { contentDescription = "Display math" },
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = Color.White,
                            checkedTrackColor = Accent,
                            checkedBorderColor = Accent,
                            uncheckedThumbColor = Muted,
                            uncheckedTrackColor = Card,
                            uncheckedBorderColor = Border,
                        ),
                    )
                    Spacer(Modifier.width(4.dp))
                    Text(
                        text = "Display",
                        modifier = Modifier.clickable { onDisplayChange(true) },
                        color = if (display) Ink else Muted,
                        fontWeight = if (display) FontWeight.SemiBold else FontWeight.Normal,
                        fontSize = 12.sp,
                    )
                }
                Row(
                    modifier = Modifier
                        .selectableGroup()
                        .border(1.dp, Border, RectangleShape),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    FormulaAlignment.entries.forEachIndexed { index, option ->
                        if (index > 0) {
                            Box(Modifier.width(1.dp).height(18.dp).background(Border))
                        }
                        Box(
                            modifier = Modifier
                                .selectable(
                                    selected = alignment == option,
                                    role = Role.RadioButton,
                                    onClick = { onAlignmentChange(option) },
                                )
                                .background(if (alignment == option) Accent else Card)
                                .padding(horizontal = 8.dp, vertical = 6.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                painter = painterResource(option.iconRes),
                                contentDescription = "Align ${option.title.lowercase()}",
                                modifier = Modifier.size(18.dp),
                                tint = if (alignment == option) Color.White else Ink,
                            )
                        }
                    }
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
    var status by remember { mutableStateOf<String?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var showSource by remember { mutableStateOf(false) }
    var showMore by remember { mutableStateOf(false) }
    var shareMenu by remember { mutableStateOf(false) }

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
            FormulaActionButton("Copy as image", iconRes = R.drawable.ic_image) {
                runCatching { handler.copyImage(info) }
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
                            runCatching { handler.shareImage(info, svg = false) }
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
                            runCatching { handler.shareImage(info, svg = true) }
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
}
