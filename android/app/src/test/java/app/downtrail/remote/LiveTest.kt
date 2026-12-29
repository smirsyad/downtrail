package app.downtrail.remote

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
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

        // A phone that has the wrong address finds the PC by its certificate.
        val moved = Client(listOf("127.0.0.9"), link.port, link.fingerprint, token)
        assertEquals("127.0.0.1", moved.search(listOf("127.0.0.2", "127.0.0.1")))
        moved.list()
        assertEquals(null, wrong.search(listOf("127.0.0.1")))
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

        // What the notification service reads.
        var told: News? = null
        runCatching {
            pc.follow("/news", 20_000) { text ->
                told = News.parse(text)
                pc.stop()
            }
        }
        assertEquals(1, told!!.items.count { it.id == id && !it.failed })

        assertEquals(409, assertThrows(Refused::class.java) { pc.add(file, null, false) }.status)
        pc.action(id, "remove")
        assertEquals(0, Snapshot.parse(pc.list()).downloads.count { it.id == id })
        assertEquals(401, assertThrows(Refused::class.java) { Client(link.hosts, link.port, link.fingerprint, "nope").list() }.status)

        // Queues and pausing.
        val queue = Snapshot.parse(pc.list()).queues.first().id
        pc.queue(queue, true)
        assertEquals(true, Snapshot.parse(pc.list()).queues.first().running)
        pc.queue(queue, false)
        assertEquals(false, Snapshot.parse(pc.list()).queues.first().running)
        pc.pause(30)
        assertNotNull(Snapshot.parse(pc.list()).pausedUntil)
        pc.pause(0)
        assertNull(Snapshot.parse(pc.list()).pausedUntil)

        // Unpaired from the phone's side, its token is no good any more.
        pc.unpair()
        assertEquals(401, assertThrows(Refused::class.java) { pc.list() }.status)
    }
}
