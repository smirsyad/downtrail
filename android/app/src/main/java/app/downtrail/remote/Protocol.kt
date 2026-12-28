package app.downtrail.remote

// The messages of src/remote.rs. The examples in android/fixtures are read by both sides' tests.

import java.net.URI
import java.net.URLDecoder
import org.json.JSONObject

const val PROTOCOL = 1

/** What the QR code on the PC holds. */
data class PairLink(val hosts: List<String>, val port: Int, val fingerprint: String, val code: String, val pc: String) {
    companion object {
        fun parse(text: String): PairLink? {
            val uri = runCatching { URI(text.trim()) }.getOrNull() ?: return null
            if (uri.scheme != "downtrail" || uri.authority != "pair") return null
            val pairs = uri.rawQuery?.split('&')?.mapNotNull {
                val at = it.indexOf('=')
                if (at < 0) null else it.substring(0, at) to URLDecoder.decode(it.substring(at + 1), "UTF-8")
            } ?: return null
            fun one(name: String) = pairs.firstOrNull { it.first == name }?.second
            if (one("v") != PROTOCOL.toString()) return null
            // Only addresses on a local network: a code from elsewhere can't send links away.
            val hosts = pairs.filter { it.first == "h" }.map { it.second }.filter(::isLocal)
            val port = one("p")?.toIntOrNull()?.takeIf { it in 1..65535 } ?: return null
            val fingerprint = one("f")?.takeIf { it.matches(Regex("[0-9a-f]{64}")) } ?: return null
            val code = one("c")?.takeIf { it.matches(Regex("[0-9a-f]{16,64}")) } ?: return null
            if (hosts.isEmpty()) return null
            return PairLink(hosts, port, fingerprint, code, one("n").orEmpty().take(40))
        }

        private fun isLocal(host: String): Boolean {
            val part = host.split('.').map { it.toIntOrNull() ?: return false }
            if (part.size != 4 || part.any { it !in 0..255 }) return false
            val (a, b) = part
            return a == 10 || a == 127 || (a == 172 && b in 16..31) || (a == 192 && b == 168) || (a == 100 && b in 64..127)
        }
    }
}

data class Queue(val id: Long, val name: String, val running: Boolean)

data class Download(
    val id: Long,
    val name: String,
    val state: String,
    val size: Long?,
    val done: Long,
    val speed: Long,
    val eta: Long?,
    val queue: Long?,
    val from: String,
    val folder: String,
    val added: Long,
    val finished: Long?,
    val starts: Long?,
    val connections: Int,
    val error: String?,
    val parts: List<Float>,
) {
    /** 0 to 1, or null while the size isn't known. */
    val progress: Float?
        get() = when {
            state == "done" || state == "missing" -> 1f
            size == null || size <= 0 -> null
            else -> (done.toDouble() / size).coerceIn(0.0, 1.0).toFloat()
        }
}

data class Snapshot(
    val pc: String,
    val app: String,
    val speed: Long,
    val pausedUntil: Long?,
    val free: Long?,
    val queues: List<Queue>,
    val downloads: List<Download>,
) {
    companion object {
        /** Throws if the PC speaks another version. */
        fun parse(text: String): Snapshot {
            val o = JSONObject(text)
            require(o.getInt("v") == PROTOCOL) { "another version" }
            val queues = o.getJSONArray("queues")
            val downloads = o.getJSONArray("downloads")
            return Snapshot(
                pc = o.getString("pc"),
                app = o.getString("app"),
                speed = o.optLong("speed"),
                pausedUntil = o.longOrNull("paused_until"),
                free = o.longOrNull("free"),
                queues = List(queues.length()) {
                    val q = queues.getJSONObject(it)
                    Queue(q.getLong("id"), q.getString("name"), q.getBoolean("running"))
                },
                downloads = List(downloads.length()) {
                    val d = downloads.getJSONObject(it)
                    val parts = d.optJSONArray("parts")
                    Download(
                        id = d.getLong("id"),
                        name = d.getString("name"),
                        state = d.getString("state"),
                        size = d.longOrNull("size"),
                        done = d.optLong("done"),
                        speed = d.optLong("speed"),
                        eta = d.longOrNull("eta"),
                        queue = d.longOrNull("queue"),
                        from = d.optString("from"),
                        folder = d.optString("folder"),
                        added = d.optLong("added"),
                        finished = d.longOrNull("finished"),
                        starts = d.longOrNull("starts"),
                        connections = d.optInt("connections"),
                        error = if (d.isNull("error")) null else d.getString("error"),
                        parts = if (parts == null) emptyList() else List(parts.length()) { i -> parts.getDouble(i).toFloat() },
                    )
                },
            )
        }

        private fun JSONObject.longOrNull(key: String): Long? = if (isNull(key)) null else getLong(key)
    }
}

/** The first link in shared text ("Look at this https://…"). */
fun firstLink(text: String): String? =
    Regex("(?i)\\b(?:https?|ftps?)://[^\\s<>\"]+").find(text)?.value?.trimEnd('.', ',', ')', ']', '!', '?')
