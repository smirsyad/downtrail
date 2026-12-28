package app.downtrail.remote

import java.io.File
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

/** Reads the same examples as the desktop's tests. */
class ProtocolTest {
    private fun fixture(name: String) = File("../fixtures/$name").readText()

    @Test
    fun theListParses() {
        val list = Snapshot.parse(fixture("list.json"))
        assertEquals("DESKTOP-PC", list.pc)
        assertNull(list.pausedUntil)
        assertEquals(4, list.downloads.size)
        val first = list.downloads[0]
        assertEquals("downloading", first.state)
        assertEquals(8, first.parts.size)
        assertEquals(0.639f, first.progress!!, 0.001f)
        assertNull(list.downloads[1].progress)
        assertEquals(1798030800L, list.downloads[3].starts)
    }

    @Test
    fun theQrLinkParses() {
        val link = PairLink.parse(JSONObject(fixture("pair.json")).getString("link"))
        assertNotNull(link)
        assertEquals(listOf("192.168.1.5"), link!!.hosts)
        assertEquals(15161, link.port)
        assertEquals("DESKTOP-PC", link.pc)
    }

    @Test
    fun otherCodesAreRefused() {
        val good = JSONObject(fixture("pair.json")).getString("link")
        for (bad in listOf(
            "https://example.com",
            good.replace("v=1", "v=2"),
            good.replace("192.168.1.5", "8.8.8.8"),
            good.replace("192.168.1.5", "evil.example"),
            good.replace("p=15161", "p=0"),
            good.replace("f=0000", "f=zz"),
        )) {
            assertNull(bad, PairLink.parse(bad))
        }
    }

    @Test
    fun onlyNewsNotSeenBeforeIsTold() {
        fun news(done: String, failed: String) = News.parse("""{"v":1,"pc":"DESK","done":[$done],"failed":[$failed]}""")
        val first = news("""{"id":1,"name":"a.zip","at":100}""", "")
        // Turning notifications on tells nothing of what was already there.
        assertEquals(emptyList<NewsItem>(), first.fresh(null))
        val seen = first.items.map { it.key }.toSet()
        val next = news(
            """{"id":1,"name":"a.zip","at":100}""",
            """{"id":2,"name":"b.iso","error":"The server said no"}""",
        )
        assertEquals(listOf("b.iso"), next.fresh(seen).map { it.name })
        assertEquals("The server said no", next.fresh(seen)[0].error)
        // Downloaded again, it finishes at another time.
        assertEquals(1, news("""{"id":1,"name":"a.zip","at":200}""", "").fresh(seen).size)
    }

    @Test
    fun aPcThatIsOffIsAskedLessAndLess() {
        assertEquals(listOf(2L, 4L, 8L, 16L), (0..3).map(::retryAfter))
        assertEquals(300L, retryAfter(20))
        assertEquals(300L, retryAfter(Int.MAX_VALUE))
    }

    @Test
    fun onlyAHomeNetworkIsSearched() {
        val around = neighbours("192.168.1.23")
        assertEquals(253, around.size)
        assertEquals("192.168.1.1", around.first())
        assertEquals(false, "192.168.1.23" in around)
        assertEquals(253, neighbours("172.20.4.4").size)
        // A carrier's or a public address, or no address at all.
        for (other in listOf("100.72.1.2", "8.8.8.8", "172.32.0.1", "fe80::1", "")) {
            assertEquals(other, emptyList<String>(), neighbours(other))
        }
    }

    @Test
    fun aLinkIsFoundInSharedText() {
        assertEquals("https://x.org/a.zip?k=1", firstLink("Look: https://x.org/a.zip?k=1."))
        assertNull(firstLink("no link here"))
    }
}
