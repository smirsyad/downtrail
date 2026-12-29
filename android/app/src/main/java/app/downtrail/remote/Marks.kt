package app.downtrail.remote

// The drawn parts: the wordmark's motion (ported from src/ui/widgets.rs), progress bars and
// the round marks on the rail. All of it holds still when Android's animations are off.

import android.provider.Settings
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin
import kotlin.random.Random

/** Whether the phone has animations turned off. */
@Composable
private fun still(): Boolean {
    val context = LocalContext.current
    return Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
}

/** Seconds since the drawing appeared, or a constant 0 while nothing should move. */
@Composable
fun clock(running: Boolean): State<Float> {
    val still = still()
    val time = remember { mutableFloatStateOf(0f) }
    LaunchedEffect(running, still) {
        if (!running || still) {
            time.floatValue = 0f
            return@LaunchedEffect
        }
        val from = withFrameNanos { it }
        while (true) withFrameNanos { time.floatValue = (it - from) / 1e9f }
    }
    return time
}

/** The logo; while [busy] the arrow leaves through the platform and the next one lands. */
@Composable
fun Logo(size: Dp, busy: Boolean) {
    val still = still()
    // How far through the 3.6 s drop. A drop that has started is finished, never cut.
    val phase = remember { mutableFloatStateOf(0f) }
    LaunchedEffect(busy, still) {
        if (still || (!busy && phase.floatValue < 0.55f)) {
            phase.floatValue = 0f
            return@LaunchedEffect
        }
        var last = withFrameNanos { it }
        while (busy || phase.floatValue > 0f) {
            withFrameNanos {
                val next = phase.floatValue + (it - last) / 3.6e9f
                last = it
                phase.floatValue = if (next < 1f) next else if (busy) next % 1f else 0f
            }
        }
    }
    Canvas(Modifier.size(size)) {
        val u = phase.floatValue
        var arrow = 0f
        var platform = 0f
        if (u >= 0.55f && u < 0.7f) arrow = 300f * ((u - 0.55f) / 0.15f).pow(3)
        else if (u >= 0.7f && u < 0.9f) arrow = -340f * (1f - (u - 0.7f) / 0.2f).pow(3)
        else if (u >= 0.9f) platform = 14f * sin((u - 0.9f) / 0.1f * PI.toFloat())
        scale(this.size.width / 512f, Offset.Zero) {
            drawRoundRect(Color(0xFF2F7DBF), Offset(16f, 16f), Size(480f, 480f), CornerRadius(80f))
            clipRect(16f, 16f, 496f, 496f) {
                translate(top = arrow + platform) {
                    drawRect(Color.White, Offset(224f, 92f), Size(64f, 198f))
                    drawPath(
                        Path().apply {
                            moveTo(172.6f, 179.4f); lineTo(256f, 262.7f); lineTo(339.4f, 179.4f)
                            lineTo(384.6f, 224.6f); lineTo(256f, 353.3f); lineTo(127.4f, 224.6f); close()
                        },
                        Color.White,
                    )
                }
                translate(top = platform) { drawRect(Color.White, Offset(128f, 376f), Size(256f, 48f)) }
            }
        }
    }
}

private class Star(var angle: Float, var d: Float, var size: Float, var z: Float) {
    fun reset(near: Boolean) {
        angle = (Random.nextFloat() - 0.5f) * 1.3f
        d = if (near) 0.02f + Random.nextFloat() * 0.08f else 0.05f + Random.nextFloat() * 0.7f
        size = 0.8f + Random.nextFloat() * 0.4f
        z = Random.nextFloat().pow(1.3f)
    }
}

/** Streaks fanning out of the logo, faster with the speed and more of them with more downloads. */
@Composable
fun Streaks(modifier: Modifier, speed: Long, downloads: Int, from: Dp, tint: Color) {
    // They fade in and out rather than appear and vanish.
    val fade = animateFloatAsState(if (downloads > 0) 1f else 0f, tween(700), label = "streaks")
    val shown by fade
    // Composed again only when the streaks start or stop, not at each step of the fade.
    val fading by remember { derivedStateOf { shown > 0f } }
    val busy = downloads > 0 || fading
    val pace by animateFloatAsState(0.4f + 0.6f * (1f - exp(-speed / 6_000_000f)), tween(900), label = "warp")
    val time = clock(busy)
    val stars = remember { List(44) { Star(0f, 0f, 1f, 0f).apply { reset(false) } } }
    val last = remember { floatArrayOf(0f) }
    Canvas(modifier) {
        val t = time.value
        if (!busy || t == 0f) return@Canvas
        val dt = (t - last[0]).coerceIn(0f, 0.05f)
        last[0] = t
        val warp = pace
        val x0 = from.toPx()
        val reach = max(size.width - x0, 40.dp.toPx())
        val spread = 30.dp.toPx()
        // By index: a new list on every frame would be work for the collector.
        for (i in 0 until min(24 + downloads * 2, stars.size)) {
            val s = stars[i]
            s.d += (0.12f + 1.6f * warp) * dt * (0.25f + s.d) * s.size * (0.35f + 1.3f * s.z)
            val dx = cos(s.angle * 0.4f)
            val dy = sin(s.angle * 0.4f)
            val head = Offset(x0 + dx * s.d * reach, size.height / 2 + s.angle / 1.3f * spread + dy * s.d * reach)
            if (s.d > 1f || head.y < 0 || head.y > size.height) {
                s.reset(true)
                continue
            }
            val length = (2f + 26f * warp) * (s.d + 0.15f) * s.size * (0.35f + 1.15f * s.z) * density
            val width = (0.6f + 1.7f * s.z) * s.size * (0.7f + 0.6f * s.d) * density
            val alpha = min(min(s.d * 12f, 1f) * (0.34f + 0.71f * s.z), 0.85f) * shown
            val colour = lerp(tint, Color(0xFF96A0BE), 0.45f * (1f - s.z))
            val tail = Offset(head.x - dx * length, head.y - dy * length)
            val glow = ((s.z - 0.6f) / 0.4f).coerceIn(0f, 1f)
            if (glow > 0f) drawLine(colour.copy(alpha = alpha * 0.3f * glow), tail, head, width * 3f, StrokeCap.Round)
            drawLine(colour.copy(alpha = alpha), tail, head, width, StrokeCap.Round)
        }
    }
}

/**
 * A row's bar. Connecting is a thin line with a signal travelling to its stop, which swells
 * into the bar; then chevrons while it downloads, an outline when paused, red when failed.
 */
@Composable
fun Bar(download: Download, modifier: Modifier = Modifier, moving: Boolean = true) {
    val p = LocalPalette.current
    val state = download.state
    val running = moving && (state == "downloading" || state == "connecting" || state == "stopping")
    val connecting = state == "connecting"
    val time = clock(running)
    // The PC speaks about once a second; the bar glides between what it says.
    val part by animateFloatAsState(download.progress ?: 0f, tween(1000, easing = LinearEasing), label = "part")
    val thick by animateDpAsState(if (connecting) 2.dp else 6.dp, tween(450), label = "thick")
    val fill by animateColorAsState(
        when (state) {
            "paused" -> p.warning.copy(alpha = 0.45f)
            "failed" -> p.danger.copy(alpha = 0.6f)
            else -> p.accent
        },
        tween(350), label = "fill",
    )
    val edge by animateColorAsState(p.warning.copy(alpha = if (state == "paused") 1f else 0f), tween(350), label = "edge")
    // Distance the chevrons have run, kept so a change of speed doesn't make them jump.
    val run = remember { floatArrayOf(0f, 0f) }
    Canvas(modifier.fillMaxWidth().height(10.dp)) {
        val h = thick.toPx()
        val top = (size.height - h) / 2
        val radius = CornerRadius(2.dp.toPx())
        val t = time.value
        drawRoundRect(p.track, Offset(0f, top), Size(size.width, h), radius)
        if (connecting) {
            val stop = Offset(size.width - 5.dp.toPx(), size.height / 2)
            if (t > 0f) {
                val u = 0.5f - 0.5f * cos(t * PI.toFloat() / 1.5f)
                val w = (6f + 30f * sin(u * PI.toFloat())).dp.toPx()
                drawRoundRect(p.accentText, Offset(u * (size.width - w - 10.dp.toPx()), size.height / 2 - 2.dp.toPx()), Size(w, 4.dp.toPx()), radius)
            }
            drawCircle(p.bg, 4.dp.toPx(), stop)
            drawCircle(p.rail, 4.dp.toPx(), stop, style = Stroke(2.dp.toPx()))
            return@Canvas
        }
        // With no size to measure against, a stretch slides along.
        val unknown = download.progress == null && running
        val width = size.width * (if (unknown) 0.25f else part)
        val left = if (unknown) (size.width - width) * (0.5f - 0.5f * cos(t * 2f)) else 0f
        drawRoundRect(fill, Offset(left, top), Size(width, h), radius)
        // Inset by half its width, or the row's resize clip shaves it.
        val half = 0.5.dp.toPx()
        if (edge.alpha > 0f) drawRoundRect(edge, Offset(half, top), Size(size.width - half * 2, h), radius, style = Stroke(1.dp.toPx()))
        if (!running) return@Canvas
        val step = 18.dp.toPx()
        // Quicker with the speed.
        val pace = 12.dp.toPx() + 36.dp.toPx() * (1f - exp(-download.speed / 6_000_000f))
        run[0] = (run[0] + (t - run[1]).coerceIn(0f, 0.05f) * pace) % step
        run[1] = t
        clipRect(left, top, left + width, top + h) {
            var x = left - step + run[0]
            while (x < left + width) {
                val point = Offset(x + 2.dp.toPx(), size.height / 2)
                drawLine(p.header, Offset(x, top + 1.dp.toPx()), point, 1.5.dp.toPx())
                drawLine(p.header, point, Offset(x, top + h - 1.dp.toPx()), 1.5.dp.toPx())
                x += step
            }
        }
    }
}

/** A download that just finished: the full bar, and a green outline leaving it. [t] runs 0 to 1. */
@Composable
fun Finish(t: Float, modifier: Modifier = Modifier) {
    val p = LocalPalette.current
    Canvas(modifier.fillMaxWidth().height(10.dp)) {
        val h = 6.dp.toPx()
        val top = (size.height - h) / 2
        val radius = CornerRadius(2.dp.toPx())
        val fade = (1f - (t - 0.5f) * 2f).coerceIn(0f, 1f)
        drawRoundRect(p.accent.copy(alpha = fade), Offset(0f, top), Size(size.width, h), radius)
        val out = 6.dp.toPx() * t
        drawRoundRect(
            p.success.copy(alpha = 1f - t), Offset(-out / 2, top - out), Size(size.width + out, h + out * 2),
            radius, style = Stroke(1.5.dp.toPx()),
        )
    }
}

/** The desktop's parts map: one line, a tick at each part's edge, a stop at each live head. */
@Composable
fun PartsMap(parts: List<Float>, modifier: Modifier = Modifier, moving: Boolean = true) {
    val p = LocalPalette.current
    val time = clock(moving && parts.any { it < 1f })
    // Read only while drawing: a moving head redraws the map and composes nothing.
    val heads = parts.mapIndexed { i, f ->
        key(i) { animateFloatAsState(f, tween(1000, easing = LinearEasing), label = "head") }
    }
    Canvas(modifier.fillMaxWidth().height(16.dp)) {
        val glide = heads.map { it.value }
        val mid = size.height / 2
        val line = 4.dp.toPx()
        val each = size.width / glide.size
        val radius = CornerRadius(2.dp.toPx())
        drawRoundRect(p.track, Offset(0f, mid - line / 2), Size(size.width, line), radius)
        glide.forEachIndexed { i, f -> drawRect(p.accent, Offset(i * each, mid - line / 2), Size(each * f, line)) }
        if (each >= 24.dp.toPx()) {
            for (i in 0..glide.size) {
                val x = (i * each).coerceIn(1.dp.toPx(), size.width - 1.dp.toPx())
                drawRect(p.bg, Offset(x - 2.dp.toPx(), mid - 6.dp.toPx()), Size(4.dp.toPx(), 12.dp.toPx()))
                drawRect(p.faint, Offset(x - 1.dp.toPx(), mid - 6.dp.toPx()), Size(2.dp.toPx(), 12.dp.toPx()))
            }
        }
        glide.forEachIndexed { i, f ->
            if (f >= 1f) return@forEachIndexed
            val head = Offset(i * each + each * f, mid)
            ring(p.accent, head, ((time.value + i * 0.3f) % 2.8f) / 2.8f, time.value > 0f)
            drawCircle(p.accent, 5.dp.toPx(), head)
        }
    }
}

private fun DrawScope.ring(colour: Color, at: Offset, t: Float, moving: Boolean) {
    if (!moving) return
    val out = 1f - (1f - t).pow(3)
    drawCircle(colour.copy(alpha = 0.32f * (1f - t) * min(t * 6f, 1f)), (5f + 4f * out).dp.toPx(), at, style = Stroke(1.5.dp.toPx()))
}

/** The round mark beside a row, on the rail. A running one dips its arrow and sends out a ring. */
@Composable
fun Mark(state: String, faded: Boolean = false, modifier: Modifier = Modifier) {
    val p = LocalPalette.current
    val running = state == "downloading" || state == "connecting" || state == "stopping"
    val time = clock(running && !faded)
    Canvas(modifier.size(28.dp)) {
        val c = Offset(size.width / 2, size.height / 2)
        val r = size.width / 2 - 2.dp.toPx()
        val w = 2.dp.toPx()
        val t = time.value
        fun at(x: Float, y: Float) = Offset(x.dp.toPx(), y.dp.toPx())
        fun stroke(colour: Color, a: Offset, b: Offset) = drawLine(colour, a, b, w, StrokeCap.Square)
        if (t > 0f) {
            val u = (t % 1.6f) / 1.6f
            val out = 1f - (1f - u) * (1f - u)
            drawCircle(p.accentText.copy(alpha = 0.7f * (1f - u)), r * (1f + 0.55f * out), c, style = Stroke(1.5.dp.toPx()))
        }
        drawCircle(p.bg, size.width / 2, c)
        when (state) {
            "downloading", "connecting", "stopping" -> {
                drawCircle(p.accent, r, c)
                drawCircle(p.accentText, r, c, style = Stroke(w))
                val dip = if (t > 0f) 0.25f - 1.25f * cos(t * PI.toFloat() / 0.9f) else 0f
                translate(top = dip.dp.toPx()) {
                    stroke(Color.White, at(14f, 9f), at(14f, 18f))
                    stroke(Color.White, at(10f, 14.5f), at(14f, 18.5f))
                    stroke(Color.White, at(18f, 14.5f), at(14f, 18.5f))
                }
            }
            "paused" -> {
                drawCircle(p.warning, r, c, style = Stroke(w))
                stroke(p.warning, at(11.5f, 10.5f), at(11.5f, 17.5f))
                stroke(p.warning, at(16.5f, 10.5f), at(16.5f, 17.5f))
            }
            "failed", "missing" -> {
                val colour = if (state == "failed") p.danger else p.warning
                drawCircle(colour, r, c, style = Stroke(w))
                stroke(colour, at(11f, 11f), at(17f, 17f))
                stroke(colour, at(17f, 11f), at(11f, 17f))
            }
            "done" -> {
                drawCircle(p.success.copy(alpha = 0.22f), r + w / 2, c)
                stroke(p.success, at(10f, 14.5f), at(13f, 17.5f))
                stroke(p.success, at(13f, 17.5f), at(18.5f, 11f))
            }
            else -> {
                drawCircle(p.faint, r, c, style = Stroke(w))
                stroke(p.faint, at(14f, 10f), at(14f, 14f))
                stroke(p.faint, at(14f, 14f), at(17f, 15.5f))
            }
        }
        // A veil, not transparency: the rail must not show through.
        if (faded) drawCircle(p.bg.copy(alpha = 0.5f), size.width / 2, c)
    }
}
