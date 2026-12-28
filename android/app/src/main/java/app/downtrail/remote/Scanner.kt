package app.downtrail.remote

import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.google.zxing.BarcodeFormat
import com.journeyapps.barcodescanner.BarcodeView
import com.journeyapps.barcodescanner.DefaultDecoderFactory

/**
 * The square cut-out of the pairing screen: the camera behind four corner brackets. Until the
 * camera is [allowed] it offers to turn it on.
 */
@Composable
fun Scanner(allowed: Boolean, busy: Boolean, onAllow: () -> Unit, onFound: (String) -> Unit, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(6.dp)
    Box(modifier.size(230.dp).clip(shape).background(Color(0xFF0B0E13)), contentAlignment = Alignment.Center) {
        if (allowed && !busy) Camera(onFound)
        Brackets(sweeping = allowed && !busy)
        if (busy) Text(stringResource(R.string.pairing), color = Color.White)
        else if (!allowed) {
            Button(onAllow, shape = RoundedCornerShape(4.dp)) {
                Text(stringResource(R.string.scan), fontWeight = FontWeight.SemiBold)
            }
        }
    }
}

@Composable
private fun Camera(onFound: (String) -> Unit) {
    val context = LocalContext.current
    val owner = LocalLifecycleOwner.current
    val found by rememberUpdatedState(onFound)
    val view = remember {
        BarcodeView(context).apply { decoderFactory = DefaultDecoderFactory(listOf(BarcodeFormat.QR_CODE)) }
    }
    DisposableEffect(owner) {
        // The same code is read many times a second; say it once every few seconds.
        var last = ""
        var at = 0L
        view.decodeContinuous { result ->
            val now = System.currentTimeMillis()
            if (result.text != last || now - at > 5000) {
                last = result.text
                at = now
                found(result.text)
            }
        }
        val watch = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) view.resume()
            if (event == Lifecycle.Event.ON_PAUSE) view.pause()
        }
        // A late observer is told of the states already passed, so this also starts the camera.
        owner.lifecycle.addObserver(watch)
        onDispose {
            owner.lifecycle.removeObserver(watch)
            view.stopDecoding()
            view.pause()
        }
    }
    AndroidView({ view }, Modifier.fillMaxSize())
}

@Composable
private fun Brackets(sweeping: Boolean) {
    val sweep by rememberInfiniteTransition(label = "sweep").animateFloat(
        -78f, 78f, infiniteRepeatable(tween(2200), RepeatMode.Reverse), label = "sweep",
    )
    Canvas(Modifier.fillMaxSize().padding(18.dp)) {
        val arm = 38.dp.toPx()
        val w = 4.dp.toPx()
        for (right in listOf(false, true)) {
            for (bottom in listOf(false, true)) {
                val x = if (right) size.width else 0f
                val y = if (bottom) size.height else 0f
                val dx = if (right) -arm else arm
                val dy = if (bottom) -arm else arm
                // Square ends fill the corner where the two arms meet.
                drawLine(Color.White, Offset(x, y), Offset(x + dx, y), w, StrokeCap.Square)
                drawLine(Color.White, Offset(x, y), Offset(x, y + dy), w, StrokeCap.Square)
            }
        }
        if (sweeping) {
            val y = size.height / 2 + sweep.dp.toPx()
            drawLine(Color(0xFF74A9D0), Offset(16.dp.toPx(), y), Offset(size.width - 16.dp.toPx(), y), 2.dp.toPx())
        }
    }
}
