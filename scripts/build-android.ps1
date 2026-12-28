# Builds the signed Android app and copies it to dist\Downtrail-<version>-android.apk, ready to be
# attached to the release and listed in SHA256SUMS.
# Needs the Android tools folder (JDK, Gradle, SDK) in ~\android-tools and the release key
# described by ~\android-tools\signing\release.properties. Neither is in the repository.
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$android = (Select-String -Path android\app\build.gradle.kts -Pattern 'versionName\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
if ($android -ne $version) { throw "the Android app says $android, Cargo.toml says $version" }

$tools = Join-Path $env:USERPROFILE 'android-tools'
if (-not (Test-Path "$tools\signing\release.properties")) { throw "no release key: $tools\signing\release.properties" }
$env:JAVA_HOME = (Get-ChildItem "$tools\jdk" -Directory | Select-Object -First 1).FullName
$env:ANDROID_HOME = "$tools\sdk"
$env:ANDROID_USER_HOME = "$tools\android-home"
$env:GRADLE_USER_HOME = "$tools\gradle-home"
$env:DOWNTRAIL_ANDROID_BUILD = "$tools\build"
$gradle = (Get-ChildItem "$tools\gradle\*\bin\gradle.bat" | Select-Object -First 1).FullName
& $gradle -p "$root\android" --project-cache-dir "$tools\project-cache" --console=plain testDebugUnitTest assembleRelease
if ($LASTEXITCODE) { throw 'gradle failed' }

$apk = "$root\android\dist\downtrail-remote.apk"
$signer = (Get-ChildItem "$tools\sdk\build-tools\*\apksigner.bat" | Sort-Object FullName | Select-Object -Last 1).FullName
& $signer verify $apk
if ($LASTEXITCODE) { throw 'the APK is not signed' }
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item -LiteralPath $apk -Destination "dist\Downtrail-$version-android.apk" -Force
Get-Item "dist\Downtrail-$version-android.apk" | Select-Object Name, Length
