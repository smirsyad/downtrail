package app.downtrail.remote

// When something that failed is worth trying again.

/** A search of the network: the phone's address then, and when. */
data class Looked(val own: String, val at: Long)

/** Whether to search from [own]: a new address, or [again] has passed since the last look, as
 * the PC may have been off then. Times are in milliseconds. */
fun searchDue(last: Looked?, own: String, now: Long, again: Long): Boolean =
    last == null || last.own != own || now - last.at >= again

/** The pairing codes not worth sending: the camera reads the same one again and again. */
class SpentCodes {
    private var text: String? = null
    private var until = 0L

    fun skip(code: String, now: Long) = code == text && now < until

    /** The PC said no: this code will not work later either. */
    fun refused(code: String) {
        text = code
        until = Long.MAX_VALUE
    }

    /** The PC didn't answer: the same code may work in a little while. */
    fun unanswered(code: String, now: Long) {
        text = code
        until = now + 10_000
    }
}
