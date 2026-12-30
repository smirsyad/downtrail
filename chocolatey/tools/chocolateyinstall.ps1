$ErrorActionPreference = 'Stop'

$packageArgs = @{
  packageName    = $env:ChocolateyPackageName
  softwareName   = 'Downtrail*'
  fileType       = 'exe'
  url64bit       = 'https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe'
  checksum64     = 'b26f19f2c07fa09fff94ad763d529c632527645f810fe07a9413d19334923de6'
  checksumType64 = 'sha256'
  # Inno Setup. A running Downtrail is asked to save and quit by the installer itself.
  silentArgs     = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /CURRENTUSER'
  validExitCodes = @(0)
}

Install-ChocolateyPackage @packageArgs
