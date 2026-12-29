package app.downtrail.remote

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight

/** The desktop's Graphite and Daylight (src/ui/theme.rs). */
data class Palette(
    val bg: Color, val surface: Color, val input: Color, val border: Color, val track: Color,
    val text: Color, val dim: Color, val faint: Color, val accentText: Color,
    val success: Color, val warning: Color, val danger: Color,
    val accent: Color = Color(0xFF2F6590),
    val header: Color = Color(0xFF12161D),
) {
    val rail: Color get() = androidx.compose.ui.graphics.lerp(track, faint, 0.45f)
}

private val graphite = Palette(
    bg = Color(0xFF14171C), surface = Color(0xFF1B1F26), input = Color(0xFF101318), border = Color(0xFF2D333D),
    track = Color(0xFF2A303A), text = Color(0xFFDEE2E8), dim = Color(0xFFA2A9B5), faint = Color(0xFF8A929F),
    accentText = Color(0xFF74A9D0), success = Color(0xFF5BA97C), warning = Color(0xFFCBA24C), danger = Color(0xFFE07A72),
)

private val daylight = Palette(
    bg = Color(0xFFF3F4F5), surface = Color(0xFFFCFCFC), input = Color(0xFFFCFCFC), border = Color(0xFFD7DBE0),
    track = Color(0xFFDFE3E7), text = Color(0xFF20262E), dim = Color(0xFF505966), faint = Color(0xFF5F6873),
    accentText = Color(0xFF285A82), success = Color(0xFF22633F), warning = Color(0xFF76590F), danger = Color(0xFF9C352E),
)

val LocalPalette = staticCompositionLocalOf { graphite }

val Overpass = FontFamily(
    Font(R.font.overpass_regular, FontWeight.Normal),
    Font(R.font.overpass_semibold, FontWeight.SemiBold),
)

@Composable
fun Downtrail(dark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val p = if (dark) graphite else daylight
    val scheme = (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = p.accent, onPrimary = Color.White, background = p.bg, surface = p.surface, onSurface = p.text,
        onBackground = p.text, outline = p.border, surfaceContainerLow = p.surface, surfaceContainerHigh = p.surface,
        surfaceContainerHighest = p.input, onSurfaceVariant = p.dim,
    )
    val base = Typography()
    fun TextStyle.ours() = copy(fontFamily = Overpass)
    val type = base.copy(
        bodyLarge = base.bodyLarge.ours(), bodyMedium = base.bodyMedium.ours(), bodySmall = base.bodySmall.ours(),
        titleLarge = base.titleLarge.ours(), titleMedium = base.titleMedium.ours(), labelLarge = base.labelLarge.ours(),
        labelMedium = base.labelMedium.ours(), labelSmall = base.labelSmall.ours(), headlineMedium = base.headlineMedium.ours(),
    )
    CompositionLocalProvider(LocalPalette provides p) {
        MaterialTheme(colorScheme = scheme, typography = type) {
            // Inside the theme, which would otherwise put its ripple back.
            val shade = PressShade(if (dark) Color.White.copy(alpha = 0.06f) else Color.Black.copy(alpha = 0.07f))
            CompositionLocalProvider(LocalIndication provides shade, content = content)
        }
    }
}
