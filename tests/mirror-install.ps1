# Run in a fresh Windows PowerShell 5.1 process. No repository writes or real keys.
# Only the signed metadata fixture is supplied by the test in live mode.
param([switch]$Live, [switch]$SourceHelper, [switch]$GiteeOnly,
      [ValidatePattern('^[0-9a-f]{64}$')][string]$PublishedSha256)
$ErrorActionPreference = 'Stop'
$env:ZP_ARCH = 'x64'
$env:ZP_PREVIEW = '0'
$env:ZP_TEST_INSTALL = '1'
$env:ZP_PROGRESS = '1'
$env:GH_TOKEN = $null
$env:GITHUB_TOKEN = $null
$env:ZP_PARENT = '2147483000'
if ($PublishedSha256 -and ($Live -or !$SourceHelper)) { throw 'Published mode must use the pinned source without fixtures' }
if ($SourceHelper -and !$Live -and !$PublishedSha256) { throw 'Source-only smoke test needs a live archive' }
$helper = if ($SourceHelper) { Get-Item tools/update.ps1 } else {
    Get-ChildItem target/release/build -Recurse -Filter helper.ps1 | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
}
if (!$helper) { throw 'Missing embedded updater' }
. $helper.FullName
$dir = Join-Path $env:TEMP ('zplayer-mirror-' + [guid]::NewGuid().ToString('N'))
$env:APPDATA = Join-Path $dir 'profile'
$env:LOCALAPPDATA = Join-Path $dir 'local'
$env:ZP_HOME = Join-Path $dir 'player'
$env:ZPLAYER_LOG = Join-Path $dir 'restarted.log'
$profilePath = Join-Path $env:APPDATA 'zPlayer'
[void][IO.Directory]::CreateDirectory($profilePath)
[void][IO.Directory]::CreateDirectory($env:ZP_HOME)
$prefs = Join-Path $profilePath 'settings.ini'
[IO.File]::WriteAllText($prefs,"auto_update=false`nupdate_source=gitee`nvolume=42`n")
$exe = Join-Path $env:ZP_HOME 'zPlayer.exe'
[IO.File]::WriteAllText($exe, 'old player')
$pair = $null
$previousProxy = [Net.WebRequest]::DefaultWebProxy
try {
    # Windows PowerShell 5.1 and the archive transport both use WebRequest.
    # Block GitHub metadata, direct assets and redirected downloads for this process only.
    $deny = [Net.WebProxy]::new('http://127.0.0.1:1',$false,[string[]]@('^https://(?!(?:[a-z0-9-]+\.)*(?:github\.com|githubusercontent\.com|githubassets\.com)(?:[:/]|$))'))
    foreach ($hostName in 'api.github.com','github.com','release-assets.githubusercontent.com') {
        if ($deny.IsBypassed([uri]"https://$hostName/")) { throw "Proxy failed to deny $hostName" }
    }
    if (!$deny.IsBypassed([uri]'https://gitee.com/')) { throw 'Proxy blocked Gitee' }
    [Net.WebRequest]::DefaultWebProxy = $deny
    if ($PublishedSha256) {
        # Use the actual signing pin and anonymous API. Only the old version number
        # is simulated because 1.5.2 did not ship a Gitee updater.
        $env:ZP_CURRENT = '1.5.2'
        $version = (Get-Content Cargo.toml | Select-String '^version = "([0-9.]+)"$').Matches.Groups[1].Value
        if (!$version) { throw 'Missing release version' }
        $hash = $PublishedSha256
        $env:ZP_SOURCE = if ($GiteeOnly) { 'gitee' } else { 'auto' }
    } elseif ($Live) {
        $env:ZP_CURRENT = '1.5.1'
        $version = '1.5.2'
        $hash = 'd2647d0c72021a8dae3d7c39dba01122d49ef5b38d3cc6a89ad34631a2f10202'
        $armHash = 'fb65eff0d3c9728e0c86e7ba444fd0c544a38f20c7baef7596de8e80c747df6a'
        $env:ZP_SOURCE = if ($GiteeOnly) { 'gitee' } else { 'auto' }
        # Exercise the unmodified latest endpoint with the actual embedded trust
        # policy first. Only a recognized validation failure is a valid negative.
        $raw = $null
        try {
            $raw = Read-MirrorRelease
            $null = Get-MirrorItem $raw '0.0.0'
            Write-Host "Production latest signature verified: $($raw.tag_name)"
        } catch {
            if ($_.Exception.Message -notin @('Expected a public stable mirror','No trusted mirror release','Expected one signed update record')) { throw }
            Write-Host "Production release discovery rejected before download: $($_.Exception.Message)"
        }
        for ($attempt=1; $attempt -le 3; $attempt++) {
            try {
                $liveRelease = Microsoft.PowerShell.Utility\Invoke-RestMethod -UseBasicParsing -Uri 'https://gitee.com/api/v5/repos/zaxchou/z-player/releases/tags/v1.5.2' -Headers @{'User-Agent'='zPlayer-Updater'} -TimeoutSec 30
                break
            } catch {
                if ($attempt -ge 3) { throw }
                Start-Sleep -Seconds (6 * $attempt)
            }
        }
        $url = "$mirror/releases/download/v$version/zPlayer-$version-Windows-x64-portable.zip"
        if ($liveRelease.tag_name -cne "v$version" -or $url -cnotin $liveRelease.assets.browser_download_url) {
            throw 'Expected pinned Windows package missing on Gitee'
        }
        Write-Host "Real Gitee API: v$version, prerelease=$($liveRelease.prerelease). Testing a separate signed metadata fixture."
    } else {
        $env:ZP_CURRENT = '1.5.2'
        $version = [Diagnostics.FileVersionInfo]::GetVersionInfo((Get-Item target/release/zplayer.exe).FullName).ProductVersion
        $zipPath = (Get-Item dist/*-x64-portable.zip).FullName
        $hash = Get-ArchiveDigest $zipPath
        $armHash = 'a' * 64
        $env:ZP_SOURCE = 'gitee'
        function Receive-Update($item, $destination) {
            if ($item.Url -cne "$mirror/releases/download/v$version/zPlayer-$version-Windows-x64-portable.zip") { throw 'Wrong URL' }
            [IO.File]::Copy($zipPath, $destination)
        }
    }
    if (!$PublishedSha256) {
        $pair = [Security.Cryptography.RSACryptoServiceProvider]::new(3072)
        $pair.PersistKeyInCsp = $false
        $mirrorModulus = [Convert]::ToBase64String($pair.ExportParameters($false).Modulus)
        $message = "zPlayer-windows-v1 v$version $hash $armHash"
        $sig = [Convert]::ToBase64String($pair.SignData([Text.Encoding]::ASCII.GetBytes($message),
            [Security.Cryptography.HashAlgorithmName]::SHA256, [Security.Cryptography.RSASignaturePadding]::Pkcs1))
        $script:fixture = @{tag_name="v$version"; prerelease=$false; body="$message $sig"}
    }
    $script:blocked = 0
    $script:lookups = 0
    # Allow only release discovery endpoints. A loopback proxy denies GitHub even
    # if the runner is signed in. Never change DNS or system proxy settings.
    function Invoke-RestMethod {
        param([uri]$Uri, [switch]$UseBasicParsing, $MaximumRedirection, $Headers, $TimeoutSec)
        if ($Uri.AbsoluteUri -ceq 'https://api.github.com/repos/zaxchou/zPlayer/releases/latest') {
            $script:blocked++
            return Microsoft.PowerShell.Utility\Invoke-RestMethod -UseBasicParsing -Uri $Uri -Proxy 'http://127.0.0.1:1' -TimeoutSec 3
        }
        if ($PublishedSha256 -and $Uri.AbsoluteUri -cin @(
            'https://gitee.com/api/v5/repos/zaxchou/z-player/releases/latest',
            'https://gitee.com/api/v5/repos/zaxchou/z-player/releases?per_page=20')) {
            $script:lookups++
            return Microsoft.PowerShell.Utility\Invoke-RestMethod @PSBoundParameters
        }
        if ($PublishedSha256 -or $Uri.AbsoluteUri -cne 'https://gitee.com/api/v5/repos/zaxchou/z-player/releases/latest') { throw 'Unexpected endpoint' }
        $script:lookups++
        return $script:fixture
    }
    $env:ZP_MODE = 'fetch'
    $stdout = [Console]::Out
    $lines = [IO.StringWriter]::new()
    try {
        [Console]::SetOut($lines)
        Invoke-ZPlayerUpdate
    } finally { [Console]::SetOut($stdout) }
    $receipt = ($lines.ToString().Trim() -split '\n')[-1].Trim()
    $maxLookups = if ($PublishedSha256) { 3 } else { 1 }
    if ($blocked -ne [int]($env:ZP_SOURCE -eq 'auto') -or $lookups -lt 1 -or $lookups -gt $maxLookups -or $receipt -cne "$version $hash") { throw "Unexpected update route or receipt: $receipt" }
    $env:ZP_MODE = 'install'
    $env:ZP_VERSION = $version
    $env:ZP_HASH = $hash
    Invoke-ZPlayerUpdate
    for ($i=0; $i -lt 100 -and !(Test-Path $env:ZPLAYER_LOG); $i++) { Start-Sleep -Milliseconds 150 }
    $app = Get-Process -Name zPlayer -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
    if (!$app -or !(Test-Path $env:ZPLAYER_LOG)) { throw 'Restart failed' }
    if ([Diagnostics.FileVersionInfo]::GetVersionInfo($exe).ProductVersion -ne $version) { throw 'Wrong installed version' }
    if ((Get-Content $prefs -Raw) -notmatch 'volume=42') { throw 'Preferences changed' }
    if (Test-Path (Join-Path $env:LOCALAPPDATA "zPlayer\updates\$hash.zip")) { throw 'Update cache not cleaned' }
    $kind = if ($PublishedSha256) { 'production signature and archive' } else { "signed test metadata, live Gitee ZIP=$Live" }
    Write-Host "PASS $kind, source=$env:ZP_SOURCE, GitHub blocked=$blocked, mirror lookups=$lookups, installed and restarted $version, retained preferences, removed archive."
} finally {
    [Net.WebRequest]::DefaultWebProxy = $previousProxy
    if ($pair) { $pair.Dispose() }
    Get-Process -Name zPlayer -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force
    Start-Sleep -Milliseconds 400
    [IO.Directory]::Delete($dir, $true)
}
