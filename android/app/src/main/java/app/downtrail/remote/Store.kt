package app.downtrail.remote

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

data class Paired(val hosts: List<String>, val port: Int, val fingerprint: String, val pc: String, val token: String)

/** The paired PC and the last list seen. The token is locked with a key that never leaves the phone. */
class Store(context: Context) {
    private val prefs = context.getSharedPreferences("pc", Context.MODE_PRIVATE)

    private fun key(): SecretKey {
        val keys = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (keys.getKey(ALIAS, null) as? SecretKey)?.let { return it }
        val make = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        make.init(
            KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .build(),
        )
        return make.generateKey()
    }

    private fun lock(text: String): String {
        val cipher = Cipher.getInstance(MODE).apply { init(Cipher.ENCRYPT_MODE, key()) }
        return Base64.encodeToString(cipher.iv + cipher.doFinal(text.toByteArray()), Base64.NO_WRAP)
    }

    private fun unlock(text: String): String? = runCatching {
        val all = Base64.decode(text, Base64.NO_WRAP)
        val cipher = Cipher.getInstance(MODE).apply { init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, all, 0, 12)) }
        String(cipher.doFinal(all, 12, all.size - 12))
    }.getOrNull()

    fun load(): Paired? {
        val token = prefs.getString("token", null)?.let(::unlock) ?: return null
        return Paired(
            hosts = prefs.getString("hosts", "")!!.split(',').filter { it.isNotEmpty() },
            port = prefs.getInt("port", 0),
            fingerprint = prefs.getString("fingerprint", "")!!,
            pc = prefs.getString("name", "PC")!!,
            token = token,
        )
    }

    fun save(p: Paired) {
        prefs.edit()
            .clear()
            .putString("hosts", p.hosts.joinToString(","))
            .putInt("port", p.port)
            .putString("fingerprint", p.fingerprint)
            .putString("name", p.pc)
            .putString("token", lock(p.token))
            .apply()
    }

    /** The PC was found at a new address. Nothing is kept if the phone has been unpaired. */
    fun moved(hosts: List<String>) {
        if (prefs.contains("token")) prefs.edit().putString("hosts", hosts.joinToString(",")).apply()
    }

    fun saveList(text: String, at: Long) = prefs.edit().putString("list", text).putLong("listAt", at).apply()

    fun lastList(): Pair<Snapshot, Long>? {
        val text = prefs.getString("list", null) ?: return null
        val list = runCatching { Snapshot.parse(text) }.getOrNull() ?: return null
        return list to prefs.getLong("listAt", 0)
    }

    /** Links waiting for the PC. Unpairing drops them with the rest: they were for that PC. */
    fun waiting(): List<Waiting> = readWaiting(prefs.getString("waiting", null))

    fun saveWaiting(list: List<Waiting>) {
        if (prefs.contains("token")) prefs.edit().putString("waiting", writeWaiting(list)).apply()
    }

    fun forget() = prefs.edit().clear().apply()

    private companion object {
        const val ALIAS = "downtrail-pc"
        const val MODE = "AES/GCM/NoPadding"
    }
}
