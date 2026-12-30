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
    fun aSearchThatFoundNothingIsTriedAgain() {
        val last = Looked("192.168.1.23", 1_000)
        assertEquals(true, searchDue(null, "192.168.1.23", 1_000, 60_000))
        assertEquals(false, searchDue(last, "192.168.1.23", 60_999, 60_000))
        assertEquals(true, searchDue(last, "192.168.1.23", 61_000, 60_000))
        assertEquals(true, searchDue(last, "10.0.0.5", 1_001, 60_000))
    }

    @Test
    fun aRefusedCodeIsNotSentAgain() {
        val spent = SpentCodes()
        assertEquals(false, spent.skip("a", 0))
        spent.refused("a")
        assertEquals(true, spent.skip("a", 1_000_000_000))
        assertEquals(false, spent.skip("b", 0))
        // Nothing answered: worth another try shortly.
        spent.unanswered("b", 5_000)
        assertEquals(true, spent.skip("b", 14_999))
        assertEquals(false, spent.skip("b", 15_000))
    }

    @Test
    fun aLinkIsFoundInSharedText() {
        assertEquals("https://x.org/a.zip?k=1", firstLink("Look: https://x.org/a.zip?k=1."))
        assertNull(firstLink("no link here"))
    }

    @Test
    fun aBracketTheLinkOpenedStaysWithIt() {
        val wiki = "https://x.org/File_(1).zip"
        assertEquals(wiki, firstLink(wiki))
        assertEquals(wiki, firstLink("(see $wiki)."))
        assertEquals("https://x.org/a[1]", firstLink("[https://x.org/a[1]]"))
        assertEquals("https://x.org/a", firstLink("(https://x.org/a)!"))
    }

    @Test
    fun sizesReadAsOnThePc() {
        java.util.Locale.setDefault(java.util.Locale.US)
        assertEquals("999 B", size(999))
        assertEquals("1.00 KB", size(1024))
        assertEquals("1.25 GB", size(1_342_177_280))
        assertEquals("12.0 MB", size(12L shl 20))
        assertEquals("1.00 MB", size(1_048_575))
    }

    @Test
    fun whatWaitsIsInTheOrderItStarts() {
        fun row(id: Long, next: Long?, starts: Long? = null, added: Long = id) = Download(
            id, "f$id", "queued", null, 0, 0, null, null, "", "", added, null, starts, 1, null, emptyList(), next,
        )
        val waiting = listOf(row(1, null, starts = 500), row(2, 20), row(3, 10))
        assertEquals(listOf(3L, 2L, 1L), inOrder(waiting, true).map { it.id })
        assertEquals(listOf(3L, 2L, 1L), inOrder(waiting, false).map { it.id })
        assertEquals(listOf(1L, 3L), inOrder(listOf(row(3, 1, added = 1), row(1, 2, added = 9)), false).map { it.id })
    }

    @Test
    fun aFailureAfterARetryIsToldAgain() {
        fun failed(at: String) = News.parse("""{"v":1,"pc":"DESK","done":[],"failed":[{"id":2,"name":"b","error":"no"$at}]}""")
        val seen = failed(""","at":100""").items.map { it.key }.toSet()
        assertEquals(0, failed(""","at":100""").fresh(seen).size)
        assertEquals(1, failed(""","at":200""").fresh(seen).size)
        // An older PC sends no time.
        assertEquals("f:2", failed("").items[0].key)
    }

    @Test
    fun anotherVersionSaysWhichSideIsBehind() {
        fun list(v: Int) = runCatching { Snapshot.parse("""{"v":$v}""") }.exceptionOrNull() as OtherVersion
        assertEquals(true, list(2).pcNewer)
        assertEquals(false, list(0).pcNewer)
        val link = JSONObject(fixture("pair.json")).getString("link")
        assertEquals(1, PairLink.version(link))
        assertEquals(2, PairLink.version(link.replace("v=1", "v=2")))
        assertNull(PairLink.version("https://example.com/?v=1"))
    }

    @Test
    fun aFullPcIsNotABadCode() {
        val full = Refused(409, "too many phones are paired")
        assertEquals(R.string.too_many_phones, pairRefusal(full))
        assertEquals(true, codeStillGood(full))
        val wrong = Refused(403, "that code doesn't work")
        assertEquals(R.string.code_refused, pairRefusal(wrong))
        assertEquals(false, codeStillGood(wrong))
    }

    @Test
    fun aTapNeverShortensAPauseItHadNotShown() {
        assertEquals(60, tapMinutes(false, null))
        assertNull(tapMinutes(false, 1798030800L))
        assertEquals(0, tapMinutes(true, 1798030800L))
        assertEquals(60, tapMinutes(true, null))
    }

    @Test
    fun failuresHaveTheirOwnChannel() {
        val done = NewsItem("d:1:5", 1, "a.zip", false, null)
        val failed = NewsItem("f:2:5", 2, "b.zip", true, "gone")
        assertEquals(NEWS_CHANNEL, channelFor(listOf(done)))
        assertEquals(PROBLEM_CHANNEL, channelFor(listOf(failed)))
        assertEquals(PROBLEM_CHANNEL, channelFor(listOf(done, failed)))
    }

    @Test
    fun everyLanguageHasEveryStringWithTheSamePlaces() {
        fun strings(folder: String) = Regex("""<string name="(\w+)"( translatable="false")?>(.*?)</string>""")
            .findAll(File("src/main/res/$folder/strings.xml").readText())
            .filter { it.groupValues[2].isEmpty() }
            .associate { it.groupValues[1] to Regex("""%\d\$[sd]""").findAll(it.groupValues[3]).map { m -> m.value }.sorted().toList() }
        val english = strings("values")
        assert(english.size > 100)
        for (folder in listOf("values-de", "values-es", "values-fr", "values-in", "values-ja", "values-pt-rBR", "values-zh-rCN")) {
            assertEquals(folder, english, strings(folder))
        }
    }

    @Test
    fun whatWaitsIsSentOnce() {
        var list = listOf<Waiting>()
        for (w in listOf(Waiting("http://a/1"), Waiting("http://a/2", 3, true), Waiting("http://a/1", later = true))) list = keepFor(list, w)
        assertEquals(listOf("http://a/2", "http://a/1"), list.map { it.url })
        // Kept across a restart.
        assertEquals(list, readWaiting(writeWaiting(list)))
        assertEquals(emptyList<Waiting>(), readWaiting(null))
        assertEquals(emptyList<Waiting>(), readWaiting("not json"))

        val sent = mutableListOf<Waiting>()
        fun send(answer: (Waiting) -> Unit) = sendWaiting({ list }, { gone -> list = list - gone }) { answer(it); sent.add(it) }
        // Away again: nothing is lost.
        assertEquals(0, send { throw java.io.IOException() })
        assertEquals(2, list.size)
        // Busy for now: kept. Its queue gone: sent to the usual one.
        assertEquals(1, send { if (it.queue != null) throw Refused(404, "no such queue") else if (it.url.endsWith("1")) throw Refused(429, "wait") })
        assertEquals(listOf("http://a/1"), list.map { it.url })
        // Already on the PC's list: done with, not sent again.
        assertEquals(0, send { throw Refused(409, "already in the list") })
        assertEquals(emptyList<Waiting>(), list)
        assertEquals(listOf(Waiting("http://a/2", null, true)), sent)
    }

    @Test
    fun aFlingDoesNotBuzz() {
        val gap = TickGap(70)
        assertEquals(listOf(true, false, false, true, false, true), listOf(0L, 10, 69, 70, 100, 200).map(gap::due))
    }

    @Test
    fun aPhoneThatMayOnlyWatchIsTold() {
        assertEquals(false, Snapshot.parse(fixture("list.json")).watchOnly)
        val watching = JSONObject(fixture("list.json")).put("watch_only", true).toString()
        assertEquals(true, Snapshot.parse(watching).watchOnly)
    }
}
