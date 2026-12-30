# Only run in a fresh, disposable hosted Windows runner.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Use an isolated Windows runner' }
$setup = (Get-Item dist/*-x64-setup.exe).FullName
$folder = Join-Path $env:LOCALAPPDATA 'Programs\zPlayer'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\zPlayer'
if ((Test-Path $folder) -or (Test-Path $key)) { throw 'Existing installation found' }
if ((Start-Process $setup -ArgumentList '/S' -Wait -PassThru).ExitCode) { throw 'Install failed' }
if ((Get-ItemProperty $key).InstallLocation -ne $folder) { throw 'Missing uninstall information' }
foreach ($name in @('zPlayer.exe','libmpv-2.dll','README.md','source.zip','licenses.zip')) {
    if ((Get-FileHash "$folder\$name").Hash -ne (Get-FileHash "portable\zPlayer\$name").Hash) {
        throw "Setup does not match portable package: $name"
    }
}
Set-Content "$folder\keep.txt" 'personal'
if ((Start-Process "$folder\Uninstall.exe" -ArgumentList '/S' -Wait -PassThru).ExitCode) { throw 'Uninstall failed' }
for ($i=0; $i -lt 60 -and (Test-Path $key); $i++) { Start-Sleep -Milliseconds 250 }
if ((Test-Path $key) -or (Test-Path "$folder\zPlayer.exe") -or !(Test-Path "$folder\keep.txt")) {
    throw 'Incomplete or destructive uninstall'
}
