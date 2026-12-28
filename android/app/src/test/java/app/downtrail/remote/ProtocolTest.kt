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
    fun aLinkIsFoundInSharedText() {
        assertEquals("https://x.org/a.zip?k=1", firstLink("Look: https://x.org/a.zip?k=1."))
        assertNull(firstLink("no link here"))
    }
}
