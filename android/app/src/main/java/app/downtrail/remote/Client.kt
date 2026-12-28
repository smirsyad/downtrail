package app.downtrail.remote

import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import java.security.SecureRandom
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.HttpsURLConnection
import javax.net.ssl.SSLContext
import javax.net.ssl.X509TrustManager
import org.json.JSONObject

/** The PC answered and said no. */
class Refused(val status: Int, message: String) : IOException(message)

/** Accepts the one certificate the QR code named, and no other. */
class Pin(private val fingerprint: String) : X509TrustManager {
    override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        val leaf = chain?.firstOrNull() ?: throw CertificateException("no certificate")
        val got = MessageDigest.getInstance("SHA-256").digest(leaf.encoded).joinToString("") { "%02x".format(it) }
        if (got != fingerprint) throw CertificateException("not the paired PC")
        leaf.checkValidity()
    }

    override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) =
        throw CertificateException("not a server")

    override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
}

/** Talks to one PC, over the address of its list that answers. */
class Client(private val hosts: List<String>, private val port: Int, fingerprint: String, private val token: String?) {
    private val sockets = SSLContext.getInstance("TLS").apply { init(null, arrayOf(Pin(fingerprint)), SecureRandom()) }.socketFactory

    @Volatile
    private var good: String? = null

    @Volatile
    private var stream: HttpURLConnection? = null

    /** The address and port that answered last. */
    val address: String? get() = good?.let { "$it:$port" }

    private fun open(host: String, path: String): HttpsURLConnection =
        (URL("https", host, port, path).openConnection() as HttpsURLConnection).apply {
            sslSocketFactory = sockets
            // The certificate is checked by its fingerprint; it names no address.
            setHostnameVerifier { _, _ -> true }
            connectTimeout = 4000
            readTimeout = 15000
            useCaches = false
            token?.let { setRequestProperty("Authorization", "Bearer $it") }
        }

    /** Connects to the address that answered last time, else each in turn. */
    private fun connect(path: String, prepare: HttpsURLConnection.() -> Unit = {}): HttpsURLConnection {
        var failure: IOException? = null
        for (host in listOfNotNull(good) + hosts.filter { it != good }) {
            val c = open(host, path)
            try {
                c.prepare()
                c.connect()
                good = host
                return c
            } catch (e: IOException) {
                failure = e
                c.disconnect()
            }
        }
        throw failure ?: IOException("no address")
    }

    private fun answer(c: HttpURLConnection): String {
        val status = c.responseCode
        val text = (if (status < 400) c.inputStream else c.errorStream)?.bufferedReader()?.use { it.readText() }.orEmpty()
        if (status != 200) {
            throw Refused(status, runCatching { JSONObject(text).getString("error") }.getOrDefault("error $status"))
        }
        return text
    }

    private fun post(path: String, body: JSONObject): JSONObject {
        val bytes = body.put("v", PROTOCOL).toString().toByteArray()
        val c = connect(path) {
            requestMethod = "POST"
            doOutput = true
            setFixedLengthStreamingMode(bytes.size)
            setRequestProperty("Content-Type", "application/json")
        }
        try {
            c.outputStream.use { it.write(bytes) }
            return JSONObject(answer(c))
        } finally {
            c.disconnect()
        }
    }

    /** Trades the code for this phone's token. */
    fun pair(code: String, name: String): String = post("/pair", JSONObject().put("code", code).put("name", name)).getString("token")

    fun list(): String {
        val c = connect("/list")
        try {
            return answer(c)
        } finally {
            c.disconnect()
        }
    }

    /** Calls [onList] with each list until the connection ends. Blocks; [stop] ends it. */
    fun events(onList: (String) -> Unit) {
        // The PC says something at least every 15 seconds.
        val c = connect("/events") { readTimeout = 40000 }
        stream = c
        try {
            if (c.responseCode != 200) answer(c)
            c.inputStream.bufferedReader().use { reader ->
                while (true) {
                    val line = reader.readLine() ?: break
                    if (line.startsWith("data: ")) onList(line.substring(6))
                }
            }
        } finally {
            // A newer stream may already be in place.
            if (stream === c) stream = null
            c.disconnect()
        }
    }

    fun stop() {
        stream?.disconnect()
    }

    fun add(url: String, queue: Long?, later: Boolean): JSONObject =
        post("/add", JSONObject().put("url", url).put("later", later).also { if (queue != null) it.put("queue", queue) })

    fun action(id: Long, what: String) {
        post("/action", JSONObject().put("id", id).put("do", what))
    }
}
