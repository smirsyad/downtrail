# Renders the installer's wizard images from assets/icon-256.png.
# Output: installer/art/wizard-*.png (side panel) and installer/art/small-*.png (header icon),
# each at 100% and 200% scale so Setup stays sharp on high-DPI screens.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'installer\art'
New-Item -ItemType Directory -Force $out | Out-Null
$icon = [System.Drawing.Image]::FromFile((Join-Path $root 'assets\icon-256.png'))
$fonts = New-Object System.Drawing.Text.PrivateFontCollection
foreach ($face in 'Overpass-Regular.ttf', 'Overpass-SemiBold.ttf') { $fonts.AddFontFile((Join-Path $root "assets\fonts\$face")) }
function Get-Face($name) {
    $family = $fonts.Families | Where-Object { $_.Name -eq $name } | Select-Object -First 1
    if (-not $family) { throw "Font family not found: $name (have: $($fonts.Families.Name -join ', '))" }
    return $family
}

function New-Canvas($w, $h) {
    $bmp = New-Object System.Drawing.Bitmap $w, $h, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.InterpolationMode = 'HighQualityBicubic'
    $g.PixelOffsetMode = 'HighQuality'
    $g.TextRenderingHint = 'AntiAliasGridFit'
    return $bmp, $g
}

# Text as filled outlines: DrawString gives the wrong colour with a font loaded from a file.
function Add-Lettering($g, $text, $font, $colour, $x, $y, $format) {
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $path.AddString($text, $font.FontFamily, [int]$font.Style, $font.Size, (New-Object System.Drawing.PointF $x, $y), $format)
    $g.FillPath((New-Object System.Drawing.SolidBrush $colour), $path)
    $path.Dispose()
}

# Side panel shown on the Welcome and Finish pages (164x314 at 100%).
foreach ($s in 1, 2) {
    $w = 164 * $s; $h = 314 * $s
    $bmp, $g = New-Canvas $w $h
    # A station sign: the flat sign colour with the route stripe along its foot.
    $g.Clear([System.Drawing.Color]::FromArgb(18, 22, 29))
    $g.FillRectangle((New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(47, 101, 144))), 0, ($h - 6 * $s), $w, (6 * $s))
    $is = 84 * $s
    $g.DrawImage($icon, [int](($w - $is) / 2), [int](85 * $s), $is, $is)
    $fmt = New-Object System.Drawing.StringFormat
    $fmt.Alignment = 'Center'
    $title = New-Object System.Drawing.Font (Get-Face 'Overpass SemiBold'), (18 * $s), ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
    $sub = New-Object System.Drawing.Font (Get-Face 'Overpass'), (11 * $s), ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
    # The wordmark as in the app: "Down" in the text colour, "trail" in the accent as text
    # (#74A9D0, over 6:1 on this background).
    $typo = [System.Drawing.StringFormat]::GenericTypographic
    $wDown = $g.MeasureString('Down', $title, 1000, $typo).Width
    $wTrail = $g.MeasureString('trail', $title, 1000, $typo).Width
    $x = ($w - $wDown - $wTrail) / 2
    Add-Lettering $g 'Down' $title ([System.Drawing.Color]::FromArgb(231, 234, 241)) $x (186 * $s) $typo
    Add-Lettering $g 'trail' $title ([System.Drawing.Color]::FromArgb(116, 169, 208)) ($x + $wDown) (186 * $s) $typo
    Add-Lettering $g 'Download manager' $sub ([System.Drawing.Color]::FromArgb(152, 158, 174)) ($w / 2) (212 * $s) $fmt
    $bmp.Save((Join-Path $out "wizard-$($s * 100).png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
}

# Header icon on the inner pages (55x55 at 100%), transparent so it suits light and dark mode.
foreach ($s in 1, 2) {
    $n = 55 * $s
    $bmp, $g = New-Canvas $n $n
    $pad = 3 * $s
    $g.DrawImage($icon, $pad, $pad, $n - 2 * $pad, $n - 2 * $pad)
    $bmp.Save((Join-Path $out "small-$($s * 100).png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
}
$icon.Dispose()
Get-ChildItem $out | Select-Object Name, Length
