# Run in Windows PowerShell 5.1 from the repository root after packaging.
$ErrorActionPreference = 'Stop'
$env:ZP_ARCH = 'x64'
. ./tools/update.ps1
# Construct without ShowDialog so hosted Windows tests remain unattended.
$env:ZP_ERROR = 'Update failed'
$env:ZP_CLOSE = 'Close'
$env:ZP_BG = '#202530'
$env:ZP_FG = '#F3F7FF'
$env:ZP_MUTED = '#B0BCCE'
$env:ZP_ACCENT = '#65C5FF'
$env:ZP_ON_ACCENT = '#09243A'
$form = New-UpdateErrorWindow 'Installation error'
try {
    if ($form.Controls[1].Text -ne 'Installation error' -or $form.CancelButton.Text -ne 'Close') {
        throw 'Missing update failure detail or close button'
    }
    if (![Windows.Forms.SystemInformation]::HighContrast -and $form.BackColor.R -ne 32) {
        throw 'Update failure window did not use the active skin'
    }
} finally { $form.Dispose() }
$zip = (Get-Item dist/*-x64-portable.zip).FullName
$ver = [Diagnostics.FileVersionInfo]::GetVersionInfo((Get-Item target/release/zplayer.exe).FullName).ProductVersion
$name = 'zPlayer-' + $ver + '-Windows-x64-portable.zip'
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
$arch = 'arm64'
Assert-Blocked { Select-Update $release '0.1.0' }
Assert-Blocked { Assert-Machine 'target/release/zplayer.exe' }
$arch = 'x64'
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
    if (Get-ChildItem $base -File -Recurse -Include *.otf,*.ttf) { throw 'Bundled font' }
    if (!(Test-Path (Join-Path $base 'licenses.zip'))) { throw 'Missing notices' }
    Write-Host 'Updater checks passed'
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}
