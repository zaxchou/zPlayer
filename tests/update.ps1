# Run in Windows PowerShell 5.1 from the repository root after packaging.
$ErrorActionPreference = 'Stop'
$env:ZP_ARCH = 'x64'
# The byte-for-byte embedded script is shorter than the maintained source.
# Verify that PowerShell sees identical commands, parameters and literal data.
function ScriptTokens($path) {
    $tokens = $null
    $errors = $null
    $null = [Management.Automation.Language.Parser]::ParseFile($path, [ref]$tokens, [ref]$errors)
    if ($errors.Count) { throw $errors[0].Message }
    foreach ($token in $tokens) {
        if ($token.Kind -notin 'Comment','NewLine','EndOfInput') {
            $token.Kind.ToString() + ':' + $token.Text
        }
    }
}
$embedded = Get-ChildItem target/release/build -Recurse -File -Filter helper.ps1 | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
if (!$embedded) { throw 'Missing embedded update helper' }
$source = (Get-Item ./tools/update.ps1).FullName
if ((ScriptTokens $source) -join "`n" -cne ((ScriptTokens $embedded.FullName) -join "`n")) {
    throw 'Embedded helper differs from source'
}
. $embedded.FullName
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
# Exercise progress and truncated responses without relying on GitHub.
$streamData = [byte[]]::new(500000)
$copy = [IO.MemoryStream]::new()
$received = [IO.MemoryStream]::new($streamData)
$lines = [IO.StringWriter]::new()
$oldOut = [Console]::Out
try {
    $env:ZP_PROGRESS = '1'
    [Console]::SetOut($lines)
    Copy-UpdateStream $received $copy $streamData.Length
} finally {
    [Console]::SetOut($oldOut)
    $env:ZP_PROGRESS = $null
}
if ($copy.Length -ne $streamData.Length -or $lines.ToString().Trim() -notmatch 'D99$') { throw 'Bad progress' }
Assert-Blocked { Copy-UpdateStream $received $copy 5 }
$received.Dispose()
$copy.Dispose()
$lines.Dispose()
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
    # An unchanged decoder is compared in memory and kept intact. A repair
    # with one different byte and the same file length must still replace it.
    $originalHash = Get-ArchiveDigest $dll
    $read = [IO.File]::OpenRead($dll)
    try { Install-Archive $archive $hash $base $ver } finally { $read.Dispose() }
    $damage = [IO.File]::OpenWrite($dll)
    try { $damage.WriteByte(0) } finally { $damage.Dispose() }
    Install-Archive $archive $hash $base $ver
    if ((Get-ArchiveDigest $dll) -ne $originalHash) { throw 'Decoder repair failed' }
    $extra = Join-Path $work 'unexpected.zip'
    [IO.File]::Copy($archive,$extra)
    $edit = [IO.Compression.ZipFile]::Open($extra,[IO.Compression.ZipArchiveMode]::Update)
    try { [void]$edit.CreateEntry('zPlayer/unknown.txt') } finally { $edit.Dispose() }
    Assert-Blocked { Install-Archive $extra (Get-ArchiveDigest $extra) $base $ver }
    if ([IO.File]::Exists((Join-Path $base 'unknown.txt'))) { throw 'Unexpected file installed' }
    # Exercise a real x64 upgrade before publishing. Use the pinned archive
    # as data only and run the candidate after verifying the installed binary.
    if ($env:GITHUB_ACTIONS -eq 'true') {
        $baselines = [ordered]@{
            '1.4.4' = '75dd0059a60a8d745772b3e9772a67329b9492fa21bb612f881ba37ef3956c99'
            '1.5.2' = 'd2647d0c72021a8dae3d7c39dba01122d49ef5b38d3cc6a89ad34631a2f10202'
            '1.5.1' = '92aa400403b4cddbe1f2dbc53cd13cf52cf5f34cec328712db62136b394af667'
            '1.5.0' = 'd9103d890562191085ae9210c362096e5c0dd1b0d77378c01944a142d570df05'
            '1.4.3' = 'b9863422020b124dcbf2976f3ef4c8549b412581d25e958f3c700b972fc300a9'
            '1.4.2' = 'f1f166b2a0516fba6188ebcff00da4152e824b10071fbcf1eed8b647b2c85b1a'
            '1.4.1' = '31260a4c6d5a24f88b3f63b5c9f4ec2cace88fb0e30f8ecffd0ab30d8c5444e3'
            '1.4.0' = '3b48f97f3b1f0199b016fc82fb60a3b5c2004ddd22644c4d8701ca5f910a4c43'
            '0.8.4' = '88f18d1e1a438c4c357782c3fbc5f1296d9f82bfa45a70788f6633bfcb761aa3'
            '1.0.9' = 'cc26bd3314fafd186e9ebfdeca9e9cf254eb341bb4b7ee70508dcda47c727866'
            '1.1.9' = '41f138a78b5c171bf5d233acdd225e4cbb40b5587ecb5d449cc5f75401daec1e'
        }
        foreach ($priorVersion in $baselines.Keys) {
            if ([version]$priorVersion -ge [version]$ver) { continue }
            $prior = Join-Path $work "$priorVersion.zip"
            $previous = Join-Path $work $priorVersion
            $url = "https://github.com/zaxchou/zPlayer/releases/download/v$priorVersion/zPlayer-$priorVersion-Windows-x64-portable.zip"
            curl.exe -fsSL --retry 3 --max-time 90 -o $prior $url
            if ($LASTEXITCODE -or (Get-FileHash $prior).Hash -ne $baselines[$priorVersion]) {
                throw "Invalid $priorVersion baseline"
            }
            Expand-Archive -LiteralPath $prior -DestinationPath $previous
            $dir = Join-Path $previous 'zPlayer'
            $app = Join-Path $dir 'zPlayer.exe'
            $oldVersion = [Diagnostics.FileVersionInfo]::GetVersionInfo($app).ProductVersion
            $asset.browser_download_url = $item.Url
            $upgrade = Select-Update $release $oldVersion
            if ($oldVersion -ne $priorVersion -or $upgrade.Version -ne $ver) { throw 'Upgrade not offered' }
            $sentinel = Join-Path $dir 'local.m3u8'
            [IO.File]::WriteAllText($sentinel, '#EXTM3U')
            Install-Archive $archive $upgrade.Hash $dir $ver
            if ([IO.File]::ReadAllText($sentinel) -ne '#EXTM3U') { throw 'User playlist modified' }
            if ((Get-FileHash $app).Hash -ne (Get-FileHash target/release/zplayer.exe).Hash) { throw 'Upgrade mismatch' }
            $info = New-Object System.Diagnostics.ProcessStartInfo
            $info.FileName = $app
            $info.WorkingDirectory = (Get-Location).Path
            $info.UseShellExecute = $false
            $info.RedirectStandardOutput = $true
            $info.Arguments = '--probe --headless clips/avc-1920x1080.mp4'
            $probe = [Diagnostics.Process]::Start($info)
            try {
                $read = $probe.StandardOutput.ReadToEndAsync()
                if (!$probe.WaitForExit(45000)) {
                    $probe.Kill()
                    throw 'Playback after upgrade timed out'
                }
                $result = $read.Result
                $code = $probe.ExitCode
            } finally { $probe.Dispose() }
            if ($code -ne 0 -or $result -notmatch 'video=1920x1080 ' -or $result -notmatch 'audio=aac') {
                throw "Playback after upgrade failed: $result"
            }
            Write-Host "Upgraded $oldVersion to $ver and verified playback and local playlist"
        }
    }
    Write-Host 'Updater checks passed'
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}
