package app.downtrail.remote

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay

/** What the phone has let the app do. */
data class Allowed(val camera: Boolean = false, val network: Boolean = true)

@Composable
fun SettingsScreen(
    state: UiState,
    allowed: Allowed,
    onBack: () -> Unit,
    onTheme: (Int) -> Unit,
    onPermissions: () -> Unit,
    notify: Boolean,
    onNotify: (Boolean) -> Unit,
    onForget: () -> Unit,
) {
    val p = LocalPalette.current
    val context = LocalContext.current
    Column(Modifier.fillMaxSize().background(p.bg)) {
        Column(Modifier.fillMaxWidth().background(p.header).statusBarsPadding()) {
            Row(Modifier.fillMaxWidth().height(60.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.padding(horizontal = 8.dp)) { IconTap(stringResource(R.string.back), onBack) { BackIcon(Color.White) } }
                Text(stringResource(R.string.settings), color = Color.White, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
            }
            Box(Modifier.fillMaxWidth().height(3.dp).background(p.accent))
        }
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).navigationBarsPadding().padding(horizontal = 20.dp, vertical = 8.dp)) {
            if (state.pc != null) {
                Section(R.string.your_pc)
                Info(R.string.name, state.pc)
                Info(R.string.status, stringResource(if (state.live) R.string.status_on else R.string.status_off))
                state.address?.let { Info(R.string.address, it) }
                Spacer(Modifier.height(10.dp))
                Unpair(onForget)

                Section(R.string.notifications)
                StopChoice(
                    listOf(stringResource(R.string.notify_off), stringResource(R.string.notify_on)),
                    if (notify) 1 else 0, { onNotify(it == 1) }, Modifier.padding(top = 6.dp),
                )
                Text(stringResource(R.string.notify_note), Modifier.padding(top = 8.dp), color = p.faint, fontSize = 13.sp)
            }

            Section(R.string.appearance)
            StopChoice(
                listOf(stringResource(R.string.theme_phone), stringResource(R.string.theme_graphite), stringResource(R.string.theme_daylight)),
                state.theme, onTheme, Modifier.padding(top = 6.dp),
            )

            Section(R.string.permissions)
            Info(R.string.camera, stringResource(if (allowed.camera) R.string.allowed else R.string.not_allowed))
            Info(R.string.local_wifi, stringResource(if (allowed.network) R.string.allowed else R.string.not_allowed))
            Spacer(Modifier.height(10.dp))
            Press(stringResource(R.string.open_permissions), Modifier.fillMaxWidth(), quiet = true, onClick = onPermissions)

            Section(R.string.about)
            val version = remember { context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty() }
            Info(R.string.version, version)
            var licences by rememberSaveable { mutableStateOf(false) }
            Spacer(Modifier.height(10.dp))
            Press(stringResource(R.string.licences), Modifier.fillMaxWidth(), quiet = true) { licences = !licences }
            AnimatedVisibility(licences) {
                val text = remember { context.assets.open("Overpass-OFL.txt").bufferedReader().use { it.readText() } }
                Column(Modifier.padding(top = 10.dp)) {
                    Text(stringResource(R.string.licence_zxing), color = p.dim, fontSize = 12.sp)
                    Text(text, Modifier.padding(top = 10.dp), color = p.dim, fontSize = 12.sp)
                }
            }
            Spacer(Modifier.height(24.dp))
        }
    }
}

/** A heading with the line running on from it, as the list's groups have. */
@Composable
private fun Section(title: Int) {
    val p = LocalPalette.current
    Row(Modifier.fillMaxWidth().padding(top = 18.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(stringResource(title), color = p.dim, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
        Box(Modifier.padding(start = 10.dp).weight(1f).height(2.dp).background(p.border))
    }
}

/** Asks twice: pairing again needs the PC. */
@Composable
private fun Unpair(onForget: () -> Unit) {
    var sure by remember { mutableStateOf(false) }
    LaunchedEffect(sure) {
        if (sure) {
            delay(4000)
            sure = false
        }
    }
    Row(horizontalArrangement = Arrangement.Start) {
        Press(stringResource(if (sure) R.string.forget_sure else R.string.forget), Modifier.fillMaxWidth(), quiet = !sure) {
            if (sure) onForget() else sure = true
        }
    }
}
