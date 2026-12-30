package app.downtrail.remote

import android.os.Build
import android.os.Handler
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import android.text.format.DateFormat
import android.widget.Toast
import java.util.Date
import kotlin.concurrent.thread

/**
 * What a tap asks the PC for, in minutes of pause (0 resumes), or null for nothing: a pause the
 * tile hadn't shown yet is left as it is, not replaced by a shorter one.
 */
fun tapMinutes(shown: Boolean, pausedUntil: Long?): Int? = when {
    pausedUntil == null -> 60
    shown -> 0
    else -> null
}

/** The Quick Settings tile:pauses everything on the PC for an hour, or resumes. */
class PauseTile : TileService() {
    /** What the PC said last, while the shade is open. */
    @Volatile
    private var until: Long? = null

    /** Whether the PC has answered since the shade was opened, so that [until] is current. */
    @Volatile
    private var heard = false

    override fun onStartListening() {
        heard = false
        ask(tapped = false)
    }

    override fun onClick() {
        // Changing what the PC does wants the phone unlocked.
        if (isLocked) unlockAndRun { ask(tapped = true) } else ask(tapped = true)
    }

    /** Asks the PC for its list, after pausing or resuming it if the tile was [tapped]. */
    private fun ask(tapped: Boolean) {
        val pc = Store(this).load() ?: return draw(Tile.STATE_UNAVAILABLE, getString(R.string.tile_unpaired))
        thread {
            try {
                val client = Client(pc.hosts, pc.port, pc.fingerprint, pc.token)
                if (tapped) {
                    val known = heard
                    val paused = if (known) until else Snapshot.parse(client.list()).pausedUntil
                    tapMinutes(known, paused)?.let(client::pause)
                }
                val list = Snapshot.parse(client.list())
                until = list.pausedUntil
                heard = true
                onScreen {
                    val paused = list.pausedUntil
                    val time = paused?.let { DateFormat.getTimeFormat(this).format(Date(it * 1000)) }
                    val state = when {
                        list.watchOnly -> Tile.STATE_UNAVAILABLE
                        paused != null -> Tile.STATE_ACTIVE
                        else -> Tile.STATE_INACTIVE
                    }
                    draw(state, if (time != null) getString(R.string.paused_until, time) else list.pc)
                }
            } catch (e: Exception) {
                // Away, unpaired or another version; the app says which.
                heard = false
                val why = if (e is Refused) why(e) else if (e is OtherVersion) updateWho(e.pcNewer) else R.string.unreachable
                onScreen {
                    draw(Tile.STATE_INACTIVE, getString(R.string.status_off))
                    if (tapped) Toast.makeText(this, why, Toast.LENGTH_LONG).show()
                }
            }
        }
    }

    private fun onScreen(work: () -> Unit) {
        Handler(mainLooper).post(work)
    }

    private fun draw(state: Int, detail: String) {
        val tile = qsTile ?: return
        tile.state = state
        tile.label = getString(R.string.tile_name)
        if (Build.VERSION.SDK_INT >= 29) tile.subtitle = detail
        tile.updateTile()
    }
}
