package app.downtrail.remote

import android.app.Application
import android.content.Context
import android.os.Build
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
    val asOf: Long = 0,
    val pairing: Boolean = false,
    /** A string resource to say once. */
    val message: Int? = null,
    /** A link shared to the app, waiting to be sent. */
    val shared: String? = null,
    /** 0 follows the phone, 1 is Graphite, 2 is Daylight. */
    val theme: Int = 0,
    /** Where the PC last answered. */
    val address: String? = null,
)

class RemoteModel(app: Application) : AndroidViewModel(app) {
    private val store = Store(app)
    private var paired = store.load()
    private var client = paired?.let(::clientFor)
    private var watching: Job? = null

    /** Choices about the app itself; unpairing leaves them. */
    private val choices = app.getSharedPreferences("app", Context.MODE_PRIVATE)

    val state = MutableStateFlow(
        store.lastList().let {
            UiState(pc = paired?.pc, list = it?.first, asOf = it?.second ?: 0, theme = choices.getInt("theme", 0))
        },
    )

    fun theme(chosen: Int) {
        choices.edit().putInt("theme", chosen).apply()
        state.update { it.copy(theme = chosen) }
    }

    private fun clientFor(p: Paired) = Client(p.hosts, p.port, p.fingerprint, p.token)

    fun say(message: Int?) = state.update { it.copy(message = message) }

    fun share(link: String?) = state.update { it.copy(shared = link) }

    fun scanned(text: String) {
        val link = PairLink.parse(text) ?: return say(R.string.bad_code)
        state.update { it.copy(pairing = true, message = null) }
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val token = Client(link.hosts, link.port, link.fingerprint, null).pair(link.code, Build.MODEL)
                val p = Paired(link.hosts, link.port, link.fingerprint, link.pc, token)
                store.save(p)
                paired = p
                client = clientFor(p)
                state.update { UiState(pc = p.pc, shared = it.shared, theme = it.theme) }
                start()
            } catch (e: Refused) {
                state.update { it.copy(pairing = false, message = R.string.code_refused) }
            } catch (e: IOException) {
                state.update { it.copy(pairing = false, message = R.string.unreachable) }
            }
        }
    }

    /** Follows the PC's list while the app is on screen. */
    fun start() {
        val pc = client ?: return
        watching?.cancel()
        watching = viewModelScope.launch(Dispatchers.IO) {
            var searched: String? = null
            while (isActive && client === pc) {
                var heard = false
                try {
                    var saved = 0L
                    pc.events { text ->
                        if (!isActive) return@events
                        val list = runCatching { Snapshot.parse(text) }.getOrNull() ?: return@events
                        val now = System.currentTimeMillis()
                        heard = true
                        state.update { it.copy(list = list, live = true, asOf = now, address = pc.address) }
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
                if (isActive) {
                    state.update { it.copy(live = false) }
                    // Nothing came at all: the router may have given the PC a new address.
                    if (!heard) searched = lookAround(getApplication(), pc, searched)
                    delay(3000)
                }
            }
        }
    }

    fun stop() {
        watching?.cancel()
        watching = null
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
        store.forget()
        NotifyService.set(getApplication(), false)
        state.update { UiState(message = message, shared = it.shared, theme = it.theme) }
    }

    private fun command(work: (Client) -> Int?) {
        val pc = client ?: return
        viewModelScope.launch(Dispatchers.IO) {
            try {
                work(pc)?.let(::say)
            } catch (e: Refused) {
                if (e.status == 401) unpair(R.string.unpaired)
                else say(if (e.status == 409) R.string.already else if (e.status == 400) R.string.not_a_link else R.string.failed_command)
            } catch (e: IOException) {
                say(R.string.unreachable)
            }
        }
    }

    fun add(url: String, queue: Long?, later: Boolean) {
        share(null)
        command { if (it.add(url, queue, later).optBoolean("asked")) R.string.asked else R.string.added }
    }

    fun action(id: Long, what: String) = command {
        it.action(id, what)
        null
    }
}
