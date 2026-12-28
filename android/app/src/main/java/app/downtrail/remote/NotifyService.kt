package app.downtrail.remote

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.IBinder
import java.io.IOException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

/**
 * Watches the PC while the app is closed and says when a download finishes or fails. It holds
 * one idle connection, on which the PC writes only when there is news, and takes no wake lock.
 */
class NotifyService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private var watching: Job? = null

    @Volatile
    private var client: Client? = null

    /** The network came or changed: try now instead of when the wait is over. */
    private val wake = Channel<Unit>(Channel.CONFLATED)
    private var network: Network? = null

    private val networks = object : ConnectivityManager.NetworkCallback() {
        override fun onAvailable(now: Network) {
            val before = network
            network = now
            if (before != null && before != now) {
                // The connection belongs to the network that was left.
                scope.launch { client?.stop() }
            }
            wake.trySend(Unit)
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        channels(this)
        getSystemService(ConnectivityManager::class.java).registerDefaultNetworkCallback(networks)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val pc = Store(this).load()
        val quiet = notice(WATCHING, getString(R.string.watching, pc?.pc ?: "PC"), null).setOngoing(true).build()
        if (Build.VERSION.SDK_INT >= 29) {
            startForeground(1, quiet, ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)
        } else {
            startForeground(1, quiet)
        }
        if (pc == null || !wanted(this)) {
            stopSelf()
            return START_NOT_STICKY
        }
        watching?.cancel()
        client?.let { old -> scope.launch { old.stop() } }
        val mine = Client(pc.hosts, pc.port, pc.fingerprint, pc.token).also { client = it }
        watching = scope.launch { watch(mine) }
        return START_STICKY
    }

    private suspend fun watch(pc: Client) {
        var failures = 0
        var searched: String? = null
        while (scope.isActive && client === pc) {
            var heard = false
            try {
                // The PC writes something every 30 seconds; a phone asleep may hear it late.
                pc.follow("/news", 100_000) { text ->
                    failures = 0
                    heard = true
                    runCatching { News.parse(text) }.getOrNull()?.let(::tell)
                }
            } catch (e: Refused) {
                // Unpaired, or a PC too old to have /news: trying again won't help.
                if (e.status == 401 || e.status == 404) {
                    if (e.status == 404) show(3, notice(NEWS, getString(R.string.pc_too_old), null).build())
                    want(this, false)
                    stopSelf()
                    return
                }
            } catch (e: IOException) {
                // Asleep or away.
            }
            if (!heard) {
                // The app may have found the PC since; else look for it here.
                Store(this).load()?.let { pc.hosts = it.hosts }
                searched = lookAround(this, pc, searched)
            }
            if (withTimeoutOrNull(retryAfter(failures) * 1000) { wake.receive() } == null) failures++
        }
    }

    private fun tell(news: News) {
        val prefs = prefs(this)
        val seen = prefs.getStringSet("seen", null)
        val fresh = news.fresh(seen)
        prefs.edit().putStringSet("seen", news.items.map { it.key }.toSet()).apply()
        if (fresh.size > 3) {
            val failed = fresh.count { it.failed }
            val text = getString(R.string.many_news, fresh.size - failed, failed)
            show(2, notice(NEWS, text, news.pc).build())
        } else {
            for (item in fresh) {
                val text = if (item.failed) getString(R.string.failed_on, news.pc, item.error) else getString(R.string.done_on, news.pc)
                show(100 + item.id.toInt(), notice(NEWS, item.name, text).build())
            }
        }
    }

    private fun notice(channel: String, title: String, text: String?): Notification.Builder =
        Notification.Builder(this, channel)
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle(title)
            .setContentText(text)
            .setAutoCancel(true)
            .setContentIntent(
                PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE),
            )

    private fun show(id: Int, what: Notification) = getSystemService(NotificationManager::class.java).notify(id, what)

    override fun onDestroy() {
        getSystemService(ConnectivityManager::class.java).unregisterNetworkCallback(networks)
        val pc = client
        client = null
        // Closing a connection is network work, which this thread may not do.
        Thread { runCatching { pc?.stop() } }.start()
        scope.cancel()
        super.onDestroy()
    }

    companion object {
        private const val WATCHING = "watching"
        private const val NEWS = "news"

        private fun prefs(context: Context) = context.getSharedPreferences("notify", Context.MODE_PRIVATE)

        fun wanted(context: Context) = prefs(context).getBoolean("on", false)

        private fun want(context: Context, on: Boolean) = prefs(context).edit().putBoolean("on", on).apply()

        private fun channels(context: Context) {
            val manager = context.getSystemService(NotificationManager::class.java)
            manager.createNotificationChannel(
                NotificationChannel(WATCHING, context.getString(R.string.channel_watching), NotificationManager.IMPORTANCE_MIN),
            )
            manager.createNotificationChannel(
                NotificationChannel(NEWS, context.getString(R.string.channel_news), NotificationManager.IMPORTANCE_DEFAULT),
            )
        }

        /** Turned on or off in Settings. Turning it on starts from what there is now. */
        fun set(context: Context, on: Boolean) {
            prefs(context).edit().clear().putBoolean("on", on).apply()
            if (on) start(context) else context.stopService(Intent(context, NotifyService::class.java))
        }

        /** Starts watching if that is wanted. */
        fun start(context: Context) {
            if (!wanted(context)) return
            // Android may refuse to start it from the background; opening the app tries again.
            runCatching { context.startForegroundService(Intent(context, NotifyService::class.java)) }
        }
    }
}

/** Starts watching again after the phone restarts or the app is updated. */
class StartReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_BOOT_COMPLETED || intent.action == Intent.ACTION_MY_PACKAGE_REPLACED) {
            NotifyService.start(context)
        }
    }
}
