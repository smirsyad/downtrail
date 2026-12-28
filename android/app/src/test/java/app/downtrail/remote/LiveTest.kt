package app.downtrail.remote

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assume.assumeTrue
import org.junit.Test

/**
 * The app's network code against a running desktop copy. Skipped unless DOWNTRAIL_PAIR_LINK
 * holds a fresh pairing link and DOWNTRAIL_FILE_URL a small file to add.
 */
class LiveTest {
    @Test
    fun pairsListensAddsAndRemoves() {
        val text = System.getenv("DOWNTRAIL_PAIR_LINK")
        val file = System.getenv("DOWNTRAIL_FILE_URL")
        assumeTrue(text != null && file != null)
        val link = PairLink.parse(text)!!

        val wrong = Client(link.hosts, link.port, "0".repeat(64), null)
        assertThrows(java.io.IOException::class.java) { wrong.pair(link.code, "x") }

        val token = Client(link.hosts, link.port, link.fingerprint, null).pair(link.code, "Kotlin test")
        val pc = Client(link.hosts, link.port, link.fingerprint, token)
        val id = pc.add(file, null, false).getLong("id")

        var seen = ""
        val watcher = Thread {
            runCatching {
                pc.events { text ->
                    val d = Snapshot.parse(text).downloads.firstOrNull { it.id == id }
                    if (d != null) seen = d.state
                    if (seen == "done") pc.stop()
                }
            }
        }
        watcher.start()
        watcher.join(20000)
        pc.stop()
        assertEquals("done", seen)

        assertEquals(409, assertThrows(Refused::class.java) { pc.add(file, null, false) }.status)
        pc.action(id, "remove")
        assertEquals(0, Snapshot.parse(pc.list()).downloads.count { it.id == id })
        assertEquals(401, assertThrows(Refused::class.java) { Client(link.hosts, link.port, link.fingerprint, "nope").list() }.status)
    }
}
