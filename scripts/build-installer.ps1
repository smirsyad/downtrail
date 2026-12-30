# Builds the release exe, the Windows installer (dist\Downtrail-<version>-setup-x64.exe) and the
# portable zip (dist\Downtrail-<version>-windows-x64.zip).
# Needs Inno Setup 6.7+:  winget install JRSoftware.InnoSetup
# -Arch arm64 builds the ARM64 pair instead. It needs `rustup target add` for the target below
# and llvm-mingw, set up in .cargo/config.toml (see config.example.toml).
# -Label preview.1 builds ...-preview.1-... instead, for test builds between releases (the
# version number itself is left alone).
param([switch]$SkipBuild, [string]$Label, [ValidateSet('x64', 'arm64')][string]$Arch = 'x64')
# Native tools (cargo, ISCC) report progress on stderr; check their exit codes instead of
# letting Windows PowerShell 5.1 turn that output into errors.
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
# x64 is built for this PC's own toolchain; ARM64 is cross-compiled.
$cross = if ($Arch -eq 'arm64') { 'aarch64-pc-windows-gnullvm' }
if (-not $SkipBuild) {
    # Keep this PC's user folder out of the program. Paths of dependencies' sources (kept for
    # panic messages) become ~\.cargo\..., and the symbol table, whose names include the build
    # folder, is dropped. Passed here rather than written into .cargo/config.toml so no name is
    # committed; cargo adds these flags to the ones in that file (RUSTFLAGS would replace them).
    $triple = if ($cross) { $cross } else { ((rustc -vV) | Select-String '^host: (.+)$').Matches[0].Groups[1].Value }
    $prof = $env:USERPROFILE
    $remap = @($prof, $prof.Replace('\', '/')) | ForEach-Object { "'--remap-path-prefix=$_=~'" }
    $for = if ($cross) { @('--target', $cross) } else { @() }
    cargo build --release @for --config "target.$triple.rustflags=[$($remap -join ', ')]" --config 'profile.release.strip=true'
    if ($LASTEXITCODE) { throw 'cargo build failed' }
}
# Find the exe wherever the target dir is (it may be set in .cargo/config.toml).
$targetDir = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
$built = if ($cross) { "$targetDir\$cross\release\downtrail.exe" } else { "$targetDir\release\downtrail.exe" }
if (-not (Test-Path $built)) { throw "release exe not found: $built" }
$exe = Get-Item $built

# Stop if the user folder is still in the exe, as text or UTF-16, with \ / or _ between its parts
# (a plain search for the user name would also find it inside other words).
$bytes = [IO.File]::ReadAllBytes($exe.FullName)
$texts = @([Text.Encoding]::GetEncoding(28591).GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes))
$texts += [Text.Encoding]::Unicode.GetString($bytes, 1, $bytes.Length - 1)
$pattern = 'users[\\/_]+' + [regex]::Escape($env:USERNAME) + '(?=[\\/_]|$)'
$found = ($texts | ForEach-Object { [regex]::Matches($_, $pattern, 'IgnoreCase').Count } | Measure-Object -Sum).Sum
if ($found) { throw "$($exe.Name) still contains this PC's user folder ($found times); build without -SkipBuild" }

$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe") |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup not found. Install it with: winget install JRSoftware.InnoSetup' }

$display = if ($Label) { "$version-$Label" } else { $version }
& $iscc /Q "/DAppVersion=$display" "/DFileVersion=$version" "/DArch=$Arch" "/DExePath=$($exe.FullName)" installer\downtrail.iss
if ($LASTEXITCODE) { throw 'installer build failed' }
# The same installer under a second name, for the in-app updater only, so that GitHub counts its
# downloads apart. Release it next to the setup file and list both in SHA256SUMS.
$update = "dist\Downtrail-$display-update-$Arch.exe"
Copy-Item -LiteralPath "dist\Downtrail-$display-setup-$Arch.exe" -Destination $update -Force

# The portable zip, written entry by entry: Compress-Archive in Windows PowerShell 5.1 stores
# backslashes in the paths.
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$zipPath = Join-Path $root "dist\Downtrail-$display-windows-$Arch.zip"
if (Test-Path -LiteralPath $zipPath) { Remove-Item -LiteralPath $zipPath -Force }
$zip = [IO.Compression.ZipFile]::Open($zipPath, [IO.Compression.ZipArchiveMode]::Create)
try {
    $files = @{ 'Downtrail.exe' = $exe.FullName; 'CHANGELOG.md' = 'CHANGELOG.md'; 'LICENSE.txt' = 'LICENSE'; 'THIRD-PARTY-LICENSES.txt' = 'THIRD-PARTY-LICENSES.txt' }
    foreach ($name in $files.Keys) {
        $source = (Resolve-Path -LiteralPath $files[$name]).Path
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $source, "Downtrail/$name", [IO.Compression.CompressionLevel]::Optimal) | Out-Null
    }
} finally {
    $zip.Dispose()
}
Get-Item "dist\Downtrail-$display-setup-$Arch.exe", $update, $zipPath | Select-Object Name, Length
