$ErrorActionPreference = 'Stop'

$packageArgs = @{
  packageName    = $env:ChocolateyPackageName
  softwareName   = 'Downtrail*'
  fileType       = 'exe'
  url64bit       = 'https://github.com/smirsyad/downtrail/releases/download/v0.6.2/Downtrail-0.6.2-setup-x64.exe'
  checksum64     = '60f64442061818acd6f39321ff195e9ff2da4c234f840100e087f14155e36b21'
  checksumType64 = 'sha256'
  # Inno Setup. A running Downtrail is asked to save and quit by the installer itself.
  silentArgs     = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /CURRENTUSER'
  validExitCodes = @(0)
}

Install-ChocolateyPackage @packageArgs
