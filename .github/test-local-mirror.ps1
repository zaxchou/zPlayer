# Disposable hosted Windows runner only. Use an offline helper and dummy token.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'CI only' }
$base = Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString('N'))
$env:LOCALAPPDATA = Join-Path $base 'Profile Space'
$source = Join-Path $base 'Checkout Space'
$entry = Join-Path $source '.github\local-mirror.ps1'
$dest = Join-Path $env:LOCALAPPDATA 'zPlayerMirror'
[void][IO.Directory]::CreateDirectory((Split-Path $entry))
[void][IO.Directory]::CreateDirectory((Join-Path $source 'tools'))
[void][IO.Directory]::CreateDirectory($dest)
Copy-Item "$PSScriptRoot/local-mirror.ps1" $entry
Copy-Item "$PSScriptRoot/../tools/update.ps1" (Join-Path $source 'tools')
@'
import os, sys
assert sys.argv[1] in ('plan','poll')
if sys.argv[1] == 'poll':
    assert os.environ['GITEE_TOKEN']=='dummy-local-fixture'
    print("Offline task ok")
'@ | Set-Content -Encoding ASCII (Join-Path $source '.github\gitee_mirror.py')
$secret = Join-Path $dest 'gitee.dpapi'
ConvertTo-SecureString 'dummy-local-fixture' -AsPlainText -Force | ConvertFrom-SecureString | Set-Content -Encoding ASCII $secret
if (Get-ScheduledTask -TaskName 'zPlayer-Gitee-Mirror' -ErrorAction SilentlyContinue) { throw 'Not a clean runner' }
try {
    & $entry -Mode Plan
    & $entry -Mode Install
    $task = Get-ScheduledTask -TaskName 'zPlayer-Gitee-Mirror'
    if ($task.Triggers.Count -ne 2 -or $task.Principal.RunLevel -ne 'Limited') { throw 'Wrong principal or triggers' }
    $action = $task.Actions[0]
    $process = Start-Process -FilePath $action.Execute -ArgumentList $action.Arguments -WorkingDirectory $action.WorkingDirectory -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw 'Scheduled command failed' }
    $lines = Get-Content (Join-Path $dest 'last-run.log') -Raw
    if ($lines -notmatch 'Offline task ok' -or $lines -match 'dummy-local-fixture') { throw 'Invalid log' }
    & $entry -Mode Status
} finally { & $entry -Mode Remove }
if (Test-Path $secret) { throw 'Credential remained' }
