package app.downtrail.remote

// The PC's /news: what finished in the last day and what failed. The phone keeps the keys of
// what it has seen, so a download that ended while the connection was down is still new.

import org.json.JSONObject

data class NewsItem(val key: String, val id: Long, val name: String, val failed: Boolean, val error: String?)

data class News(val pc: String, val items: List<NewsItem>) {
    /** What to tell about, given the keys seen before. [seen] is null the first time, when
     * everything there is old news. */
    fun fresh(seen: Set<String>?): List<NewsItem> = if (seen == null) emptyList() else items.filter { it.key !in seen }

    companion object {
        /** Throws if the PC speaks another version. */
        fun parse(text: String): News {
            val o = JSONObject(text)
            require(o.getInt("v") == PROTOCOL) { "another version" }
            fun read(name: String, failed: Boolean): List<NewsItem> {
                val list = o.getJSONArray(name)
                return List(list.length()) {
                    val d = list.getJSONObject(it)
                    val id = d.getLong("id")
                    // A file downloaded again finishes at another time, so it is told again;
                    // so is one that fails again. An older PC sends no time for a failure.
                    val at = d.optLong("at")
                    val key = if (!failed) "d:$id:$at" else if (at > 0) "f:$id:$at" else "f:$id"
                    NewsItem(key, id, d.getString("name"), failed, if (failed) d.getString("error") else null)
                }
            }
            return News(o.getString("pc"), read("done", false) + read("failed", true))
        }
    }
}

const val NEWS_CHANNEL = "news"
const val PROBLEM_CHANNEL = "problems"

/** Failures have their own channel, so they can be heard when finished downloads are muted. */
fun channelFor(items: List<NewsItem>): String = if (items.any { it.failed }) PROBLEM_CHANNEL else NEWS_CHANNEL

/** Seconds to wait before trying the PC again: doubling from 2 seconds up to 5 minutes, so
 * a PC that is off for the night costs the phone little. */
fun retryAfter(failures: Int): Long = minOf(2L shl failures.coerceIn(0, 8), 300L)
