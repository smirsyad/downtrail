$ErrorActionPreference = 'Stop'

$packageArgs = @{
  packageName    = $env:ChocolateyPackageName
  softwareName   = 'Downtrail*'
  fileType       = 'exe'
  url64bit       = 'https://github.com/smirsyad/downtrail/releases/download/v0.6.1/Downtrail-0.6.1-setup-x64.exe'
  checksum64     = '2e2ea1c96dec97740bceb68e4949f040df40d8b7e584f5de75110c965c19c352'
  checksumType64 = 'sha256'
  # Inno Setup. A running Downtrail is asked to save and quit by the installer itself.
  silentArgs     = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /CURRENTUSER'
  validExitCodes = @(0)
}

Install-ChocolateyPackage @packageArgs
