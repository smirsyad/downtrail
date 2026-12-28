package app.downtrail.remote

// Buttons, choices and the small drawn icons, in the rail's language.

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

val corner = RoundedCornerShape(4.dp)

/** A piece of the line, from [top] to [bottom]. Dashed is what hasn't happened yet. */
fun DrawScope.track(colour: Color, x: Float, top: Float, bottom: Float, dashed: Boolean = false) {
    val dashes = if (dashed) PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 4.dp.toPx())) else null
    drawLine(colour, Offset(x, top), Offset(x, bottom), 2.dp.toPx(), pathEffect = dashes)
}

/** The line down the left that rows and steps sit on. */
fun Modifier.rail(colour: Color, x: Dp, from: Boolean = true, to: Boolean = true, dashed: Boolean = false) = drawBehind {
    track(colour, x.toPx(), if (from) 0f else size.height / 2, if (to) size.height else size.height / 2, dashed)
}

/** A button that gives a little under the finger. [quiet] is the plain surface one. */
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
    val give by animateFloatAsState(if (down) 0.96f else 1f, spring(dampingRatio = 0.6f, stiffness = 700f), label = "give")
    Button(
        onClick,
        modifier.height(48.dp).graphicsLayer { scaleX = give; scaleY = give },
        enabled = enabled,
        shape = corner,
        interactionSource = touch,
        colors = if (quiet) ButtonDefaults.buttonColors(containerColor = p.surface, contentColor = p.text)
        else ButtonDefaults.buttonColors(),
    ) {
        if (icon != null) Box(Modifier.padding(end = 8.dp)) { icon() }
        Text(text, fontWeight = FontWeight.SemiBold)
    }
}

/** A few stops along a line; the white one slides to the chosen stop. */
@Composable
fun StopChoice(options: List<String>, chosen: Int, onChoose: (Int) -> Unit, modifier: Modifier = Modifier) {
    val p = LocalPalette.current
    BoxWithConstraints(modifier.fillMaxWidth()) {
        val each = maxWidth / options.size
        val at by animateDpAsState(each * chosen + each / 2 - 11.dp, spring(dampingRatio = 0.75f, stiffness = 350f), label = "stop")
        Box(
            Modifier.fillMaxWidth().height(22.dp).drawBehind {
                val half = each.toPx() / 2
                drawLine(p.rail, Offset(half, size.height / 2), Offset(size.width - half, size.height / 2), 3.dp.toPx())
                for (i in options.indices) {
                    val c = Offset(half + i * each.toPx(), size.height / 2)
                    drawCircle(p.bg, 8.dp.toPx(), c)
                    drawCircle(p.rail, 8.dp.toPx(), c, style = Stroke(3.dp.toPx()))
                }
            },
        )
        Box(Modifier.offset(x = at).size(22.dp).background(Color.White, CircleShape).border(4.dp, p.accentText, CircleShape))
        Row(Modifier.fillMaxWidth().padding(top = 26.dp)) {
            options.forEachIndexed { i, name ->
                val on = i == chosen
                Text(
                    name,
                    Modifier.width(each).selectable(on, role = Role.RadioButton) { onChoose(i) }.padding(vertical = 6.dp),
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
    Column {
        options.forEachIndexed { i, name ->
            val on = i == chosen
            Row(
                Modifier.fillMaxWidth().selectable(on, role = Role.RadioButton) { onChoose(i) }
                    .rail(p.rail, 11.dp, from = i > 0, to = i < options.lastIndex).height(44.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val fill by animateFloatAsState(if (on) 1f else 0f, tween(220), label = "fill")
                Canvas(Modifier.size(22.dp)) {
                    drawCircle(p.bg, 10.dp.toPx())
                    drawCircle(if (on) p.accentText else p.rail, 9.dp.toPx(), style = Stroke(3.dp.toPx()))
                    drawCircle(Color.White, 7.5.dp.toPx() * fill)
                }
                Text(name, Modifier.padding(start = 14.dp), color = if (on) p.text else p.dim, fontSize = 14.sp)
            }
        }
    }
}

/** A tappable drawn icon with a name for screen readers. */
@Composable
fun IconTap(name: String, onClick: () -> Unit, content: @Composable () -> Unit) {
    Box(
        Modifier.size(48.dp).clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = name },
        contentAlignment = Alignment.Center,
    ) { content() }
}

@Composable
fun GearIcon(colour: Color) {
    Canvas(Modifier.size(24.dp)) {
        val c = Offset(size.width / 2, size.height / 2)
        val w = 2.dp.toPx()
        drawCircle(colour, 3.5.dp.toPx(), c, style = Stroke(w))
        drawCircle(colour, 7.dp.toPx(), c, style = Stroke(w))
        for (i in 0 until 8) {
            val a = i * PI.toFloat() / 4
            val from = Offset(c.x + cos(a) * 7.dp.toPx(), c.y + sin(a) * 7.dp.toPx())
            val to = Offset(c.x + cos(a) * 10.dp.toPx(), c.y + sin(a) * 10.dp.toPx())
            drawLine(colour, from, to, 2.5.dp.toPx(), StrokeCap.Round)
        }
    }
}

@Composable
fun BackIcon(colour: Color) {
    Canvas(Modifier.size(24.dp)) {
        fun at(x: Float, y: Float) = Offset(x.dp.toPx(), y.dp.toPx())
        fun line(a: Offset, b: Offset) = drawLine(colour, a, b, 2.dp.toPx(), StrokeCap.Round)
        line(at(20f, 12f), at(5f, 12f))
        line(at(5f, 12f), at(11f, 6f))
        line(at(5f, 12f), at(11f, 18f))
    }
}

@Composable
fun PlusIcon(colour: Color) {
    Canvas(Modifier.size(16.dp)) {
        val w = 2.5.dp.toPx()
        drawLine(colour, Offset(size.width / 2, 1.dp.toPx()), Offset(size.width / 2, size.height - 1.dp.toPx()), w, StrokeCap.Round)
        drawLine(colour, Offset(1.dp.toPx(), size.height / 2), Offset(size.width - 1.dp.toPx(), size.height / 2), w, StrokeCap.Round)
    }
}

/** A row of a name and what it is. */
@Composable
fun Info(label: Int, value: String) {
    val p = LocalPalette.current
    Row(Modifier.fillMaxWidth().padding(vertical = 4.dp), horizontalArrangement = Arrangement.SpaceBetween) {
        Text(androidx.compose.ui.res.stringResource(label), color = p.dim, fontSize = 13.sp)
        Text(value, Modifier.weight(1f).padding(start = 16.dp), color = p.text, fontSize = 13.sp, textAlign = TextAlign.End)
    }
}
