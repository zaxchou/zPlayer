# MSI-PC only. This wrapper is not copied into the scheduled task.
[CmdletBinding()]
param(
    [ValidateSet('Preflight','Switch','Verify','Rollback')]
    [string]$Mode = 'Preflight',
    [string]$BackupId,
    [string]$BackupHash
)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT' -or $PSVersionTable.PSEdition -ne 'Desktop') { throw 'Use Windows PowerShell 5.1.' }
$name = 'zPlayer-Gitee-Mirror'
$root = Join-Path $env:LOCALAPPDATA 'zPlayerMirror'
$src = Split-Path $PSScriptRoot -Parent
$entry = Join-Path $src '.github\local-mirror.ps1'
$installed = Join-Path $root '.github\local-mirror.ps1'
$shell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$account = [Security.Principal.WindowsIdentity]::GetCurrent()
$files = @{
    '.github\local-mirror.ps1' = 'a31bd2e91cd1a2a7a7168f721239b4c1de80f4378703541968f253df55eaa2d1'
    '.github\gitee_mirror.py' = '519918b092e67b47e85295c22cd8975aa105d0cbc9a8021a4fd2fd736eced750'
    'tools\update.ps1' = '8c04639c6e206c4c5cb09dd5f4d73a0d6c21493f832b87d78123ff7312f8df99'
}
$baseline = 'v1.5.2 already published. Metadata only, no packages transferred.'
function Assert-Local([string]$path) {
    if ((Get-Item -LiteralPath $path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw 'Unexpected linked directory or file.'
    }
}
function Get-Hashes([string]$dir) {
    Assert-Local $dir
    $values = @{}
    foreach ($rel in $files.Keys) {
        $file = Join-Path $dir $rel
        Assert-Local (Split-Path $file -Parent)
        Assert-Local $file
        $values[$rel] = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash
    }
    return $values
}
function Confirm-Files([string]$dir, $expected) {
    $actual = Get-Hashes $dir
    foreach ($rel in $files.Keys) {
        if ($actual[$rel] -ne $expected[$rel]) { throw "Hash mismatch: $rel" }
    }
}
function Get-ManagedTask {
    $t = Get-ScheduledTask -TaskPath '\' -TaskName $name
    $a = $t.Actions[0]
    if ($t.Principal.UserId -notin @($account.Name,$account.User.Value,$env:USERNAME) -or
        $t.Principal.RunLevel -ne 'Limited' -or $t.Principal.LogonType -ne 'Interactive' -or
        $t.Actions.Count -ne 1 -or $a.Execute -ne $shell -or $a.WorkingDirectory -ne $root -or
        !$a.Arguments.Contains('"' + $installed + '" -Mode Once')) {
        throw 'Unexpected task or principal.'
    }
    return $t
}
function Stop-Scheduling {
    $t = Get-ManagedTask
    if ($t.State -notin 'Ready','Disabled') { throw 'Task busy. Wait for completion.' }
    $enabled = $t.State -ne 'Disabled'
    if ($enabled) { Disable-ScheduledTask -TaskPath '\' -TaskName $name | Out-Null }
    try {
        if ((Get-ManagedTask).State -ne 'Disabled') { throw 'Schedule still active.' }
        return [IO.File]::Open((Join-Path $root 'running.lock'),'OpenOrCreate','ReadWrite','None')
    } catch {
        if ($enabled) { Enable-ScheduledTask -TaskPath '\' -TaskName $name | Out-Null }
        throw
    }
}
function Copy-Scripts([string]$from,[string]$to) {
    foreach ($rel in $files.Keys) {
        $dst = Join-Path $to $rel
        [void][IO.Directory]::CreateDirectory((Split-Path $dst -Parent))
        Copy-Item -LiteralPath (Join-Path $from $rel) -Destination $dst -Force
    }
}
function Restore-Task([string]$dir,[string]$digest) {
    Assert-Local $dir
    $manifest = Join-Path $dir 'manifest.json'
    $xml = Join-Path $dir 'task.xml'
    Assert-Local $manifest
    Assert-Local $xml
    if ((Get-FileHash $manifest).Hash -ne $digest) { throw 'Backup manifest mismatch.' }
    $data = Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json
    if ((Get-FileHash $xml).Hash -ne $data.xml) { throw 'Task XML mismatch.' }
    $hashes = @{}
    foreach ($rel in $files.Keys) { $hashes[$rel] = $data.files.$rel }
    Confirm-Files $dir $hashes
    $null = Get-Hashes $root
    $lock = Stop-Scheduling
    try {
        Copy-Scripts $dir $root
        Confirm-Files $root $hashes
        Register-ScheduledTask -TaskName $name -TaskPath '\' -Xml ([IO.File]::ReadAllText($xml)) -Force | Out-Null
        if (!(Get-ManagedTask).Settings.Enabled) { throw 'Previous task is not enabled.' }
    } finally { $lock.Dispose() }
    Write-Host 'Restored original task definition and three verified files.'
}
Assert-Local $root
$live = Get-ManagedTask
if ($Mode -eq 'Rollback') {
    if ($BackupId -notmatch '^[a-f0-9]{32}$' -or $BackupHash -notmatch '^[a-f0-9]{64}$') { throw 'Supply backup ID and manifest hash.' }
    Restore-Task (Join-Path $root "rollback-$BackupId") $BackupHash
    return
}
if ($live.State -ne 'Ready') { throw 'Require an enabled, idle live task.' }
Assert-Local (Join-Path $root 'gitee.dpapi')
Confirm-Files $src $files
Confirm-Files (Join-Path $root 'candidate') $files
$test = Get-ScheduledTask -TaskPath '\' -TaskName "$name-Verify"
$info = Get-ScheduledTaskInfo -TaskPath '\' -TaskName $test.TaskName
if ($test.State -in 'Running','Queued' -or $info.LastTaskResult -ne 0 -or
    $test.Actions[0].Arguments -notmatch ' -Mode SelfTest -OpenSslPath "([^"]+)" -OpenSslSha256 ([0-9a-f]{64})$') {
    throw 'Validate the independent task first.'
}
$pinned = @{ OpenSslPath=$Matches[1]; OpenSslSha256=$Matches[2] }
& $entry -Mode SelfTest @pinned
if ($Mode -eq 'Verify') {
    Confirm-Files $root $files
    if ($BackupId -notmatch '^[a-f0-9]{32}$') { throw 'Supply the cutover backup ID.' }
    $since = (Get-Item -LiteralPath (Join-Path $root "rollback-$BackupId\manifest.json")).LastWriteTime
    $info = Get-ScheduledTaskInfo -TaskPath '\' -TaskName $name
    $log = Join-Path $root 'last-run.log'
    $lines = Get-Content -LiteralPath $log
    if ($info.LastTaskResult -ne 0 -or $info.LastRunTime -lt $since.AddSeconds(-2) -or (Get-Item $log).LastWriteTime -lt $since -or
        $info.NextRunTime -le (Get-Date) -or $live.Triggers.Count -ne 2 -or
        !($live.Triggers | Where-Object { $_.Repetition.Interval -eq 'PT15M' }) -or
        !($live.Triggers | Where-Object { $_.CimClass.CimClassName -eq 'MSFT_TaskLogonTrigger' }) -or
        !$live.Actions[0].Arguments.Contains(' -OpenSslPath "' + $pinned.OpenSslPath + '" -OpenSslSha256 ' + $pinned.OpenSslSha256) -or
        $lines -cnotcontains $baseline -or $lines[-1] -notlike 'Finished *' -or
        ($lines -match 'Uploading|Downloading|Failed')) { throw 'Live task verification failed.' }
    Write-Host 'Verified v1.5.2 metadata-only run and pinned schedule.'
    return
}
# Only a no-op poll is acceptable during cutover, never a pending release.
$plan = @(& $entry -Mode Plan)
if ($plan -cnotcontains $baseline) { throw 'Expected v1.5.2 metadata-only plan. No changes.' }
if ($Mode -eq 'Preflight') { Write-Host 'Preflight OK. No task changes.'; return }
$id = [guid]::NewGuid().ToString('N')
$backup = Join-Path $root "rollback-$id"
$old = Get-Hashes $root
[void][IO.Directory]::CreateDirectory($backup)
$xml = Join-Path $backup 'task.xml'
[IO.File]::WriteAllText($xml,(Export-ScheduledTask -TaskName $name -TaskPath '\'),[Text.Encoding]::Unicode)
Copy-Scripts $root $backup
Confirm-Files $backup $old
$manifest = Join-Path $backup 'manifest.json'
@{files=$old;xml=(Get-FileHash $xml).Hash} | ConvertTo-Json | Set-Content $manifest -Encoding UTF8
$hash = (Get-FileHash $manifest).Hash
Write-Host "Rollback reference: -BackupId $id -BackupHash $hash"
$lock = Stop-Scheduling
try {
    try {
        Confirm-Files $root $old
        & $entry -Mode Install -EnableSync @pinned
        Confirm-Files $root $files
        $new = Get-ManagedTask
        if (!$new.Settings.Enabled -or $new.Triggers.Count -ne 2) { throw 'Invalid schedule.' }
    } finally { $lock.Dispose() }
} catch {
    Restore-Task $backup $hash
    throw
}
Write-Host 'Registration complete. Wait for the scheduled run before Verify.'
