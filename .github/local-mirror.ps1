# Windows PowerShell 5.1. Keep this file ASCII for compatibility with legacy code pages.
[CmdletBinding()]
param(
    [ValidateSet('Plan','Check','Install','Configure','Once','Status','Remove','Verify')]
    [string]$Mode = 'Plan'
)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'This launcher requires Windows.' }
$taskName = 'zPlayer-Gitee-Mirror'
$root = Join-Path $env:LOCALAPPDATA 'zPlayerMirror'
$launcher = Join-Path $root '.github\local-mirror.ps1'
$secret = Join-Path $root 'gitee.dpapi'
$log = Join-Path $root 'last-run.log'
$systemShell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$account = [Security.Principal.WindowsIdentity]::GetCurrent().Name

function Get-Python {
    foreach ($name in 'py.exe','python.exe') {
        $command = Get-Command $name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if (!$command -or $command.Source -like '*\Microsoft\WindowsApps\*') { continue }
        $opts = @('-I','-c','import sys; assert sys.version_info >= (3,11); print(sys.executable)')
        if ($name -eq 'py.exe') { $opts = @('-3') + $opts }
        $path = & $command.Source @opts
        if ($LASTEXITCODE -eq 0 -and $path -and (Test-Path -LiteralPath $path -PathType Leaf)) { return $path }
    }
    throw 'Install Python 3.11 or newer for this Windows account.'
}

function Save-Token {
    $value = Read-Host 'Gitee projects token (hidden input)' -AsSecureString
    try {
        if ($value.Length -lt 10) { throw 'Token is missing or too short.' }
        ConvertFrom-SecureString -SecureString $value | Set-Content -LiteralPath $secret -Encoding ASCII
    } finally { $value.Dispose() }
}

function Check-Owner {
    $current = Get-ScheduledTask -TaskName $taskName -TaskPath '\' -ErrorAction SilentlyContinue
    if ($current -and ($current.Actions[0].Execute -ne $systemShell -or
        !$current.Actions[0].Arguments.Contains('"' + $launcher + '"'))) {
        throw 'An unrelated scheduled task already has this name.'
    }
    return $current
}

if ($Mode -eq 'Status') {
    $current = Check-Owner
    if ($current) { $current | Get-ScheduledTaskInfo | Format-List LastRunTime,NextRunTime,LastTaskResult }
    else { Write-Host 'Not installed' }
    if (Test-Path $log) { Get-Content $log -Tail 25 }
    return
}
if ($Mode -eq 'Remove') {
    $current = Check-Owner
    if ($current) {
        if ($current.State -eq 'Running') { throw 'Task is running. Wait for it to finish.' }
        Unregister-ScheduledTask -TaskPath '\' -TaskName $taskName -Confirm:$false
    }
    if (Test-Path $secret) { Remove-Item -LiteralPath $secret }
    Write-Host 'Task and encrypted credential removed. Local scripts and logs retained.'
    return
}
$python = Get-Python
$helper = Join-Path $PSScriptRoot 'gitee_mirror.py'
if ($Mode -in 'Plan','Check','Verify') {
    & $python -I $helper $Mode.ToLowerInvariant()
    if ($LASTEXITCODE -ne 0) { throw "Mirror $Mode failed." }
    return
}
if ($Mode -eq 'Install') {
    $current = Check-Owner
    if ($current -and $current.State -eq 'Running') { throw 'Wait for active sync to finish.' }
    if ($PSCommandPath -eq $launcher) { throw 'Install from the reviewed checkout.' }
    & $python -I $helper plan
    if ($LASTEXITCODE -ne 0) { throw 'Read-only preflight failed. No changes made.' }
    $source = Split-Path $PSScriptRoot -Parent
    foreach ($relative in '.github\local-mirror.ps1','.github\gitee_mirror.py','tools\update.ps1') {
        $target = Join-Path $root $relative
        [void][IO.Directory]::CreateDirectory((Split-Path $target -Parent))
        Copy-Item -LiteralPath (Join-Path $source $relative) -Destination $target -Force
    }
    if (!(Test-Path $secret)) { Save-Token }
    $argsText = '-NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy RemoteSigned -File "' + $launcher + '" -Mode Once'
    $action = New-ScheduledTaskAction -Execute $systemShell -Argument $argsText -WorkingDirectory $root
    $timer = New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes(1) -RepetitionInterval (New-TimeSpan -Minutes 15)
    $login = New-ScheduledTaskTrigger -AtLogOn -User $account
    $settings = New-ScheduledTaskSettingsSet -StartWhenAvailable -MultipleInstances IgnoreNew -ExecutionTimeLimit (New-TimeSpan -Hours 3) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
    $user = New-ScheduledTaskPrincipal -UserId $account -LogonType Interactive -RunLevel Limited
    Register-ScheduledTask -Action $action -Trigger @($timer,$login) -Settings $settings -Principal $user -TaskName $taskName -TaskPath '\' -Force | Out-Null
    Write-Host 'Installed for the signed-in user. First check in one minute, then every 15 minutes.'
    return
}
if (!(Test-Path $launcher)) { throw 'Install first.' }
if ($Mode -eq 'Configure') { Save-Token; return }
if ($PSCommandPath -ne $launcher) { & $systemShell -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File $launcher -Mode Once; exit $LASTEXITCODE }
$lock = [IO.File]::Open((Join-Path $root 'running.lock'),'OpenOrCreate','ReadWrite','None')
try {
    $value = Get-Content -LiteralPath $secret -Raw
    $secure = ConvertTo-SecureString -String $value.Trim()
    try {
        $env:GITEE_TOKEN = [Net.NetworkCredential]::new('mirror',$secure).Password
        $env:GH_TOKEN = $null
        $env:ZPLAYER_MIRROR_KEY = $null
        $pem = Join-Path $root 'keys\windows.pem'
        if (!$env:ZPLAYER_MIRROR_KEY_FILE -and (Test-Path -LiteralPath $pem -PathType Leaf)) {
            $env:ZPLAYER_MIRROR_KEY_FILE = $pem
        }
        "Started $(Get-Date -Format s)" | Set-Content -LiteralPath $log -Encoding UTF8
        & $python -I -u $helper poll 2>&1 | ForEach-Object { Add-Content -LiteralPath $log -Value "$_" -Encoding UTF8 }
        if ($LASTEXITCODE -ne 0) { throw "Sync failed ($LASTEXITCODE)." }
        "Finished $(Get-Date -Format s)" | Add-Content -LiteralPath $log -Encoding UTF8
    } finally {
        $env:GITEE_TOKEN = $null
        $secure.Dispose()
    }
} catch {
    "Failed $(Get-Date -Format s): $($_.Exception.Message)" | Add-Content -LiteralPath $log -Encoding UTF8
    throw
} finally { $lock.Dispose() }
