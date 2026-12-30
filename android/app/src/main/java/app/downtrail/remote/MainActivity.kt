package app.downtrail.remote

import android.Manifest
import android.app.NotificationManager
import android.content.Intent
import android.content.SharedPreferences
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.LaunchedEffect
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

class MainActivity : ComponentActivity() {
    private val model: RemoteModel by viewModels()

    private var allowed by mutableStateOf(Allowed())

    private val ask = registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) {
        look()
        if (!localNetwork()) model.say(R.string.local_network) else model.start()
    }

    private var notify by mutableStateOf(false)

    private val askNotify = registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) turnNotify(true) else model.say(R.string.notify_refused)
    }

    private fun chooseNotify(on: Boolean) {
        val manager = getSystemService(NotificationManager::class.java)
        when {
            !on -> turnNotify(false)
            Build.VERSION.SDK_INT >= 33 && !granted(Manifest.permission.POST_NOTIFICATIONS) ->
                askNotify.launch(Manifest.permission.POST_NOTIFICATIONS)
            !manager.areNotificationsEnabled() -> model.say(R.string.notify_refused)
            else -> turnNotify(true)
        }
    }

    private fun turnNotify(on: Boolean) {
        NotifyService.set(this, on)
        notify = on
    }

    private fun look() {
        allowed = Allowed(granted(Manifest.permission.CAMERA), localNetwork())
        notify = NotifyService.wanted(this)
    }

    /** The app's own page in the phone's settings, where permissions are changed. */
    private fun openPermissions() {
        startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
    }

    private fun granted(permission: String) = checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

    /** Android 17 asks before an app may reach anything on the Wi-Fi. */
    private fun localNetwork() = Build.VERSION.SDK_INT < 37 || granted(Manifest.permission.ACCESS_LOCAL_NETWORK)

    private fun missing(camera: Boolean): Array<String> = listOfNotNull(
        Manifest.permission.CAMERA.takeIf { camera && !granted(it) },
        if (localNetwork()) null else Manifest.permission.ACCESS_LOCAL_NETWORK,
    ).toTypedArray()

    private fun allow() {
        val wanted = missing(camera = true)
        if (wanted.isNotEmpty()) ask.launch(wanted)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        if (savedInstanceState == null) {
            take(intent)
            // A phone paired before Android was updated still needs to be asked.
            if (model.state.value.pc != null && !localNetwork()) ask.launch(missing(camera = false))
        }
        setContent {
            val state by model.state.collectAsState()
            val dark = when (state.theme) {
                1 -> true
                2 -> false
                else -> isSystemInDarkTheme()
            }
            // The header is dark in both themes, so the clock above it is always light.
            LaunchedEffect(dark) {
                enableEdgeToEdge(
                    statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
                    navigationBarStyle = if (dark) SystemBarStyle.dark(Color.TRANSPARENT)
                    else SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT),
                )
            }
            Downtrail(dark) {
                App(
                    state,
                    allowed = allowed,
                    onAllow = ::allow,
                    // The camera can be on while the network is still refused.
                    onFound = { if (localNetwork()) model.scanned(it) else allow() },
                    onAdd = model::add,
                    onAction = model::action,
                    onShare = model::share,
                    onForget = model::forget,
                    onTheme = model::theme,
                    onTick = model::tick,
                    onDrop = model::dropKept,
                    onPermissions = ::openPermissions,
                    notify = notify,
                    onNotify = ::chooseNotify,
                    onMessageShown = { model.say(null) },
                    onQueue = model::queue,
                    onPause = model::pause,
                    onOpened = { model.show(null) },
                )
            }
        }
    }

    override fun onResume() {
        super.onResume()
        // Either may have been changed in the phone's settings.
        look()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        take(intent)
    }

    /** A link shared from a browser or another app, or a notification that was tapped. */
    private fun take(intent: Intent) {
        val tapped = intent.getLongExtra(DOWNLOAD, -1)
        if (tapped >= 0) model.show(tapped)
        if (intent.action != Intent.ACTION_SEND) return
        val text = intent.getStringExtra(Intent.EXTRA_TEXT) ?: return
        val link = firstLink(text)
        if (link == null) model.say(R.string.not_a_link) else model.share(link)
    }

    /** The watching can end by itself (a PC too old for it): the switch follows. */
    private val watchingChanged = SharedPreferences.OnSharedPreferenceChangeListener { _, _ ->
        notify = NotifyService.wanted(this)
    }

    override fun onStart() {
        super.onStart()
        NotifyService.prefs(this).registerOnSharedPreferenceChangeListener(watchingChanged)
        model.start()
        // Picks the watching up again if Android had ended it.
        NotifyService.start(this)
    }

    override fun onStop() {
        NotifyService.prefs(this).unregisterOnSharedPreferenceChangeListener(watchingChanged)
        model.stop()
        super.onStop()
    }

    companion object {
        /** The download a notification is about. */
        const val DOWNLOAD = "download"
    }
}
