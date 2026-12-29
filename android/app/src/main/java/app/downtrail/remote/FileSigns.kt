package app.downtrail.remote

// The desktop's file signs: the category's pictogram from its sidebar on a small square sign.

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

enum class Kind { Compressed, Documents, Music, Programs, Video, Images, Other }

/** The same lists as the desktop's `Category::from_file_name` (src/model.rs). */
fun kindOf(name: String): Kind = when (name.substringAfterLast('.', "").lowercase()) {
    "zip", "rar", "7z", "tar", "gz", "bz2", "xz", "tgz", "zst", "iso", "cab", "lz", "lzma" -> Kind.Compressed
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "rtf", "odt", "ods", "odp", "epub", "csv", "md" -> Kind.Documents
    "mp3", "wav", "flac", "aac", "ogg", "m4a", "wma", "opus", "aiff" -> Kind.Music
    "exe", "msi", "apk", "dmg", "pkg", "deb", "rpm", "appimage", "bat", "sh", "jar", "msix" -> Kind.Programs
    "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg", "3gp", "ts" -> Kind.Video
    "jpg", "jpeg", "png", "gif", "bmp", "webp", "svg", "tiff", "ico", "heic", "psd" -> Kind.Images
    else -> Kind.Other
}

/** The pictogram alone, [size] across on the desktop's 24 grid. */
@Composable
fun FileIcon(kind: Kind, colour: Color, size: Dp = 18.dp) {
    Canvas(Modifier.size(size)) {
        val u = this.size.width / 24f
        val w = 1.75.dp.toPx()
        fun at(x: Float, y: Float) = Offset(x * u, y * u)
        fun line(vararg xy: Float) {
            var i = 0
            while (i + 3 < xy.size) {
                drawLine(colour, at(xy[i], xy[i + 1]), at(xy[i + 2], xy[i + 3]), w, StrokeCap.Square)
                i += 2
            }
        }
        fun frame(x: Float, y: Float, x2: Float, y2: Float) = drawRect(colour, at(x, y), Size((x2 - x) * u, (y2 - y) * u), style = Stroke(w))
        fun block(x: Float, y: Float, x2: Float, y2: Float) = drawRect(colour, at(x, y), Size((x2 - x) * u, (y2 - y) * u))
        fun page() {
            line(5f, 3f, 14f, 3f, 19f, 8f, 19f, 21f, 5f, 21f, 5f, 3f)
            line(14f, 3f, 14f, 8f, 19f, 8f)
        }
        when (kind) {
            Kind.Compressed -> {
                frame(3f, 4f, 21f, 9f)
                line(5f, 9f, 5f, 20f, 19f, 20f, 19f, 9f)
                line(9f, 13f, 15f, 13f)
            }
            Kind.Documents -> {
                page()
                line(8f, 13f, 16f, 13f)
                line(8f, 17f, 16f, 17f)
            }
            Kind.Music -> {
                line(9f, 17f, 9f, 5f, 19f, 5f, 19f, 17f)
                drawCircle(colour, 3f * u, at(6.5f, 17f))
                drawCircle(colour, 3f * u, at(16.5f, 17f))
            }
            Kind.Programs -> {
                frame(3f, 4f, 21f, 20f)
                line(3f, 9f, 21f, 9f)
                block(6f, 12f, 11f, 17f)
            }
            Kind.Video -> {
                frame(3f, 5f, 21f, 19f)
                drawPath(
                    Path().apply { moveTo(9.5f * u, 8.5f * u); lineTo(16f * u, 12f * u); lineTo(9.5f * u, 15.5f * u); close() },
                    colour,
                )
            }
            Kind.Images -> {
                frame(3f, 4f, 21f, 20f)
                line(3f, 17f, 9f, 11f, 14f, 16f, 17f, 13f, 21f, 17f)
                block(14.5f, 7f, 17.5f, 10f)
            }
            Kind.Other -> page()
        }
    }
}

/** The pictogram on its square sign, as a row on the desktop carries it. */
@Composable
fun FileSign(name: String, modifier: Modifier = Modifier) {
    val p = LocalPalette.current
    androidx.compose.foundation.layout.Box(
        modifier.size(30.dp).background(p.surface, corner),
        contentAlignment = androidx.compose.ui.Alignment.Center,
    ) { FileIcon(kindOf(name), p.dim) }
}
