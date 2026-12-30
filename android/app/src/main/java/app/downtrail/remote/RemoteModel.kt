package app.downtrail.remote

import android.app.Application
import android.app.NotificationManager
import android.content.Context
import android.os.Build
import android.os.SystemClock
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

data class UiState(
    val pc: String? = null,
    val list: Snapshot? = null,
    /** The list is coming in now; else it is the last one seen. */
    val live: Boolean = false,
    /** When the PC was last heard. */
    val asOf: Long = 0,
    val pairing: Boolean = false,
    /** A string resource to say once. */
    val message: Int? = null,
    /** A link shared to the app, waiting to be sent. */
    val shared: String? = null,
    /** The link is on its way to the PC. */
    val sending: Boolean = false,
    /** 0 follows the phone, 1 is Graphite, 2 is Daylight. */
    val theme: Int = 0,
    /** Where the PC last answered. */
    val address: String? = null,
    /** One side is older than the other: a string resource that says which to update. */
    val outdated: Int? = null,
    /** A download a notification asked to see. */
    val opened: Long? = null,
    /** A faint tap for each row the list scrolls past. */
    val tick: Boolean = true,
    /** Links kept for when the PC answers. */
    val waiting: List<Waiting> = emptyList(),
)

/** Which side to update, for a PC that speaks another version. */
fun updateWho(pcNewer: Boolean) = if (pcNewer) R.string.update_phone else R.string.update_pc

/** What a refused command means, to say to the user. */
fun why(e: Refused): Int {
    val said = e.message.orEmpty()
    return when {
        said.endsWith("on your PC") -> R.string.update_pc
        said.endsWith("on your phone") -> R.string.update_phone
        e.status == 403 -> R.string.watch_only
        e.status == 409 -> R.string.already
        e.status == 400 -> R.string.not_a_link
        else -> R.string.failed_command
    }
}

/** What to say when the PC won't pair. */
fun pairRefusal(e: Refused): Int {
    val why = why(e)
    return when {
        why == R.string.update_pc || why == R.string.update_phone -> why
        e.status == 409 -> R.string.too_many_phones
        else -> R.string.code_refused
    }
}

/** A busy PC, or one with no room for another phone, may take the same code a little later. */
fun codeStillGood(e: Refused) = e.status == 429 || e.status == 409

class RemoteModel(app: Application) : AndroidViewModel(app) {
    private val store = Store(app)
    private var paired = store.load()
    private var client = paired?.let(::clientFor)
    private var watching: Job? = null
    private val spent = SpentCodes()

    /** The newest list and when the PC was last heard, for [keep]. */
    @Volatile
    private var latest: String? = null

    @Volatile
    private var heardAt = 0L

    /** Choices about the app itself; unpairing leaves them. */
    private val choices = app.getSharedPreferences("app", Context.MODE_PRIVATE)

    val state = MutableStateFlow(
        store.lastList().let {
            UiState(
                pc = paired?.pc, list = it?.first, asOf = it?.second ?: 0,
                theme = choices.getInt("theme", 0), tick = choices.getBoolean("tick", true), waiting = store.waiting(),
            )
        },
    )

    fun theme(chosen: Int) {
        choices.edit().putInt("theme", chosen).apply()
        state.update { it.copy(theme = chosen) }
    }

    fun tick(on: Boolean) {
        choices.edit().putBoolean("tick", on).apply()
        state.update { it.copy(tick = on) }
    }

    private fun clientFor(p: Paired) = Client(p.hosts, p.port, p.fingerprint, p.token)

    fun say(message: Int?) = state.update { it.copy(message = message) }

    fun share(link: String?) = state.update { it.copy(shared = link) }

    fun show(download: Long?) = state.update { it.copy(opened = download) }

    fun scanned(text: String) {
        if (spent.skip(text, SystemClock.elapsedRealtime())) return
        val version = PairLink.version(text)
        if (version != null && version != PROTOCOL) return say(updateWho(version > PROTOCOL))
        val link = PairLink.parse(text) ?: return say(R.string.bad_code)
        state.update { it.copy(pairing = true, message = null) }
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val token = Client(link.hosts, link.port, link.fingerprint, null).pair(link.code, Build.MODEL)
                val p = Paired(link.hosts, link.port, link.fingerprint, link.pc, token)
                store.save(p)
                paired = p
                client = clientFor(p)
                state.update { UiState(pc = p.pc, shared = it.shared, theme = it.theme, tick = it.tick) }
                start()
            } catch (e: Refused) {
                // Before the camera comes back and reads it once more.
                if (codeStillGood(e)) spent.unanswered(text, SystemClock.elapsedRealtime()) else spent.refused(text)
                state.update { it.copy(pairing = false, message = pairRefusal(e)) }
            } catch (e: IOException) {
                spent.unanswered(text, SystemClock.elapsedRealtime())
                state.update { it.copy(pairing = false, message = R.string.unreachable) }
            }
        }
    }

    /** Follows the PC's list while the app is on screen. */
    fun start() {
        val pc = client ?: return
        watching?.cancel()
        watching = viewModelScope.launch(Dispatchers.IO) {
            var looked: Looked? = null
            while (isActive && client === pc) {
                var heard = false
                try {
                    var saved = 0L
                    pc.events(onHeard = { heardAt = System.currentTimeMillis() }) { text ->
                        if (!isActive) return@events
                        val list = try {
                            Snapshot.parse(text)
                        } catch (e: OtherVersion) {
                            heard = true
                            state.update { it.copy(live = false, outdated = updateWho(e.pcNewer)) }
                            return@events
                        } catch (e: Exception) {
                            return@events
                        }
                        val now = System.currentTimeMillis()
                        heard = true
                        latest = text
                        val first = !state.value.live
                        state.update { it.copy(list = list, live = true, asOf = now, address = pc.address, outdated = null) }
                        // The PC is back: what was kept for it goes now.
                        if (first) sendKept(pc)
                        // Kept for while the PC is away; not on every tick.
                        if (now - saved > 5000) {
                            store.saveList(text, now)
                            saved = now
                        }
                    }
                } catch (e: Refused) {
                    if (e.status == 401) return@launch unpair(R.string.unpaired)
                } catch (e: IOException) {
                    // Asleep or away: try again shortly.
                }
                keep(pc)
                if (isActive) {
                    state.update { it.copy(live = false) }
                    // Nothing came at all: the router may have given the PC a new address.
                    if (!heard) looked = lookAround(getApplication(), pc, looked, 60_000)
                    delay(3000)
                }
            }
        }
    }

    /** Saves the last list the PC sent, which the saving on the way may have passed over, and
     * when the PC was last heard. */
    private fun keep(pc: Client?) {
        val text = latest ?: return
        if (pc == null || client !== pc) return
        store.saveList(text, heardAt)
        state.update { it.copy(asOf = heardAt) }
    }

    fun stop() {
        watching?.cancel()
        watching = null
        keep(client)
        close(client)
        state.update { it.copy(live = false) }
    }

    /** Closing a connection is network work, which the screen's thread may not do. */
    private fun close(pc: Client?) {
        viewModelScope.launch(Dispatchers.IO) { runCatching { pc?.stop() } }
    }

    fun unpair(message: Int? = null) {
        close(client)
        client = null
        paired = null
        latest = null
        store.forget()
        NotifyService.set(getApplication(), false)
        // What was said about that PC goes too: its Retry buttons would do nothing now.
        getApplication<Application>().getSystemService(NotificationManager::class.java).cancelAll()
        state.update { UiState(message = message, shared = it.shared, theme = it.theme, tick = it.tick) }
    }

    /** Unpaired by the user: the PC is told too, if it is there to hear it. */
    fun forget() {
        val pc = client
        unpair()
        // A PC that is away, or too old to know this, keeps the phone on its list.
        viewModelScope.launch(Dispatchers.IO) { runCatching { pc?.unpair() } }
    }

    private fun command(done: () -> Unit = {}, failed: () -> Unit = {}, work: (Client) -> Int?) {
        val pc = client ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                work(pc)?.let(::say)
                done()
            } catch (e: Refused) {
                failed()
                if (e.status == 401) unpair(R.string.unpaired) else say(why(e))
            } catch (e: IOException) {
                failed()
                say(R.string.unreachable)
            }
        }
    }

    /** The form stays, with what was typed, until the PC has taken the link or it is kept. */
    fun add(url: String, queue: Long?, later: Boolean) {
        val from = state.value.shared
        if (!state.value.live) return keepLink(Waiting(url, queue, later), from)
        val pc = client ?: return
        state.update { it.copy(sending = true, message = null) }
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val asked = pc.add(url, queue, later).optBoolean("asked")
                state.update {
                    it.copy(sending = false, shared = it.shared.takeIf { now -> now != from }, message = if (asked) R.string.asked else R.string.added)
                }
            } catch (e: Refused) {
                state.update { it.copy(sending = false) }
                if (e.status == 401) unpair(R.string.unpaired) else say(why(e))
            } catch (e: IOException) {
                // It went away just now.
                keepLink(Waiting(url, queue, later), from)
            }
        }
    }

    private fun keepLink(link: Waiting, from: String?) {
        Outbox.add(getApplication(), link)
        state.update {
            it.copy(sending = false, shared = it.shared.takeIf { now -> now != from }, message = R.string.kept, waiting = store.waiting())
        }
    }

    fun dropKept(url: String) {
        Outbox.remove(getApplication(), url)
        state.update { it.copy(waiting = store.waiting()) }
    }

    private fun sendKept(pc: Client) {
        if (store.waiting().isEmpty()) {
            // The watching service may have sent them while the app was closed.
            state.update { it.copy(waiting = emptyList()) }
            return
        }
        viewModelScope.launch(Dispatchers.IO) {
            val taken = Outbox.send(getApplication(), pc)
            state.update { it.copy(waiting = store.waiting(), message = if (taken > 0) R.string.kept_sent else it.message) }
        }
    }

    fun action(id: Long, what: String) = command {
        it.action(id, what)
        null
    }

    fun queue(id: Long, run: Boolean) = command {
        it.queue(id, run)
        null
    }

    fun pause(minutes: Int) = command {
        it.pause(minutes)
        null
    }
}
