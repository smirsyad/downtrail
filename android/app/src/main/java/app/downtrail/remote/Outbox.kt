package app.downtrail.remote

// Links shared while the PC was away, kept until it answers. The app and the watching service
// both send them; the lock here lets only one do it at a time. The PC refuses a link it already
// lists, so one whose answer was lost is not added twice.

import android.content.Context
import java.io.IOException
import org.json.JSONArray
import org.json.JSONObject

/** The link and the choices made for it when it was shared. */
data class Waiting(val url: String, val queue: Long? = null, val later: Boolean = false)

/** More than anyone shares by hand while away; past it the oldest goes. */
const val MAX_WAITING = 100

fun keepFor(list: List<Waiting>, new: Waiting): List<Waiting> = (list.filter { it.url != new.url } + new).takeLast(MAX_WAITING)

fun writeWaiting(list: List<Waiting>): String =
    JSONArray(list.map { JSONObject().put("url", it.url).put("later", it.later).put("queue", it.queue ?: JSONObject.NULL) }).toString()

fun readWaiting(text: String?): List<Waiting> = runCatching {
    val all = JSONArray(text)
    List(all.length()) {
        val o = all.getJSONObject(it)
        Waiting(o.getString("url"), if (o.isNull("queue")) null else o.getLong("queue"), o.getBoolean("later"))
    }
}.getOrDefault(emptyList())

/** What becomes of a link the PC answered with [status]: whether it is finished with. A busy
 * PC, or one that lets this phone only watch for now, is asked again another time. */
fun settled(status: Int): Boolean = status == 400 || status == 409

/**
 * Sends what waits, oldest first, until the PC stops answering. [waiting] is read again before
 * each, so a link cancelled meanwhile isn't sent. Returns how many the PC took.
 */
fun sendWaiting(waiting: () -> List<Waiting>, drop: (Waiting) -> Unit, send: (Waiting) -> Unit): Int {
    var taken = 0
    val passed = mutableSetOf<String>()
    while (true) {
        val next = waiting().firstOrNull { it.url !in passed } ?: return taken
        try {
            send(next)
            taken++
            drop(next)
        } catch (e: Refused) {
            when {
                // Its queue has gone since: it goes to the usual one.
                e.status == 404 && next.queue != null -> {
                    try {
                        send(next.copy(queue = null))
                        taken++
                        drop(next)
                    } catch (again: IOException) {
                        return taken
                    }
                }
                settled(e.status) -> drop(next)
                else -> passed.add(next.url)
            }
        } catch (e: IOException) {
            return taken
        }
    }
}

object Outbox {
    private val sending = Any()

    fun all(context: Context): List<Waiting> = Store(context).waiting()

    @Synchronized
    fun add(context: Context, link: Waiting) = Store(context).let { it.saveWaiting(keepFor(it.waiting(), link)) }

    @Synchronized
    fun remove(context: Context, url: String) = Store(context).let { s -> s.saveWaiting(s.waiting().filter { it.url != url }) }

    /** Blocks while it sends. */
    fun send(context: Context, pc: Client): Int = synchronized(sending) {
        sendWaiting({ all(context) }, { remove(context, it.url) }) { pc.add(it.url, it.queue, it.later) }
    }
}
