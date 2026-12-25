$ErrorActionPreference = 'Stop'

$version = '1.60.0'
$archive = Join-Path $env:RUNNER_TEMP "just-$version-x86_64-pc-windows-msvc.zip"
$url = "https://github.com/casey/just/releases/download/$version/just-$version-x86_64-pc-windows-msvc.zip"
$expectedSha256 = 'a23fd42ff359286f4e5144c95d577c5dcda5f8ad4087c0c57ed03178c71adec0'
Invoke-WebRequest -Uri $url -OutFile $archive
$actualSha256 = (Get-FileHash -Algorithm SHA256 -Path $archive).Hash.ToLowerInvariant()
if ($actualSha256 -ne $expectedSha256) {
    throw "just archive checksum mismatch: expected $expectedSha256, actual $actualSha256"
}

$installDirectory = Join-Path $env:RUNNER_TEMP "just-$version"
if (Test-Path $installDirectory) {
    Remove-Item -Recurse -Force $installDirectory
}
Expand-Archive -Path $archive -DestinationPath $installDirectory
$justExecutable = Join-Path $installDirectory 'just.exe'
if (-not (Test-Path $justExecutable)) {
    throw "just executable was not found at $justExecutable"
}
Add-Content -Path $env:GITHUB_PATH -Value $installDirectory
