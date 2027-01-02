# Run on Windows PowerShell 5.1 and pwsh. The RSA key lives only in this test.
$ErrorActionPreference = 'Stop'
$env:ZP_ARCH = 'x64'
if (!$env:ProgramFiles) { $env:ProgramFiles = [IO.Path]::GetTempPath() }
. "$PSScriptRoot/../tools/update.ps1"
$modBytes = [Convert]::FromBase64String($mirrorModulus)
$modStream = [IO.MemoryStream]::new($modBytes)
try {
    if ($modBytes.Length -ne 384 -or (Get-StreamDigest $modStream) -cne '48ddf77648ddadd6ab1c73e463fb42d21cc8f8123b94837f4f5bb76827c0fca5') {
        throw 'Embedded updater pin differs from the MSI-PC handoff'
    }
} finally { $modStream.Dispose() }
function Blocked([scriptblock]$action) {
    try { & $action | Out-Null } catch { return }
    throw 'Expected a rejected update'
}
$work = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($work)
$keyPair = [Security.Cryptography.RSACryptoServiceProvider]::new(3072)
$keyPair.PersistKeyInCsp = $false
try {
    $pub = [Convert]::ToBase64String($keyPair.ExportParameters($false).Modulus)
    $sample = Join-Path $work 'sample'
    [IO.File]::WriteAllText($sample,'windows-x64-package')
    $x64 = Get-ArchiveDigest $sample
    $arm = 'a'*64
    $name = 'zPlayer-1.5.2-Windows-x64-portable.zip'
    $primary = 'https://github.com/zaxchou/zPlayer/releases/download/v1.5.2/' + $name
    $backup = 'https://gitee.com/zaxchou/z-player/releases/download/v1.5.2/' + $name
    $message = "zPlayer-windows-v1 v1.5.2 $x64 $arm"
    $sig = [Convert]::ToBase64String($keyPair.SignData([Text.Encoding]::ASCII.GetBytes($message),
              [Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1))
    $record = "$message $sig"
    $gitee = @{ tag_name='v1.5.2'; prerelease=$false; body=$record }
    $github = @{tag_name='v1.5.2'; assets=@(@{name=$name; digest="sha256:$x64"; browser_download_url=$primary})}
    # Before overriding the real key, prove that it rejects this temporary signer.
    Blocked { Get-MirrorItem $gitee '1.5.1' }
    $mirrorModulus = ''
    Blocked { Get-MirrorItem $gitee '1.5.1' }
    $mirrorModulus = $pub
    $item = Get-MirrorItem $gitee '1.5.1'
    if ($item.Hash -cne $x64 -or $item.Url -cne $backup) { throw 'Bad x64 selection' }
    $arch = 'arm64'
    $item = Get-MirrorItem $gitee '1.5.1'
    if ($item.Hash -cne $arm -or $item.Name -cne $name.Replace('x64','arm64')) { throw 'Bad ARM64 selection' }
    $arch = 'unknown'
    Blocked { Get-MirrorItem $gitee '1.5.1' }
    foreach ($arch in 'arm64','x64') {
        if (Get-MirrorItem $gitee '1.5.2') { throw 'Already up to date' }
        Blocked { Get-MirrorItem $gitee '1.5.3' }
        foreach ($bad in @('', "$record`n$record", "$record`nzPlayer-windows-v1 truncated",
                           $record.Replace($x64,$arm), $record.Replace($arm,$x64),
                           $record.Substring(0,$record.Length-1), $record.Replace('v1.5.2','v1.6.0'))) {
            $gitee.body = $bad
            Blocked { Get-MirrorItem $gitee '1.5.1' }
        }
        $gitee.tag_name = 'v1.6.0'
        Blocked { Get-MirrorItem $gitee '1.5.1' }
        $gitee.tag_name = 'v1.5.2'
        $gitee.body = $record
    }
    $gitee.body = "Notes`r`n$record`r`n"
    $gitee.prerelease = $true
    Blocked { Get-MirrorItem $gitee '1.5.1' }
    $gitee.prerelease = $false
    & {
        function Invoke-RestMethod {
            param($Uri,[switch]$UseBasicParsing,$MaximumRedirection,$Headers,$TimeoutSec)
            if ($Uri -ceq 'https://gitee.com/api/v5/repos/zaxchou/z-player/releases/latest') { throw 'HTTP 500' }
            if ($Uri -cne 'https://gitee.com/api/v5/repos/zaxchou/z-player/releases?per_page=20') { throw 'Unexpected fallback' }
            if ($script:simulateTimeout) { $script:simulateTimeout = $false; throw 'Timeout' }
            return $list
        }
        $list = @(@{ tag_name='v1.5.11'; prerelease=$true }, @{tag_name='v1.5.8';draft=$true;prerelease=$false})
        Blocked { Read-MirrorRelease }
        $script:simulateTimeout = $true
        function Start-Sleep { param($Seconds) if ($Seconds -ne 2) { throw 'Bad retry delay' } }
        $list += $gitee
        $list += @{tag_name='v1.5.1';prerelease=$false}
        if ((Get-MirrorItem (Read-MirrorRelease) '1.5.1').Hash -cne $x64) { throw 'List fallback missed signed version' }
        $list += @{tag_name='v1.5.10';prerelease=$false;body='unsigned'}
        if ((Read-MirrorRelease).tag_name -cne 'v1.5.10') { throw 'Non-numeric release order' }
        Blocked { Get-MirrorItem (Read-MirrorRelease) '1.5.1' }
    }
    function Get-StableRelease { $script:primaryChecks++; if ($offline) { throw 'API unavailable' }; return $github }
    function Read-MirrorRelease { $script:checks++; return $gitee }
    function Receive-Update($item, $destination) {
        $script:attempts += $item.Url
        if ($item.Url -ceq $primary -and $fault -eq 'timeout') { throw 'Timeout' }
        if (($item.Url -ceq $primary -and $fault -eq 'corrupt') -or $fault -eq 'html') {
            [IO.File]::WriteAllText($destination,'<html>Login</html>')
        } else {
            [IO.File]::Copy($sample,$destination)
        }
    }
    foreach ($fault in 'none','timeout','corrupt','html','offline') {
        $offline = $fault -eq 'offline'
        $cache = Join-Path $work $fault
        $script:checks = 0
        $script:attempts = @()
        if ($fault -eq 'html') {
            Blocked { Get-VerifiedUpdate '1.5.1' $cache }
            if (@(Get-ChildItem $cache).Count -ne 0) { throw 'Unverified file retained' }
            continue
        }
        $entry = Get-VerifiedUpdate '1.5.1' $cache
        $expected = if ($offline) { $backup } elseif ($fault -eq 'none') { $primary } else { "$primary $backup" }
        if (($attempts -join ' ') -cne $expected -or $entry.Hash -cne $x64 -or
             $checks -ne [int]($fault -ne 'none') -or
             (Get-ArchiveDigest (Join-Path $cache "$x64.zip")) -cne $x64) { throw "Failed $fault" }
    }
    $script:checks = 0
    $script:primaryChecks = 0
    $script:attempts = @()
    $offline = $false
    $fault = 'none'
    $entry = Get-VerifiedUpdate '1.5.1' (Join-Path $work 'pin-mirror') 'gitee'
    if ($primaryChecks -or $checks -ne 1 -or $attempts.Count -ne 1 -or $entry.Url -cne $backup) {
        throw 'Gitee selection contacted the wrong host'
    }
    # The same cached ZIP must not authorize a source whose manifest is invalid.
    $gitee.body = 'unsigned'
    Blocked { Get-VerifiedUpdate '1.5.1' (Join-Path $work 'pin-mirror') 'gitee' }
    $gitee.body = $record
    $fault = 'timeout'
    $script:checks = 0
    Blocked { Get-VerifiedUpdate '1.5.1' (Join-Path $work 'pin-primary') 'github' }
    $offline = $true
    Blocked { Get-VerifiedUpdate '1.5.1' $cache 'github' }
    Blocked { Get-VerifiedUpdate '1.5.1' $cache 'example.org' }
    if ($checks -or $primaryChecks -ne 2) { throw 'GitHub selection leaked to mirror' }
    $mirrorModulus = ''
    Blocked { Get-VerifiedUpdate '1.5.1' $cache }
    $env:ZP_CURRENT = '1.5.1'
    $env:ZP_MODE = 'fetch'
    $env:ZP_PROGRESS = '1'
    $env:ZP_SOURCE = 'gitee'
    $env:LOCALAPPDATA = $work
    $stdout = [Console]::Out
    $lines = [IO.StringWriter]::new()
    try {
        [Console]::SetOut($lines)
        Invoke-ZPlayerUpdate
    } finally { [Console]::SetOut($stdout) }
    if ($lines.ToString().Trim() -cne 'M') { throw 'Missing mirror failure indication' }
    $offline = $false
    $fault = 'timeout'
    $gitee.tag_name = 'v1.5.1'
    Blocked { Get-VerifiedUpdate '1.5.1' (Join-Path $work 'stale') }
    Write-Host 'Mirror tests passed: signatures, tags, architectures, cache, timeout, corruption, HTML and offline API'
} finally {
    $keyPair.Dispose()
    [IO.Directory]::Delete($work, $true)
}
