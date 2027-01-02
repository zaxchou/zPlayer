# Disposable Windows runner only. No production credentials, network calls or uploads.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'CI only' }
$base = Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString('N'))
$env:LOCALAPPDATA = Join-Path $base 'Profile Space'
$env:ZPLAYER_MIRROR_KEY_FILE = $null
$source = Join-Path $base 'Checkout Space'
$entry = Join-Path $source '.github\local-mirror.ps1'
$dest = Join-Path $env:LOCALAPPDATA 'zPlayerMirror'
[void][IO.Directory]::CreateDirectory((Split-Path $entry))
[void][IO.Directory]::CreateDirectory((Join-Path $source 'tools'))
Copy-Item "$PSScriptRoot/local-mirror.ps1" $entry
$taskName = 'zPlayer-Gitee-Mirror'
$verify = $taskName + '-Verify'
if (Get-ScheduledTask -TaskName @($taskName,$verify) -ErrorAction SilentlyContinue) { throw 'Not a clean runner' }
function Reject([scriptblock]$action) {
    try { & $action | Out-Null } catch { return }
    throw 'Unexpected acceptance'
}
function Run-Action($task) {
    $action = $task.Actions[0]
    $process = Start-Process -FilePath $action.Execute -ArgumentList $action.Arguments -WorkingDirectory $action.WorkingDirectory -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "Scheduled command failed: $($process.ExitCode)" }
}
$ssl = & $entry -Mode OpenSSL
Reject { & $entry -Mode OpenSSL -OpenSslPath $ssl.Path -OpenSslSha256 ('0'*64) }
$mod = & "$PSScriptRoot/prepare-signing.ps1" -Initialize
$sha = [Security.Cryptography.SHA256]::Create()
$raw = [Convert]::FromBase64String($mod)
$modHash = [BitConverter]::ToString($sha.ComputeHash($raw)).Replace('-','').ToLowerInvariant()
$key = Join-Path $dest 'keys\windows.pem'
$der = Join-Path $base 'test-public.der'
& $ssl.Path pkey -in $key -pubout -outform DER -out $der
if ($LASTEXITCODE) { throw 'Test key export failed' }
$spki = (Get-FileHash $der).Hash.ToLowerInvariant()
$secret = Join-Path $dest 'gitee.dpapi'
ConvertTo-SecureString 'dummy-local-fixture' -AsPlainText -Force | ConvertFrom-SecureString | Set-Content -Encoding ASCII $secret
$before = (Get-FileHash $secret).Hash
$helper = Join-Path $source '.github\gitee_mirror.py'
$client = Join-Path $source 'tools\update.ps1'
# Substitute public test values only in the isolated checkout.
$py = [IO.File]::ReadAllText("$PSScriptRoot/gitee_mirror.py")
$py = $py -replace '(?m)^MODULUS_SHA256 = "[a-f0-9]+"',('MODULUS_SHA256 = "' + $modHash + '"')
$py = $py -replace '(?m)^SPKI_SHA256 = "[a-f0-9]+"',('SPKI_SHA256 = "' + $spki + '"')
[IO.File]::WriteAllText($helper,$py)
$updater = [IO.File]::ReadAllText("$PSScriptRoot/../tools/update.ps1")
$updater = $updater -replace "(?m)(?<=mirrorModulus = ')[A-Za-z0-9+/]{512}",$mod
[IO.File]::WriteAllText($client,$updater)
try {
    & $entry -Mode SelfTest
    & $entry -Mode Install
    $test = Get-ScheduledTask -TaskName $verify
    if ($test.Actions[0].Arguments -notmatch ' -Mode SelfTest ' -or $test.Triggers.Count -ne 1) { throw 'Wrong verification task' }
    if ((Get-FileHash $secret).Hash -ne $before -or (Test-Path (Join-Path $dest '.github'))) { throw 'Changed production data' }
    $stage = Join-Path $dest 'candidate\.github\local-mirror.ps1'
    Reject { & $stage -Mode Once }
    Reject { & $stage -Mode Install -EnableSync }
    $env:ZPLAYER_MIRROR_KEY_FILE = Join-Path $base 'unrelated.pem'
    Reject { & $stage -Mode SelfTest }
    $env:ZPLAYER_MIRROR_KEY_FILE = $null
    Run-Action $test
    # Only exercise the live scheduling path with a network-free replacement.
@'
import os, sys
assert sys.argv[1] in ('self-test','plan','poll')
if sys.argv[1] == 'poll':
    assert os.environ['GITEE_TOKEN']=='dummy-local-fixture'
    assert os.path.isabs(os.environ['ZPLAYER_OPENSSL_EXE'])
    print("Offline task ok")
'@ | Set-Content -Encoding ASCII $helper
    & $entry -Mode Install -EnableSync
    $task = Get-ScheduledTask -TaskName $taskName
    if ($task.Triggers.Count -ne 2 -or $task.Principal.RunLevel -ne 'Limited') { throw 'Wrong principal or triggers' }
    Run-Action $task
    $lines = Get-Content (Join-Path $dest 'last-run.log') -Raw
    if ($lines -notmatch 'Offline task ok' -or $lines -match 'dummy-local-fixture') { throw 'Invalid log' }
    & $entry -Mode Status
} finally {
    Unregister-ScheduledTask -TaskName $verify -Confirm:$false -ErrorAction SilentlyContinue
    if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) { & $entry -Mode Remove }
}
if (Test-Path $secret) { throw 'Credential remained' }
