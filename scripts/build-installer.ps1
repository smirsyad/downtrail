# Builds the release exe and the Windows installer (dist\Downtrail-<version>-setup-x64.exe).
# Needs Inno Setup 6.7+:  winget install JRSoftware.InnoSetup
# -Label preview.1 builds dist\Downtrail-<version>-preview.1-setup-x64.exe instead, for test
# builds between releases (the version number itself is left alone).
param([switch]$SkipBuild, [string]$Label)
# Native tools (cargo, ISCC) report progress on stderr; check their exit codes instead of
# letting Windows PowerShell 5.1 turn that output into errors.
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
if (-not $SkipBuild) {
    # Keep this PC's user folder out of the program. Paths of dependencies' sources (kept for
    # panic messages) become ~\.cargo\..., and the symbol table, whose names include the build
    # folder, is dropped. Passed here rather than written into .cargo/config.toml so no name is
    # committed; cargo adds these flags to the ones in that file (RUSTFLAGS would replace them).
    $triple = ((rustc -vV) | Select-String '^host: (.+)$').Matches[0].Groups[1].Value
    $prof = $env:USERPROFILE
    $remap = @($prof, $prof.Replace('\', '/')) | ForEach-Object { "'--remap-path-prefix=$_=~'" }
    cargo build --release --config "target.$triple.rustflags=[$($remap -join ', ')]" --config 'profile.release.strip=true'
    if ($LASTEXITCODE) { throw 'cargo build failed' }
}
# Find the exe wherever the target dir is (it may be set in .cargo/config.toml).
$targetDir = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
$exe = Get-ChildItem -Path $targetDir -Recurse -Filter downtrail.exe |
    Where-Object { $_.Directory.Name -eq 'release' } | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $exe) { throw "release downtrail.exe not found under $targetDir" }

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
& $iscc /Q "/DAppVersion=$display" "/DFileVersion=$version" "/DExePath=$($exe.FullName)" installer\downtrail.iss
if ($LASTEXITCODE) { throw 'installer build failed' }
Get-Item "dist\Downtrail-$display-setup-x64.exe" | Select-Object Name, Length
