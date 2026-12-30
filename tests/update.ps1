# Run in Windows PowerShell 5.1 from the repository root after packaging.
$ErrorActionPreference = 'Stop'
. ./tools/update.ps1
$zip = (Get-Item dist/*.zip).FullName
$ver = [Diagnostics.FileVersionInfo]::GetVersionInfo((Get-Item target/release/zplayer.exe).FullName).ProductVersion
$name = 'zPlayer-' + $ver + '-Windows-x64.zip'
$hash = (Get-FileHash -LiteralPath $zip).Hash.ToLowerInvariant()
$asset = @{ name=$name; digest=('sha256:' + $hash); browser_download_url=('https://github.com/zaxchou/zPlayer/releases/download/v' + $ver + '/' + $name) }
$release = @{tag_name=('v' + $ver); assets=@($asset)}
if (Select-Update $release $ver) { throw 'Must skip current version' }
if (Select-Update $release '25.0.0') { throw 'Must skip downgrade' }
$release.prerelease = $true
if (Select-Update $release '0.1.0') { throw 'Must skip preview' }
$release.prerelease = $false
$item = Select-Update $release '0.1.0'
if ($item.Hash -ne $hash) { throw 'Incorrect digest' }
function Assert-Blocked([scriptblock] $action) {
    try { & $action } catch { Write-Host ('Blocked: ' + $_.Exception.Message); return }
    throw 'Unexpected success'
}
$asset.digest = 'sha256:abcd'
Assert-Blocked { Select-Update $release '0.1.0' }
$asset.digest = 'sha256:' + $hash
$asset.browser_download_url = 'https://example.org/other.zip'
Assert-Blocked { Select-Update $release '0.1.0' }
$work = Join-Path $env:TEMP ([guid]::NewGuid().ToString('N'))
$base = Join-Path $work 'zPlayer'
$cache = Join-Path $work 'updates'
[void][IO.Directory]::CreateDirectory($base)
try {
    function Receive-Update($item, $destination) { [IO.File]::Copy($zip,$destination) }
    Save-Update $item $cache
    $archive = Join-Path $cache ($hash + '.zip')
    [IO.File]::AppendAllText($archive,'corrupt')
    Assert-Blocked { Install-Archive $archive $hash $base $ver }
    Save-Update $item $cache
    Assert-Blocked { Install-Archive $archive $hash $base '100.2.3' }
    $exe = Join-Path $base 'zPlayer.exe'
    $dll = Join-Path $base 'libmpv-2.dll'
    [IO.File]::WriteAllText($exe,'original')
    [IO.File]::WriteAllText($dll,'previous')
    $lock = [IO.File]::Open($exe,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::None)
    try { Assert-Blocked { Install-Archive $archive $hash $base $ver } } finally { $lock.Dispose() }
    if ([IO.File]::ReadAllText($dll) -ne 'previous' -or [IO.File]::ReadAllText($exe) -ne 'original') { throw 'Rollback failed' }
    Install-Archive $archive $hash $base $ver
    if ((Get-FileHash -LiteralPath $exe).Hash -ne (Get-FileHash target/release/zplayer.exe).Hash) { throw 'Incorrect binary' }
    if (Test-Path (Join-Path $base 'sub-fonts')) { throw 'Mini changed edition' }
    [void][IO.Directory]::CreateDirectory((Join-Path $base 'sub-fonts'))
    $font=Join-Path $base 'sub-fonts\zplayerText.otf'
    [IO.File]::WriteAllText($font,'old')
    Install-Archive $archive $hash $base $ver
    if ((Get-FileHash -LiteralPath $font).Hash -ne (Get-FileHash assets/zplayerText.otf).Hash) { throw 'Standard edition did not update its font' }
    Write-Host 'Updater checks passed'
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}
