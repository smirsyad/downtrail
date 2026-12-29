package app.downtrail.remote

// Finding the PC again when the router has given it a new address. The phone tries the port
// on each address around its own and keeps the one that shows the paired certificate. No
// request and no token is sent while looking.

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.SystemClock
import java.util.concurrent.atomic.AtomicBoolean
import java.net.Inet4Address
import java.net.InetSocketAddress
import java.net.Socket
import java.util.concurrent.Callable
import java.util.concurrent.ExecutorCompletionService
import java.util.concurrent.Executors
import javax.net.ssl.SSLSocket
import javax.net.ssl.SSLSocketFactory

/** The other addresses of the /24 that [own] is in; none unless it is a home network's. */
fun neighbours(own: String): List<String> {
    val part = own.split('.').map { it.toIntOrNull() ?: return emptyList() }
    if (part.size != 4) return emptyList()
    val (a, b) = part
    if (!(a == 10 || (a == 172 && b in 16..31) || (a == 192 && b == 168))) return emptyList()
    val stem = own.substringBeforeLast('.')
    return (1..254).map { "$stem.$it" }.filter { it != own }
}

/** The first of [hosts] that completes a handshake with [sockets], which accept one certificate. */
fun findPinned(hosts: List<String>, port: Int, sockets: SSLSocketFactory): String? {
    if (hosts.isEmpty()) return null
    val pool = Executors.newFixedThreadPool(64)
    try {
        val tries = ExecutorCompletionService<String?>(pool)
        for (host in hosts) {
            tries.submit(Callable { runCatching { shake(host, port, sockets) }.map { host }.getOrNull() })
        }
        repeat(hosts.size) { tries.take().get()?.let { return it } }
        return null
    } finally {
        pool.shutdownNow()
    }
}

private fun shake(host: String, port: Int, sockets: SSLSocketFactory) {
    Socket().use { plain ->
        plain.connect(InetSocketAddress(host, port), 1500)
        plain.soTimeout = 4000
        (sockets.createSocket(plain, host, port, true) as SSLSocket).use { it.startHandshake() }
    }
}

/** The phone's own address on Wi-Fi or a cable. Mobile data is never searched. */
private fun ownAddress(context: Context): String? {
    val manager = context.getSystemService(ConnectivityManager::class.java)
    val network = manager.activeNetwork ?: return null
    val can = manager.getNetworkCapabilities(network) ?: return null
    if (!can.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) && !can.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)) return null
    return manager.getLinkProperties(network)?.linkAddresses?.map { it.address }?.firstOrNull { it is Inet4Address }?.hostAddress
}

/** The app and the notification service share the network: one of them searches at a time. */
private val searching = AtomicBoolean()

/**
 * For when the PC doesn't answer: looks around the phone's own address, at once for a new
 * address and then every [again] milliseconds. [last] is the look before; returns the newest.
 */
fun lookAround(context: Context, pc: Client, last: Looked?, again: Long): Looked? {
    // The other one may have found it since; then this is all there is to do.
    Store(context).load()?.let { pc.hosts = it.hosts }
    val own = ownAddress(context) ?: return last
    val now = SystemClock.elapsedRealtime()
    if (!searchDue(last, own, now, again)) return last
    if (!searching.compareAndSet(false, true)) return last
    try {
        pc.search(neighbours(own))?.let { Store(context).moved(pc.hosts) }
    } finally {
        searching.set(false)
    }
    return Looked(own, now)
}
