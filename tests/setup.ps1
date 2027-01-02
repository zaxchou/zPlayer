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
# Even a lock on the second file must block Setup before replacing the first.
$exe = Join-Path $folder 'zPlayer.exe'
$marker = [datetime]::UtcNow.AddDays(-5)
[IO.File]::SetLastWriteTimeUtc($exe,$marker)
$stamp = [IO.File]::GetLastWriteTimeUtc($exe)
$lock = [IO.File]::OpenRead((Join-Path $folder 'libmpv-2.dll'))
try {
    if (!(Start-Process $setup -ArgumentList '/S' -Wait -PassThru).ExitCode) { throw 'Locked Setup succeeded' }
    if ([IO.File]::GetLastWriteTimeUtc($exe) -ne $stamp) { throw 'Setup replaced the running copy' }
} finally { $lock.Dispose() }
if ((Start-Process $setup -ArgumentList '/S' -Wait -PassThru).ExitCode) { throw 'Reinstall failed' }
# Test the real window, not the icon stored in the executable.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PlayerWindow {
    [DllImport("user32.dll")]
    public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
}
'@
$player = Start-Process "$folder\zPlayer.exe" -PassThru
try {
    for ($i=0; $i -lt 100; $i++) {
        Start-Sleep -Milliseconds 125
        $player.Refresh()
        if ($player.HasExited) { throw 'Window closed during icon test' }
        $hwnd = $player.MainWindowHandle
        if ($hwnd -ne [IntPtr]::Zero) {
            $big = [PlayerWindow]::SendMessageW($hwnd, 127, [IntPtr]1, [IntPtr]0)
            $small = [PlayerWindow]::SendMessageW($hwnd, 127, [IntPtr]0, [IntPtr]0)
            if ($big -ne [IntPtr]::Zero -and $small -ne [IntPtr]::Zero) { break }
        }
    }
    if ($i -eq 100) { throw 'Missing large or small WM_GETICON handle' }
} finally {
    if (!$player.HasExited) {
        $null = $player.CloseMainWindow()
        if (!$player.WaitForExit(5000)) { $player.Kill(); $player.WaitForExit() }
    }
}
$classes = 'HKCU:\Software\Classes'
$caps = 'HKCU:\Software\zPlayer\Capabilities'
$apps = 'HKCU:\Software\RegisteredApplications'
$cmd = '"' + $folder + '\zPlayer.exe" "%1"'
function Set-PlayerTypes([string]$flag) {
    if ((Start-Process "$folder\zPlayer.exe" -ArgumentList $flag -PassThru -Wait).ExitCode) {
        throw "Failed $flag"
    }
}
function Test-PlayerTypes {
    if ((Get-Item $apps).GetValue('zPlayer') -ne 'Software\zplayer\Capabilities') { throw 'Missing registration' }
    $types = Get-Item "$caps\FileAssociations"
    if ($types.ValueCount -ne 43) { throw 'Missing extensions' }
    foreach ($ext in '.mp3','.m4a','.flac','.wav','.wma','.mp4','.mkv','.mov') {
        $prog = if ($ext -eq '.wma') { 'zplayer.Audio' } else { 'zplayer' + $ext.ToUpperInvariant() }
        if ((Get-Item "$classes\$prog\DefaultIcon").GetValue('') -notmatch '",-2\d\d$') { throw "Bad media icon $ext" }
        if ($types.GetValue($ext) -ne $prog -or
            (Get-Item "$classes\$prog\shell\open\command").GetValue('') -ne $cmd -or
            (Get-Item "$classes\$ext\OpenWithProgids").GetValueNames() -notcontains $prog -or
            (Get-Item "$classes\Applications\zPlayer.exe\SupportedTypes").GetValueNames() -notcontains $ext) {
            throw "Broken association for $ext"
        }
    }
}
Set-PlayerTypes '--refresh-icons'
if (Test-Path $caps) { throw 'Refresh registered an unassociated copy' }
Set-PlayerTypes '--register'
Test-PlayerTypes

# Recreate the generic ProgIDs from 1.4.4 on this disposable runner.
$legacy = '"' + $folder + '\zPlayer.exe",0'
foreach ($type in 'Video','Audio') {
    Set-Item "$classes\zplayer.$type\DefaultIcon" -Value $legacy
}
foreach ($ext in '.mp4','.mkv','.mov','.avi','.mp3','.flac','.wav','.aac','.m4a') {
    $prog = 'zplayer' + $ext.ToUpperInvariant()
    $generic = if ($ext -in '.mp4','.mkv','.mov','.avi') { 'zplayer.Video' } else { 'zplayer.Audio' }
    Set-ItemProperty "$caps\FileAssociations" -Name $ext -Value $generic
    Remove-ItemProperty "$classes\$ext\OpenWithProgids" -Name $prog
    Set-ItemProperty "$classes\$ext\OpenWithProgids" -Name $generic -Value ''
    Remove-Item "$classes\$prog" -Recurse
}
$oldIcon = "$classes\zplayer.Video\DefaultIcon"
Set-Item $oldIcon -Value 'custom.ico'
Set-PlayerTypes '--refresh-icons'
if ((Get-Item $oldIcon).GetValue('') -ne 'custom.ico') { throw 'Custom icon overwritten' }
Set-Item $oldIcon -Value $legacy
Set-PlayerTypes '--refresh-icons'
Test-PlayerTypes
Remove-ItemProperty "$caps\FileAssociations" -Name '.mp3'
Set-PlayerTypes '--register'
Test-PlayerTypes
Set-PlayerTypes '--unregister'
if ((Test-Path $caps) -or (Test-Path "$classes\zplayer.Audio") -or (Test-Path "$classes\zplayer.MP4") -or (Test-Path "$classes\zplayer.MP3") -or (Test-Path "$classes\zplayer.Video")) {
    throw 'Association removal failed'
}
Set-PlayerTypes '--register'
Set-Content "$folder\keep.txt" 'personal'
if ((Start-Process "$folder\Uninstall.exe" -ArgumentList '/S' -Wait -PassThru).ExitCode) { throw 'Uninstall failed' }
for ($i=0; $i -lt 60 -and (Test-Path $key); $i++) { Start-Sleep -Milliseconds 250 }
if ((Test-Path $key) -or (Test-Path "$folder\zPlayer.exe") -or !(Test-Path "$folder\keep.txt")) {
    throw 'Incomplete or destructive uninstall'
}

if ((Test-Path $caps) -or (Test-Path "$classes\zplayer.Audio") -or (Test-Path "$classes\zplayer.MP4") -or (Test-Path "$classes\zplayer.MP3") -or (Test-Path "$classes\zplayer.Video")) {
    throw 'Uninstall left associations behind'
}
