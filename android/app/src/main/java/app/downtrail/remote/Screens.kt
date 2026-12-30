package app.downtrail.remote

import android.os.Build
import android.os.SystemClock
import android.text.format.DateFormat
import android.view.HapticFeedbackConstants
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.widthIn
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.util.Date
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch

/** A moment the PC named, in seconds, as the phone writes the time of day. */
@Composable
private fun timeOfDay(seconds: Long): String = DateFormat.getTimeFormat(LocalContext.current).format(Date(seconds * 1000))

fun duration(seconds: Long): String = when {
    seconds >= 3600 -> "${seconds / 3600} h ${seconds % 3600 / 60} min"
    seconds >= 60 -> "${seconds / 60} min"
    else -> "$seconds s"
}

/** The rail's centre, under the logo's, and where the words beside it begin. */
private val RAIL = 32.dp
private val TEXT = 58.dp

private fun isRunning(state: String) = state == "downloading" || state == "connecting" || state == "stopping"

@Composable
private fun stateName(state: String) = stringResource(
    when (state) {
        "connecting" -> R.string.st_connecting
        "downloading" -> R.string.st_downloading
        "stopping" -> R.string.st_stopping
        "queued" -> R.string.st_queued
        "scheduled" -> R.string.st_scheduled
        "paused" -> R.string.st_paused
        "failed" -> R.string.st_failed
        "done" -> R.string.st_done
        "missing" -> R.string.st_missing
        else -> R.string.st_ready
    },
)

@Composable
fun App(
    state: UiState,
    allowed: Allowed,
    onAllow: () -> Unit,
    onFound: (String) -> Unit,
    onAdd: (String, Long?, Boolean) -> Unit,
    onAction: (Long, String) -> Unit,
    onShare: (String?) -> Unit,
    onForget: () -> Unit,
    onTheme: (Int) -> Unit,
    onPermissions: () -> Unit,
    notify: Boolean,
    onNotify: (Boolean) -> Unit,
    onMessageShown: () -> Unit,
    onQueue: (Long, Boolean) -> Unit,
    onPause: (Int) -> Unit,
    onOpened: () -> Unit,
    onTick: (Boolean) -> Unit,
    onDrop: (String) -> Unit,
) {
    val p = LocalPalette.current
    var open by rememberSaveable { mutableStateOf<Long?>(null) }
    var settings by rememberSaveable { mutableStateOf(false) }
    var controls by rememberSaveable { mutableStateOf(false) }
    // Asked for by a notification; it shows once the list has it.
    LaunchedEffect(state.opened) {
        if (state.opened != null) {
            open = state.opened
            settings = false
            controls = false
            onOpened()
        }
    }
    Box(Modifier.fillMaxSize().background(p.bg)) {
        Column(Modifier.fillMaxSize()) {
            Header(state, onSettings = { settings = true }, onControls = { controls = true })
            AnimatedContent(
                state.pc == null, Modifier.weight(1f),
                transitionSpec = { fadeIn(tween(350, 100)) togetherWith fadeOut(tween(150)) }, label = "paired",
            ) { unpaired ->
                if (unpaired) Pairing(state.pairing, allowed.camera && !settings, onAllow, onFound)
                else Downloads(state, onOpen = { open = it }, onAdd = { onShare("") }, onResume = { onPause(0) }, onDrop = onDrop)
            }
        }
        AnimatedVisibility(
            settings,
            enter = slideInHorizontally(tween(280)) { it } + fadeIn(tween(200)),
            exit = slideOutHorizontally(tween(240)) { it } + fadeOut(tween(240)),
        ) {
            SettingsScreen(state, allowed, { settings = false }, onTheme, onTick, onPermissions, notify, onNotify) {
                settings = false
                onForget()
            }
        }
        BackHandler(settings) { settings = false }
        Message(state.message, onMessageShown, Modifier.align(Alignment.BottomCenter))
    }
    val shown = state.list?.downloads?.firstOrNull { it.id == open }
    if (shown != null) {
        Sheet(state.message, shown.name, { FileIcon(kindOf(shown.name), Color.White, 22.dp) }, { open = null }) { close ->
            Details(shown, state.list, state.live) { what ->
                onAction(shown.id, what)
                if (what == "remove") close()
            }
        }
    }
    if (controls && state.pc != null && state.list != null) {
        Sheet(state.message, stringResource(R.string.queues_title), { QueuesIcon(Color.White) }, { controls = false }) {
            Queues(state.list, state.live, onQueue, onPause)
        }
    }
    if (state.pc != null && state.shared != null) {
        Sheet(state.message, stringResource(R.string.add_title), { PlusIcon(Color.White) }, { onShare(null) }) {
            AddForm(state.shared, state, onAdd)
        }
    }
}

/** Pause everything for a while, and the queues with their switches. */
@Composable
private fun ColumnScope.Queues(list: Snapshot, live: Boolean, onQueue: (Long, Boolean) -> Unit, onPause: (Int) -> Unit) {
    val p = LocalPalette.current
    val may = live && !list.watchOnly
    if (list.watchOnly) Text(stringResource(R.string.watch_only), color = p.dim, fontSize = 13.sp)
    val until = list.pausedUntil
    Text(
        if (until != null) stringResource(R.string.paused_until, timeOfDay(until)) else stringResource(R.string.pause_all),
        Modifier.padding(top = 6.dp, bottom = 8.dp), color = p.dim, fontSize = 13.sp,
    )
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        if (until != null) {
            Press(stringResource(R.string.resume), Modifier.fillMaxWidth(), enabled = may, icon = { PlayIcon(Color.White) }) { onPause(0) }
        } else {
            listOf(30 to R.string.for_30, 60 to R.string.for_60, 120 to R.string.for_120).forEach { (minutes, name) ->
                Press(stringResource(name), Modifier.weight(1f), enabled = may, quiet = true) { onPause(minutes) }
            }
        }
    }
    Spacer(Modifier.height(10.dp))
    list.queues.forEach { q ->
        Row(Modifier.fillMaxWidth().padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(q.name, color = p.text, fontSize = 15.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(stringResource(if (q.running) R.string.queue_running else R.string.queue_stopped), color = p.dim, fontSize = 12.sp)
            }
            // Read out with its queue's name, or one "Start" sounds like the next.
            val action = stringResource(if (q.running) R.string.queue_stop else R.string.queue_start)
            Press(action, Modifier.widthIn(min = 96.dp, max = 160.dp).semantics { contentDescription = "$action, ${q.name}" }, enabled = may, quiet = true) {
                onQueue(q.id, !q.running)
            }
        }
    }
}

/** Slides up from the bottom, stays a few seconds, slides away. */
@Composable
private fun Message(message: Int?, onShown: () -> Unit, modifier: Modifier) {
    val p = LocalPalette.current
    // Kept so that it still has its words while leaving.
    var last by remember { mutableIntStateOf(R.string.added) }
    if (message != null) last = message
    LaunchedEffect(message) {
        if (message != null) {
            delay(4000)
            onShown()
        }
    }
    AnimatedVisibility(
        message != null, modifier.navigationBarsPadding().padding(12.dp).padding(bottom = 76.dp),
        enter = slideInVertically { it / 2 } + fadeIn(), exit = slideOutVertically { it / 2 } + fadeOut(),
    ) {
        Text(
            stringResource(last),
            Modifier.fillMaxWidth().background(p.surface, corner).border(2.dp, p.border, corner).padding(16.dp)
                .semantics { liveRegion = LiveRegionMode.Polite },
            color = p.text, fontSize = 14.sp,
        )
    }
}

@Composable
private fun Header(state: UiState, onSettings: () -> Unit, onControls: () -> Unit) {
    val p = LocalPalette.current
    val list = state.list
    val active = if (state.live) list?.downloads?.count { it.state == "downloading" } ?: 0 else 0
    Column(Modifier.fillMaxWidth().background(p.header).statusBarsPadding()) {
        // Taller only for large text.
        Box(Modifier.fillMaxWidth().height(IntrinsicSize.Min)) {
            Streaks(Modifier.matchParentSize(), if (state.live) list?.speed ?: 0 else 0, active, 32.dp, Color(0xFF74A9D0))
            Row(Modifier.fillMaxWidth().heightIn(min = 64.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.width(64.dp), contentAlignment = Alignment.Center) { Logo(32.dp, active > 0) }
                Box(Modifier.width(1.dp).height(64.dp).background(Color(0xFF333A46)))
                Column(Modifier.padding(start = 12.dp).weight(1f)) {
                    Text(
                        buildAnnotatedString {
                            append("Down")
                            withStyle(SpanStyle(color = Color(0xFF97B2C8))) { append("trail") }
                        },
                        color = Color.White, fontSize = 18.sp, fontWeight = FontWeight.SemiBold, fontFamily = Overpass,
                    )
                    val until = list?.pausedUntil
                    val line = when {
                        state.pc == null -> stringResource(R.string.pair_sub)
                        state.live && until != null -> stringResource(R.string.paused_header, state.pc, timeOfDay(until))
                        state.live ->stringResource(R.string.connected, state.pc)
                        else -> stringResource(R.string.away, state.pc)
                    }
                    Crossfade(line, animationSpec = tween(350), label = "status") {
                        Text(
                            it, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, color = Color(0xFFAAB2BF), fontSize = 12.sp,
                            fontFamily = Overpass, maxLines = 2, overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                if (state.pc != null && list != null) IconTap(stringResource(R.string.queues_title), onControls) { QueuesIcon(Color.White) }
                Box(Modifier.padding(end = 4.dp)) { IconTap(stringResource(R.string.settings), onSettings) { GearIcon(Color.White) } }
            }
        }
        Box(Modifier.fillMaxWidth().height(3.dp).background(p.accent))
    }
}

@Composable
private fun Pairing(busy: Boolean, camera: Boolean, onAllow: () -> Unit, onFound: (String) -> Unit) {
    val p = LocalPalette.current
    Column(Modifier.fillMaxSize().navigationBarsPadding().verticalScroll(rememberScrollState()).padding(20.dp)) {
        Text(
            stringResource(R.string.pair_title), style = androidx.compose.material3.MaterialTheme.typography.headlineMedium,
            color = p.text, fontWeight = FontWeight.SemiBold,
        )
        Spacer(Modifier.height(20.dp))
        Scanner(camera, busy, onAllow, onFound, Modifier.align(Alignment.CenterHorizontally))
        Spacer(Modifier.height(20.dp))
        listOf(R.string.step_open, R.string.step_on, R.string.step_scan).forEachIndexed { i, step ->
            Row(Modifier.rail(p.rail, 14.dp, from = i > 0, to = i < 2).padding(vertical = 10.dp)) {
                Box(Modifier.size(28.dp).background(p.bg, CircleShape).border(3.dp, p.accentText, CircleShape), contentAlignment = Alignment.Center) {
                    Text("${i + 1}", color = p.text, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                }
                Text(stringResource(step), Modifier.padding(start = 14.dp, top = 4.dp), color = p.text)
            }
        }
    }
}

@Composable
private fun Downloads(state: UiState, onOpen: (Long) -> Unit, onAdd: () -> Unit, onResume: () -> Unit, onDrop: (String) -> Unit) {
    val p = LocalPalette.current
    val context = LocalContext.current
    val list = state.list
    val all = list?.downloads.orEmpty()
    val groups = remember(all) {
        listOf(
            R.string.group_next to all.filter { it.state == "queued" || it.state == "scheduled" },
            R.string.group_now to all.filter { it.state in listOf("connecting", "downloading", "stopping", "paused") },
            R.string.group_earlier to all.filter { it.state in listOf("failed", "done", "missing", "ready") },
        ).map { (title, rows) -> title to inOrder(rows, title == R.string.group_next) }
    }
    Column(Modifier.fillMaxSize()) {
        AnimatedVisibility(!state.live, enter = expandVertically() + fadeIn(), exit = shrinkVertically() + fadeOut()) {
            // The line passes beside the card, when there is a list for it to run down to.
            val past = if (all.isEmpty()) Modifier else Modifier.rail(p.rail, RAIL)
            Column(
                Modifier.fillMaxWidth().then(past).padding(start = if (all.isEmpty()) 16.dp else TEXT, top = 16.dp, end = 16.dp, bottom = 4.dp)
                    .background(p.surface, corner).padding(14.dp),
            ) {
                val outdated = state.outdated
                Text(stringResource(outdated ?: R.string.looking), color = p.text, fontWeight = FontWeight.SemiBold)
                if (outdated == null) Text(stringResource(R.string.looking_sub), color = p.dim, fontSize = 13.sp)
                if (list != null) {
                    val time = DateFormat.getTimeFormat(context).format(Date(state.asOf))
                    Text(stringResource(R.string.as_of, time), color = p.dim, fontSize = 13.sp)
                }
            }
        }
        val until = list?.pausedUntil
        AnimatedVisibility(state.live && until != null, enter = expandVertically() + fadeIn(), exit = shrinkVertically() + fadeOut()) {
            // Kept while the card leaves.
            var last by remember { mutableStateOf(until ?: 0L) }
            if (until != null) last = until
            Row(
                Modifier.fillMaxWidth().rail(p.rail, RAIL).padding(start = TEXT, top = 12.dp, end = 16.dp, bottom = 4.dp)
                    .background(p.surface, corner).padding(start = 14.dp, end = 8.dp, top = 6.dp, bottom = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(stringResource(R.string.paused_until, timeOfDay(last)), Modifier.weight(1f), color = p.text, fontWeight = FontWeight.SemiBold)
                if (list?.watchOnly == false) Press(stringResource(R.string.resume), icon = { PlayIcon(Color.White) }, onClick = onResume)
            }
        }
        AnimatedVisibility(state.waiting.isNotEmpty(), enter = expandVertically() + fadeIn(), exit = shrinkVertically() + fadeOut()) {
            // Kept while the card leaves.
            var last by remember { mutableStateOf(state.waiting) }
            if (state.waiting.isNotEmpty()) last = state.waiting
            Column(
                Modifier.fillMaxWidth().rail(p.rail, RAIL).padding(start = TEXT, top = 12.dp, end = 16.dp, bottom = 4.dp)
                    .background(p.surface, corner).padding(start = 14.dp, top = 10.dp, bottom = 6.dp)
                    // Many of them scroll here, so the list below keeps its room.
                    .heightIn(max = 180.dp).verticalScroll(rememberScrollState()).animateContentSize(),
            ) {
                Text(stringResource(R.string.kept_title), color = p.text, fontWeight = FontWeight.SemiBold)
                last.forEach { link ->
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(link.url, Modifier.weight(1f), color = p.dim, fontSize = 13.sp, maxLines = 1, overflow = TextOverflow.MiddleEllipsis)
                        IconTap(stringResource(R.string.kept_drop, link.url), { onDrop(link.url) }) { CloseIcon(p.text) }
                    }
                }
            }
        }
        val scroll = rememberLazyListState()
        if (state.tick) Ticks(scroll)
        // The line doesn't stop at the last row: it runs on to the speed.
        val onward = Modifier.drawBehind {
            val last = scroll.layoutInfo.visibleItemsInfo.lastOrNull() ?: return@drawBehind
            val end = (last.offset + last.size).toFloat()
            if (all.isNotEmpty() && end < size.height) track(p.rail, RAIL.toPx(), end, size.height)
        }
        LazyColumn(Modifier.weight(1f).fillMaxWidth().then(onward), state = scroll) {
            if (list != null && all.isEmpty()) item(key = "empty") { Empty(Modifier.animateItem()) }
            var ahead = false
            for ((title, rows) in groups) {
                if (rows.isEmpty()) continue
                val next = title == R.string.group_next
                val above = ahead
                ahead = next
                item(key = "group-$title") {
                    Row(
                        Modifier.animateItem().fillMaxWidth()
                            // The group's own stop, level with its name. What waits is dashed.
                            .drawBehind {
                                val x = RAIL.toPx()
                                val stop = (size.height + 10.dp.toPx()) / 2
                                track(p.rail, x, 0f, stop, above)
                                track(p.rail, x, stop, size.height, next)
                                drawCircle(p.bg, 7.dp.toPx(), Offset(x, stop))
                                drawCircle(if (title == R.string.group_now) p.accent else p.faint, 4.5.dp.toPx(), Offset(x, stop))
                            }
                            .padding(start = TEXT, end = 12.dp, top = 14.dp, bottom = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(stringResource(title), Modifier.semantics { heading() }, color = p.text, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        Box(Modifier.padding(start = 10.dp).weight(1f).height(2.dp).background(p.border))
                    }
                }
                items(rows, key = { it.id }, contentType = { "download" }) { d ->
                    DownloadRow(d, state.live, next, Modifier.animateItem(), onOpen)
                }
            }
        }
        Box(Modifier.fillMaxWidth().height(1.dp).background(p.border))
        Row(
            Modifier.fillMaxWidth().navigationBarsPadding()
                .drawBehind { if (all.isNotEmpty()) track(p.rail, RAIL.toPx(), -1.dp.toPx(), size.height / 2) }
                .padding(start = RAIL - 10.dp, end = 16.dp, top = 10.dp, bottom = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Terminus()
            Column(Modifier.padding(start = TEXT - RAIL - 10.dp).weight(1f)) {
                Speed(if (state.live) list?.speed ?: 0 else null)
                // Numbers from before the PC went away are not repeated here.
                if (state.live) {
                    val free = list?.free?.let { ", " + stringResource(R.string.free, size(it)) }.orEmpty()
                    Text(stringResource(R.string.summary, all.count { it.state == "downloading" }) + free, color = p.dim, fontSize = 12.sp)
                }
            }
            if (list?.watchOnly == true) Text(stringResource(R.string.watching_only), color = p.dim, fontSize = 13.sp)
            else Press(stringResource(R.string.add), icon = { PlusIcon(Color.White) }, onClick = onAdd)
        }
    }
}

/**
 * The faintest tap the phone has, each time another row reaches the top. Only while the list
 * is being scrolled, not when rows come and go. Android leaves it out if touch vibration is off.
 */
@Composable
private fun Ticks(scroll: LazyListState) {
    val view = LocalView.current
    LaunchedEffect(scroll, view) {
        val gap = TickGap()
        val kind = if (Build.VERSION.SDK_INT >= 34) HapticFeedbackConstants.SEGMENT_FREQUENT_TICK
        else HapticFeedbackConstants.CLOCK_TICK
        snapshotFlow { scroll.firstVisibleItemIndex }.drop(1).collect {
            if (scroll.isScrollInProgress && gap.due(SystemClock.uptimeMillis())) view.performHapticFeedback(kind)
        }
    }
}

/**
 * The figure runs to its new value instead of jumping. On its own, so that only these words
 * are composed again while it runs, not the list above them.
 */
@Composable
private fun Speed(speed: Long?) {
    val rate by animateFloatAsState((speed ?: 0).toFloat(), tween(400), label = "speed")
    val words = if (speed != null) size(rate.toLong().coerceAtLeast(0)) + "/s" else stringResource(R.string.not_connected)
    Text(words, color = LocalPalette.current.text, fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
}

/** Where the line ends, beside the speed it leads to. */
@Composable
private fun Terminus() {
    val p = LocalPalette.current
    Canvas(Modifier.size(20.dp)) {
        val c = Offset(size.width / 2, size.height / 2)
        drawCircle(p.bg, size.width / 2, c)
        drawCircle(p.rail, size.width / 2 - 1.dp.toPx(), c, style = Stroke(2.dp.toPx()))
        fun at(x: Float, y: Float) = Offset(x.dp.toPx(), y.dp.toPx())
        fun stroke(a: Offset, b: Offset) = drawLine(p.dim, a, b, 2.dp.toPx(), StrokeCap.Square)
        stroke(at(10f, 6f), at(10f, 13f))
        stroke(at(7f, 10.5f), at(10f, 13.5f))
        stroke(at(13f, 10.5f), at(10f, 13.5f))
    }
}

/** Nothing listed: a stop waiting at the end of the line. */
@Composable
private fun Empty(modifier: Modifier) {
    val p = LocalPalette.current
    Column(modifier.fillMaxWidth().padding(top = 56.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Box(Modifier.width(2.dp).height(44.dp).background(p.rail))
        Mark("downloading")
        Text(stringResource(R.string.empty), Modifier.padding(top = 20.dp), color = p.dim)
    }
}

@Composable
private fun DownloadRow(d: Download, live: Boolean, ahead: Boolean, modifier: Modifier, onOpen: (Long) -> Unit) {
    val p = LocalPalette.current
    val running = isRunning(d.state)
    // A download seen finishing gets its moment; one already done does not.
    var was by remember { mutableStateOf(d.state) }
    val finish = remember { Animatable(0f) }
    var finishing by remember { mutableStateOf(false) }
    LaunchedEffect(d.state) {
        val landed = isRunning(was) && d.state == "done"
        was = d.state
        if (landed) {
            finishing = true
            finish.snapTo(0f)
            finish.animateTo(1f, tween(1400))
        }
        finishing = false
    }
    // What the drawings show and the words don't: the state and how far it is.
    val spoken = if (running || d.state == "failed") {
        listOfNotNull(stateName(d.state), d.progress?.takeIf { running }?.let { "${(it * 100).toInt()}%" }).joinToString(", ")
    } else null
    Row(
        modifier.fillMaxWidth().clickable { onOpen(d.id) }.semantics { if (spoken != null) stateDescription = spoken }
            .rail(p.rail, RAIL, dashed = ahead)
            .padding(start = RAIL - 14.dp, end = 16.dp, top = 10.dp, bottom = 10.dp),
    ) {
        // Away, the drawings fade and the words stay readable.
        Crossfade(d.state, animationSpec = tween(300), label = "mark") { Mark(it, faded = !live) }
        FileSign(d.name, Modifier.padding(start = 10.dp).alpha(if (live) 1f else 0.6f))
        // Resizing clips, so only the words and bar do it: the mark's ring reaches outside.
        Column(Modifier.padding(start = 10.dp).weight(1f).animateContentSize(tween(300))) {
            Text(d.name, color = p.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, fontSize = 15.sp)
            val detail = when {
                running && !live && d.size != null -> stringResource(R.string.of_size, size(d.done), size(d.size))
                running && !live -> size(d.done)
                d.state == "connecting" -> stateName(d.state)
                running && d.size != null -> stringResource(R.string.of_size, size(d.done), size(d.size)) + ", " + size(d.speed) + "/s"
                running -> size(d.done) + ", " + size(d.speed) + "/s"
                d.state == "failed" -> d.error ?: stateName(d.state)
                d.state == "done" && d.size != null -> stateName(d.state) + ", " + size(d.size)
                else -> stateName(d.state)
            }
            Row {
                Text(detail, Modifier.weight(1f), color = p.dim, fontSize = 12.sp, maxLines = 2, overflow = TextOverflow.Ellipsis)
                val right = when {
                    running -> d.eta?.takeIf { live }?.let(::duration)
                    d.state == "paused" -> d.progress?.let { "${(it * 100).toInt()}%" }
                    else -> null
                }
                if (right != null) Text(right, color = p.dim, fontSize = 12.sp)
            }
            if (running || d.state == "paused") Bar(d, Modifier.padding(top = 4.dp).alpha(if (live) 1f else 0.5f), live)
            else if (finishing) Finish(finish.value, Modifier.padding(top = 4.dp))
        }
    }
}

/**
 * The desktop's dialog as a sheet: a dark station-sign header (pictogram cell, title, close
 * cell, route stripe) over the content. It opens at its full height, so nothing at its foot is
 * left to be dragged up.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Sheet(
    message: Int?,
    title: String,
    pictogram: @Composable () -> Unit,
    onClose: () -> Unit,
    content: @Composable ColumnScope.(close: () -> Unit) -> Unit,
) {
    val p = LocalPalette.current
    val sheet = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val scope = rememberCoroutineScope()
    val close: () -> Unit = { scope.launch { sheet.hide() }.invokeOnCompletion { onClose() } }
    ModalBottomSheet(
        onDismissRequest = onClose, sheetState = sheet, containerColor = p.surface, dragHandle = null,
        shape = RoundedCornerShape(topStart = 6.dp, topEnd = 6.dp),
    ) {
        Column(Modifier.fillMaxWidth().background(p.header)) {
            Row(Modifier.fillMaxWidth().heightIn(min = 56.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.width(56.dp), contentAlignment = Alignment.Center) { pictogram() }
                Box(Modifier.width(1.dp).height(56.dp).background(Color(0xFF333A46)))
                Text(
                    title, Modifier.weight(1f).padding(horizontal = 12.dp, vertical = 8.dp).semantics { heading() }, color = Color.White,
                    fontSize = 16.sp, fontWeight = FontWeight.SemiBold, maxLines = 2, overflow = TextOverflow.Ellipsis,
                )
                Box(Modifier.padding(end = 4.dp)) { IconTap(stringResource(R.string.close), close) { CloseIcon(Color.White) } }
            }
            Box(Modifier.fillMaxWidth().height(3.dp).background(p.accent))
        }
        Column(
            Modifier.fillMaxWidth().weight(1f, fill = false).imePadding().verticalScroll(rememberScrollState())
                .navigationBarsPadding().padding(start = 20.dp, end = 20.dp, top = 14.dp, bottom = 16.dp),
        ) {
            content(close)
            // The bar at the foot of the screen is behind the sheet, so it is said here too.
            var last by remember { mutableIntStateOf(R.string.failed_command) }
            if (message != null) last = message
            AnimatedVisibility(message != null) {
                Text(
                    stringResource(last), Modifier.padding(top = 12.dp).semantics { liveRegion = LiveRegionMode.Polite },
                    color = p.text, fontSize = 13.sp, fontWeight = FontWeight.SemiBold,
                )
            }
        }
    }
}

@Composable
fun ColumnScope.Details(d: Download, list: Snapshot, live: Boolean, onAction: (String) -> Unit) {
    val p = LocalPalette.current
    Text(d.error ?: stateName(d.state), color = if (d.state == "failed") p.danger else p.dim, fontSize = 13.sp)
    Spacer(Modifier.height(14.dp))
    Row(verticalAlignment = Alignment.Bottom) {
        d.progress?.let { Percent(it) }
        Spacer(Modifier.weight(1f))
        d.eta?.takeIf { live }?.let { Text(stringResource(R.string.time_left, duration(it)), color = p.dim, fontSize = 13.sp) }
    }
    Bar(d, Modifier.padding(top = 4.dp), live)
    AnimatedVisibility(d.parts.isNotEmpty()) { PartsMap(d.parts, Modifier.padding(top = 8.dp), live) }
    Spacer(Modifier.height(12.dp))
    if (live && d.state == "downloading") Info(R.string.speed, size(d.speed) + "/s")
    d.size?.let { Info(R.string.size, size(it)) }
    list.queues.firstOrNull { it.id == d.queue }?.let { Info(R.string.queue, it.name) }
    Info(R.string.folder, d.folder)
    Info(R.string.from, d.from)
    Info(R.string.connections, d.connections.toString())
    Spacer(Modifier.height(16.dp))
    if (list.watchOnly) {
        Text(stringResource(R.string.watch_only), color = p.dim, fontSize = 13.sp)
        return
    }
    // Remove asks once more.
    var sure by remember(d.id) { mutableStateOf(false) }
    LaunchedEffect(sure) {
        if (sure) {
            delay(4000)
            sure = false
        }
    }
    val main = when (d.state) {
        "downloading", "connecting", "queued", "scheduled" -> R.string.pause to "pause"
        "paused", "ready" -> R.string.resume to "resume"
        "failed" -> R.string.retry to "retry"
        else -> null
    }
    Row(Modifier.animateContentSize(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        if (main != null) {
            val icon: @Composable () -> Unit = {
                when (main.second) {
                    "pause" -> PauseIcon(Color.White)
                    "resume" -> PlayIcon(Color.White)
                    else -> RetryIcon(Color.White)
                }
            }
            Press(stringResource(main.first), Modifier.weight(1f), enabled = live, icon = icon) { onAction(main.second) }
        }
        Press(
            stringResource(if (sure) R.string.remove_sure else R.string.remove), Modifier.weight(1f),
            enabled = live, quiet = !sure, icon = { BinIcon(if (sure) Color.White else p.text) },
        ) {
            if (sure) onAction("remove") else sure = true
        }
    }
    Text(stringResource(R.string.remove_note), Modifier.padding(top = 10.dp), color = p.dim, fontSize = 12.sp)
}

/** Counts up to where the download is. On its own for the same reason as [Speed]. */
@Composable
private fun Percent(progress: Float) {
    val percent by animateFloatAsState(progress * 100, tween(500), label = "percent")
    Text("${percent.toInt()}%", color = LocalPalette.current.text, fontSize = 30.sp, fontWeight = FontWeight.SemiBold)
}

@Composable
fun AddForm(shared: String, state: UiState, onAdd: (String, Long?, Boolean) -> Unit) {
    val p = LocalPalette.current
    var link by rememberSaveable(shared) { mutableStateOf(shared) }
    var later by rememberSaveable { mutableStateOf(false) }
    // By its number, not its place: the queues may change while the form is open.
    var queue by rememberSaveable { mutableStateOf<Long?>(null) }
    val queues = state.list?.queues.orEmpty()
    val chosen = queues.indexOfFirst { it.id == queue }.coerceAtLeast(0)
    val watchOnly = state.list?.watchOnly == true
    Field(stringResource(R.string.link), link, { link = it })
    Text(stringResource(R.string.start), Modifier.padding(top = 14.dp, bottom = 6.dp), color = p.dim, fontSize = 13.sp)
    StopChoice(listOf(stringResource(R.string.start_now), stringResource(R.string.start_later)), if (later) 1 else 0, { later = it == 1 })
    // A queue only matters for one that waits.
    AnimatedVisibility(later && queues.size > 1) {
        Column {
            Text(stringResource(R.string.queue), Modifier.padding(top = 14.dp, bottom = 2.dp), color = p.dim, fontSize = 13.sp)
            StopList(queues.map { it.name }, chosen) { queue = queues[it].id }
        }
    }
    Spacer(Modifier.height(18.dp))
    val ready = !state.sending && !watchOnly && firstLink(link) != null
    Press(
        stringResource(if (state.sending) R.string.sending else if (state.live) R.string.download_on_pc else R.string.keep_for_pc), Modifier.fillMaxWidth(),
        enabled = ready, icon = { DownIcon(Color.White) },
    ) {
        onAdd(firstLink(link)!!, queues.getOrNull(chosen)?.id.takeIf { later }, later)
    }
    Text(
        if (watchOnly) stringResource(R.string.watch_only) else stringResource(R.string.saved_there, state.pc.orEmpty()),
        Modifier.padding(top = 10.dp), color = p.dim, fontSize = 12.sp,
    )
}
