package app.downtrail.remote

// Buttons, choices, the text box and the small drawn icons, in the rail's language.

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.IndicationNodeFactory
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.node.DelegatableNode
import androidx.compose.ui.node.DrawModifierNode
import androidx.compose.ui.node.invalidateDraw
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin
import kotlinx.coroutines.launch

val corner = RoundedCornerShape(4.dp)

/** What a finger on a row or an icon gets: the place darkens (or lifts, in the dark), no ripple. */
data class PressShade(private val colour: Color) : IndicationNodeFactory {
    override fun create(interactionSource: InteractionSource): DelegatableNode = ShadeNode(interactionSource, colour)

    private class ShadeNode(private val source: InteractionSource, private val colour: Color) :
        Modifier.Node(), DrawModifierNode {
        private var presses = 0

        override fun onAttach() {
            presses = 0
            coroutineScope.launch {
                source.interactions.collect {
                    when (it) {
                        is PressInteraction.Press -> presses++
                        is PressInteraction.Release, is PressInteraction.Cancel -> presses--
                        else -> return@collect
                    }
                    invalidateDraw()
                }
            }
        }

        override fun ContentDrawScope.draw() {
            drawContent()
            if (presses > 0) drawRect(colour)
        }
    }
}

/** A piece of the line, from [top] to [bottom]. Dashed is what hasn't happened yet. */
fun DrawScope.track(colour: Color, x: Float, top: Float, bottom: Float, dashed: Boolean = false) {
    val dashes = if (dashed) PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 4.dp.toPx())) else null
    drawLine(colour, Offset(x, top), Offset(x, bottom), 2.dp.toPx(), pathEffect = dashes)
}

/** The line down the left that rows and steps sit on. */
fun Modifier.rail(colour: Color, x: Dp, from: Boolean = true, to: Boolean = true, dashed: Boolean = false) = drawBehind {
    track(colour, x.toPx(), if (from) 0f else size.height / 2, if (to) size.height else size.height / 2, dashed)
}

/**
 * A sign plate: the pictogram in its own cell past a short divider from the words. Under a
 * finger it darkens and a route stripe runs along its foot. [quiet] is the outlined one.
 */
@Composable
fun Press(
    text: String,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    quiet: Boolean = false,
    icon: (@Composable () -> Unit)? = null,
    onClick: () -> Unit,
) {
    val p = LocalPalette.current
    val touch = remember { MutableInteractionSource() }
    val down by touch.collectIsPressedAsState()
    // Read only while drawing, so a press redraws the plate and nothing is composed again.
    val held = animateFloatAsState(if (down) 1f else 0f, tween(if (down) 80 else 220), label = "held")
    val ink = if (quiet) p.text else Color.White
    val stripe = if (quiet) p.accentText else Color.White
    Row(
        modifier.heightIn(min = 48.dp).alpha(if (enabled) 1f else 0.45f).clip(corner)
            .background(if (quiet) p.surface else p.accent)
            .then(if (quiet) Modifier.border(2.dp, p.border, corner) else Modifier)
            .clickable(touch, indication = null, enabled = enabled, role = Role.Button, onClick = onClick)
            .drawWithContent {
                val t = held.value
                if (t > 0f) drawRect(Color.Black.copy(alpha = 0.16f * t))
                drawContent()
                if (t > 0f) drawRect(stripe, Offset(0f, size.height - 3.dp.toPx()), Size(size.width * t, 3.dp.toPx()))
            },
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.Center,
    ) {
        if (icon != null) {
            Box(Modifier.width(44.dp), contentAlignment = Alignment.Center) { icon() }
            Box(Modifier.width(1.dp).height(24.dp).background(ink.copy(alpha = 0.35f)))
        }
        // Large text takes a second line, and the plate grows.
        Text(
            text, Modifier.weight(1f, fill = false).padding(horizontal = if (icon != null) 14.dp else 10.dp, vertical = 4.dp), color = ink,
            fontSize = 14.sp, fontWeight = FontWeight.SemiBold, maxLines = 2, overflow = TextOverflow.Ellipsis, textAlign = TextAlign.Center,
        )
    }
}

/** A check with square ends, centred on [c]; [k] is its size, 1 at a 22 dp station. */
private fun DrawScope.check(colour: Color, c: Offset, k: Float = 1f) {
    if (k <= 0f) return
    fun at(x: Float, y: Float) = Offset(c.x + x.dp.toPx() * k, c.y + y.dp.toPx() * k)
    drawLine(colour, at(-4f, 0.2f), at(-1.3f, 2.8f), 2.dp.toPx(), StrokeCap.Square)
    drawLine(colour, at(-1.3f, 2.8f), at(4f, -2.8f), 2.dp.toPx(), StrokeCap.Square)
}

/** A few stops along a line; the ringed check slides to the chosen one. */
@Composable
fun StopChoice(options: List<String>, chosen: Int, onChoose: (Int) -> Unit, modifier: Modifier = Modifier) {
    val p = LocalPalette.current
    // Side by side, large words would break in their middle: stacked, they have the width.
    if (largeText()) {
        Box(modifier) { StopList(options, chosen, onChoose) }
        return
    }
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val each = maxWidth / options.size
        val at = animateDpAsState(each * chosen + each / 2 - 11.dp, tween(240), label = "stop")
        // The circles answer to a finger too, not only the words under them.
        val choose by rememberUpdatedState(onChoose)
        Box(
            Modifier.fillMaxWidth().height(22.dp).pointerInput(options.size) {
                detectTapGestures { choose((it.x / (size.width / options.size)).toInt().coerceIn(0, options.lastIndex)) }
            }.drawBehind {
                val half = each.toPx() / 2
                drawLine(p.rail, Offset(half, size.height / 2), Offset(size.width - half, size.height / 2), 2.dp.toPx())
                for (i in options.indices) {
                    val c = Offset(half + i * each.toPx(), size.height / 2)
                    drawCircle(p.bg, 7.dp.toPx(), c)
                    drawCircle(p.rail, 6.dp.toPx(), c, style = Stroke(2.dp.toPx()))
                }
            },
        )
        Canvas(Modifier.offset { IntOffset(at.value.roundToPx(), 0) }.size(22.dp)) {
            val c = Offset(size.width / 2, size.height / 2)
            drawCircle(p.surface, 11.dp.toPx(), c)
            drawCircle(p.accentText, 10.dp.toPx(), c, style = Stroke(2.dp.toPx()))
            check(p.text, c)
        }
        Row(Modifier.fillMaxWidth().padding(top = 26.dp).selectableGroup()) {
            options.forEachIndexed { i, name ->
                val on = i == chosen
                Text(
                    name,
                    Modifier.width(each).clip(corner).selectable(on, role = Role.RadioButton) { onChoose(i) }.padding(vertical = 6.dp),
                    color = if (on) p.text else p.dim,
                    fontSize = 14.sp,
                    fontWeight = if (on) FontWeight.SemiBold else FontWeight.Normal,
                    textAlign = TextAlign.Center,
                )
            }
        }
    }
}

/** The same choice stacked, for names of any length and number. */
@Composable
fun StopList(options: List<String>, chosen: Int, onChoose: (Int) -> Unit) {
    val p = LocalPalette.current
    Column(Modifier.selectableGroup()) {
        options.forEachIndexed { i, name ->
            val on = i == chosen
            Row(
                Modifier.fillMaxWidth().clip(corner).selectable(on, role = Role.RadioButton) { onChoose(i) }
                    .rail(p.rail, 11.dp, from = i > 0, to = i < options.lastIndex).heightIn(min = 48.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val fill = animateFloatAsState(if (on) 1f else 0f, tween(220), label = "fill")
                Canvas(Modifier.size(22.dp)) {
                    val c = Offset(size.width / 2, size.height / 2)
                    drawCircle(p.surface, 11.dp.toPx(), c)
                    drawCircle(lerp(p.rail, p.accentText, fill.value), 10.dp.toPx(), c, style = Stroke(2.dp.toPx()))
                    check(p.text, c, fill.value)
                }
                Text(name, Modifier.padding(start = 14.dp), color = if (on) p.text else p.dim, fontSize = 14.sp)
            }
        }
    }
}

/** The desktop's switch: a line with two stops, the ring at one of them, and the word beside. */
@Composable
fun LineSwitch(label: String, note: String, on: Boolean, offWord: String, onWord: String, onChange: (Boolean) -> Unit) {
    val p = LocalPalette.current
    Row(
        Modifier.fillMaxWidth().clip(corner).toggleable(on, role = Role.Switch, onValueChange = onChange).padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f).padding(end = 12.dp)) {
            Text(label, color = p.text, fontSize = 15.sp)
            Text(note, color = p.faint, fontSize = 13.sp)
        }
        // A screen reader says on or off itself; the word would make it say so twice.
        Text(if (on) onWord else offWord, Modifier.padding(end = 8.dp).clearAndSetSemantics {}, color = p.dim, fontSize = 12.sp)
        val t = animateFloatAsState(if (on) 1f else 0f, tween(200), label = "switch")
        Canvas(Modifier.size(44.dp, 22.dp)) {
            val v = t.value
            val y = size.height / 2
            val line = lerp(p.rail, p.accentText, v)
            drawRect(line, Offset(5.dp.toPx(), y - 1.5.dp.toPx()), Size(size.width - 10.dp.toPx(), 3.dp.toPx()))
            drawCircle(line, 3.dp.toPx(), Offset(5.dp.toPx(), y))
            drawCircle(line, 3.dp.toPx(), Offset(size.width - 5.dp.toPx(), y))
            val knob = Offset(11.dp.toPx() + (size.width - 22.dp.toPx()) * v, y)
            drawCircle(p.surface, 10.dp.toPx(), knob)
            drawCircle(lerp(p.faint, p.accentText, v), 9.dp.toPx(), knob, style = Stroke(2.dp.toPx()))
            check(p.text, knob, v * 0.9f)
        }
    }
}

/** The desktop's text box: its name above, a 2 dp border that takes the route's colour. */
@Composable
fun Field(label: String, value: String, onValue: (String) -> Unit, modifier: Modifier = Modifier) {
    val p = LocalPalette.current
    val touch = remember { MutableInteractionSource() }
    val focused by touch.collectIsFocusedAsState()
    BasicTextField(
        value, onValue, modifier.fillMaxWidth(), maxLines = 3, interactionSource = touch,
        textStyle = TextStyle(color = p.text, fontSize = 15.sp, fontFamily = Overpass),
        cursorBrush = SolidColor(p.accentText),
        decorationBox = { inner ->
            Column {
                Text(label, Modifier.padding(bottom = 6.dp), color = p.dim, fontSize = 13.sp)
                Box(
                    Modifier.fillMaxWidth().background(p.input, corner)
                        .border(2.dp, if (focused) p.accentText else p.border, corner)
                        .padding(horizontal = 12.dp, vertical = 14.dp),
                ) { inner() }
            }
        },
    )
}

/** A tappable drawn icon with a name for screen readers. */
@Composable
fun IconTap(name: String, onClick: () -> Unit, content: @Composable () -> Unit) {
    Box(
        Modifier.size(48.dp).clip(corner).clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = name },
        contentAlignment = Alignment.Center,
    ) { content() }
}

/** The desktop's icons: a 24 grid, 2 dp strokes, square ends. */
@Composable
private fun Lines(colour: Color, size: Dp, vararg lines: Float) {
    Canvas(Modifier.size(size)) {
        val u = this.size.width / 24f
        var i = 0
        while (i + 3 < lines.size) {
            drawLine(
                colour, Offset(lines[i] * u, lines[i + 1] * u), Offset(lines[i + 2] * u, lines[i + 3] * u),
                2.dp.toPx(), StrokeCap.Square,
            )
            i += 4
        }
    }
}

@Composable
fun GearIcon(colour: Color) {
    Canvas(Modifier.size(24.dp)) {
        val c = Offset(size.width / 2, size.height / 2)
        val w = 2.dp.toPx()
        drawCircle(colour, 3.dp.toPx(), c, style = Stroke(w))
        drawCircle(colour, 7.dp.toPx(), c, style = Stroke(w))
        for (i in 0 until 8) {
            val a = i * PI.toFloat() / 4
            val from = Offset(c.x + cos(a) * 7.5.dp.toPx(), c.y + sin(a) * 7.5.dp.toPx())
            val to = Offset(c.x + cos(a) * 10.dp.toPx(), c.y + sin(a) * 10.dp.toPx())
            drawLine(colour, from, to, 3.dp.toPx())
        }
    }
}

/** Three stops with their names: the queues. */
@Composable
fun QueuesIcon(colour: Color) {
    Canvas(Modifier.size(24.dp)) {
        fun at(x: Float, y: Float) = Offset(x.dp.toPx(), y.dp.toPx())
        drawLine(colour, at(6f, 6f), at(6f, 18f), 2.dp.toPx())
        for (y in listOf(6f, 12f, 18f)) {
            drawCircle(colour, 2.5.dp.toPx(), at(6f, y))
            drawLine(colour, at(12f, y), at(20f, y), 2.dp.toPx(), StrokeCap.Square)
        }
    }
}

@Composable
fun BackIcon(colour: Color) = Lines(colour, 24.dp, 5f, 12f, 19f, 12f, 5f, 12f, 11f, 6f, 5f, 12f, 11f, 18f)

@Composable
fun CloseIcon(colour: Color) = Lines(colour, 24.dp, 7f, 7f, 17f, 17f, 17f, 7f, 7f, 17f)

@Composable
fun PlusIcon(colour: Color) = Lines(colour, 18.dp, 12f, 4f, 12f, 20f, 4f, 12f, 20f, 12f)

@Composable
fun DownIcon(colour: Color) = Lines(colour, 18.dp, 12f, 4f, 12f, 19f, 6f, 13f, 12f, 19f, 18f, 13f, 12f, 19f)

@Composable
fun BinIcon(colour: Color) = Lines(
    colour, 18.dp,
    3f, 6f, 21f, 6f, 9f, 6f, 9f, 3f, 9f, 3f, 15f, 3f, 15f, 3f, 15f, 6f,
    6f, 6f, 6f, 21f, 6f, 21f, 18f, 21f, 18f, 21f, 18f, 6f, 10f, 10f, 10f, 17f, 14f, 10f, 14f, 17f,
)

@Composable
fun PlayIcon(colour: Color) = Canvas(Modifier.size(18.dp)) {
    val u = size.width / 24f
    drawPath(Path().apply { moveTo(7 * u, 5 * u); lineTo(19 * u, 12 * u); lineTo(7 * u, 19 * u); close() }, colour)
}

@Composable
fun PauseIcon(colour: Color) = Canvas(Modifier.size(18.dp)) {
    val u = size.width / 24f
    for (x in listOf(6f, 14f)) drawRect(colour, Offset(x * u, 5 * u), Size(4 * u, 14 * u))
}

@Composable
fun RetryIcon(colour: Color) = Canvas(Modifier.size(18.dp)) {
    val u = size.width / 24f
    val w = 2.dp.toPx()
    drawArc(colour, 20f, 300f, false, Offset(5 * u, 5 * u), Size(14 * u, 14 * u), style = Stroke(w, cap = StrokeCap.Square))
    drawLine(colour, Offset(19 * u, 4 * u), Offset(19 * u, 10 * u), w, StrokeCap.Square)
    drawLine(colour, Offset(19 * u, 10 * u), Offset(13 * u, 10 * u), w, StrokeCap.Square)
}

/** Whether the phone's text size is large enough that things side by side get too narrow. */
@Composable
fun largeText() = LocalDensity.current.fontScale > 1.3f

/** A row of a name and what it is, read out as one. */
@Composable
fun Info(label: Int, value: String) {
    val p = LocalPalette.current
    val one = Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.padding(vertical = 4.dp)
    if (largeText()) {
        Column(one) {
            Text(stringResource(label), color = p.dim, fontSize = 13.sp)
            Text(value, color = p.text, fontSize = 13.sp)
        }
        return
    }
    Row(one, horizontalArrangement = Arrangement.SpaceBetween) {
        Text(stringResource(label), color = p.dim, fontSize = 13.sp)
        Text(value, Modifier.weight(1f).padding(start = 16.dp), color = p.text, fontSize = 13.sp, textAlign = TextAlign.End)
    }
}
