# Windows PowerShell 5.1. Keep this file ASCII for compatibility with legacy code pages.
[CmdletBinding()]
param(
    [ValidateSet('OpenSSL','SelfTest','Plan','Check','Install','Configure','Once','Status','Remove','Verify')]
    [string]$Mode = 'Plan',
    [string]$OpenSslPath,
    [string]$OpenSslSha256,
    [switch]$EnableSync
)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'This launcher requires Windows.' }
$taskName = 'zPlayer-Gitee-Mirror'
$root = Join-Path $env:LOCALAPPDATA 'zPlayerMirror'
$launcher = Join-Path $root '.github\local-mirror.ps1'
$candidate = Join-Path $root 'candidate'
if ($PSCommandPath -eq (Join-Path $candidate '.github\local-mirror.ps1') -and $Mode -notin 'SelfTest','OpenSSL') {
    throw 'The staged launcher is limited to offline signing verification.'
}
$secret = Join-Path $root 'gitee.dpapi'
$log = Join-Path $root 'last-run.log'
$systemShell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$account = [Security.Principal.WindowsIdentity]::GetCurrent().Name

function Resolve-OpenSSL {
    # The scheduled task does not inherit the interactive Git shell's PATH.
    # Never execute a bare openssl.exe, or fall back after a pin mismatch.
    $paths = @()
    if ($OpenSslPath) {
        if ($OpenSslPath -notmatch '^[a-zA-Z]:\\' -or $OpenSslPath -match '["\r\n]' -or !$OpenSslSha256) {
            throw 'An explicit OpenSSL requires an absolute local path and SHA-256.'
        }
        $paths += $OpenSslPath
    } else {
        foreach ($base in @($env:ProgramW6432,$env:ProgramFiles)) {
            if (!$base) { continue }
            foreach ($file in 'Git\usr\bin\openssl.exe','Git\mingw64\bin\openssl.exe','OpenSSL-Win64\bin\openssl.exe') {
                $paths += Join-Path $base $file
            }
        }
    }
    foreach ($candidate in $paths) {
        if (!(Test-Path -LiteralPath $candidate -PathType Leaf)) { continue }
        $exe = Get-Item -LiteralPath $candidate
        if ($exe.Name -ne 'openssl.exe' -or ($exe.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Unexpected OpenSSL file.'
        }
        $digest = (Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($OpenSslSha256 -and $digest -ne $OpenSslSha256) { throw 'OpenSSL changed. Recheck the installation.' }
        return [pscustomobject]@{ Path=$exe.FullName; SHA256=$digest }
    }
    throw 'No system Git/OpenSSL installation found. Supply -OpenSslPath and -OpenSslSha256.'
}

function Set-SigningEnvironment {
    $pem = Join-Path $root 'keys\windows.pem'
    if ($env:ZPLAYER_MIRROR_KEY_FILE -and $env:ZPLAYER_MIRROR_KEY_FILE -ne $pem) {
        throw 'Conflicting key path. Use the enrolled task account and its default signing key.'
    }
    $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User
    foreach ($path in @($root,(Split-Path $pem -Parent),$pem)) {
        $item = Get-Item -LiteralPath $path -Force
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Linked key directory or file.' }
        if ($path -eq $root) { continue }
        $acl = Get-Acl -LiteralPath $path
        $rules = $acl.GetAccessRules($true,$true,[Security.Principal.SecurityIdentifier])
        if (!$acl.GetOwner([Security.Principal.SecurityIdentifier]).Equals($sid)) { throw "Unexpected key owner (directory=$($item.PSIsContainer))." }
        if ($item.PSIsContainer -and !$acl.AreAccessRulesProtected) { throw 'Key directory inherits permissions.' }
        if ($rules.Count -ne 1 -or !$rules[0].IdentityReference.Equals($sid) -or $rules[0].AccessControlType -ne 'Allow') {
            throw "Unexpected key ACL (directory=$($item.PSIsContainer), entries=$($rules.Count))."
        }
    }
    $env:ZPLAYER_MIRROR_KEY = $null
    $env:ZPLAYER_MIRROR_KEY_FILE = $pem
    $env:ZPLAYER_OPENSSL_EXE = $ssl.Path
    $env:ZPLAYER_OPENSSL_SHA256 = $ssl.SHA256
}

if ($Mode -eq 'OpenSSL') { Resolve-OpenSSL; return }
if ($EnableSync -and $Mode -ne 'Install') { throw 'Use -EnableSync only with Install.' }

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
    if ($current -and ($current.Actions.Count -ne 1 -or
        $current.Principal.UserId -notin @($account,[Security.Principal.WindowsIdentity]::GetCurrent().User.Value,$env:USERNAME) -or
        $current.Actions[0].Execute -ne $systemShell -or
        !$current.Actions[0].Arguments.Contains('"' + $launcher + '"'))) {
        throw 'An unrelated scheduled task already has this name.'
    }
    return $current
}

if ($Mode -eq 'Status') {
    $current = Check-Owner
    if ($current) {
        $current | Get-ScheduledTaskInfo | Format-List LastRunTime,NextRunTime,LastTaskResult
    }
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
if ($Mode -eq 'Once') {
    $task = Check-Owner
    if (!$task -or $task.Actions[0].Arguments -notmatch ' -Mode Once ' -or $PSCommandPath -ne $launcher) {
        throw 'Live sync is not enabled on this installation.'
    }
    if (!$OpenSslPath -or !$OpenSslSha256) { throw 'Use the registered task with its pinned executable.' }
}
$python = Get-Python
$helper = Join-Path $PSScriptRoot 'gitee_mirror.py'
if ($Mode -in 'Plan','Check','Verify') {
    & $python -I $helper $Mode.ToLowerInvariant()
    if ($LASTEXITCODE -ne 0) { throw "Mirror $Mode failed." }
    return
}
if ($Mode -eq 'Configure') {
    if (!(Test-Path $launcher)) { throw 'Install first.' }
    Save-Token
    return
}
$ssl = Resolve-OpenSSL
Set-SigningEnvironment
if ($Mode -in 'SelfTest','Install') {
    & $python -I $helper self-test
    if ($LASTEXITCODE -ne 0) { throw 'Local signing or verification failed.' }
    if ($Mode -eq 'SelfTest') { return }
}
if ($Mode -eq 'Install') {
    # Stage under a distinct task and directory. Never pause the live mirror in a dry run.
    $targetRoot = $root
    if (!$EnableSync) {
        $taskName += '-Verify'
        $targetRoot = $candidate
        $launcher = Join-Path $targetRoot '.github\local-mirror.ps1'
    }
    $current = Check-Owner
    if ($current -and $current.State -eq 'Running') { throw 'Wait for active sync to finish.' }
    if ($PSCommandPath -eq $launcher) { throw 'Install from the reviewed checkout.' }
    if ($EnableSync -and $current -and $current.State -ne 'Disabled') { throw 'Disable the existing task before replacing its files.' }
    if ($EnableSync) {
        & $python -I $helper plan
        if ($LASTEXITCODE -ne 0) { throw 'Read-only preflight failed. No changes made.' }
        if (!(Test-Path $secret)) { Save-Token }
    }
    foreach ($path in @($targetRoot,(Join-Path $targetRoot '.github'),(Join-Path $targetRoot 'tools'))) {
        if ((Test-Path -LiteralPath $path) -and ((Get-Item -LiteralPath $path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Refusing linked installation directory.'
        }
    }
    $source = Split-Path $PSScriptRoot -Parent
    foreach ($relative in '.github\local-mirror.ps1','.github\gitee_mirror.py','tools\update.ps1') {
        $target = Join-Path $targetRoot $relative
        [void][IO.Directory]::CreateDirectory((Split-Path $target -Parent))
        if ((Test-Path -LiteralPath $target) -and ((Get-Item -LiteralPath $target -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Refusing linked installation file.'
        }
        $original = Join-Path $source $relative
        Copy-Item -LiteralPath $original -Destination $target -Force
        if ((Get-FileHash -LiteralPath $target).Hash -ne (Get-FileHash -LiteralPath $original).Hash) { throw 'Copy failed verification.' }
    }
    $runMode = if ($EnableSync) { 'Once' } else { 'SelfTest' }
    $argsText = '-NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy RemoteSigned -File "' + $launcher +
        '" -Mode ' + $runMode + ' -OpenSslPath "' + $ssl.Path + '" -OpenSslSha256 ' + $ssl.SHA256
    $action = New-ScheduledTaskAction -Execute $systemShell -Argument $argsText -WorkingDirectory $targetRoot
    if ($EnableSync) {
        $timer = New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes(1) -RepetitionInterval (New-TimeSpan -Minutes 15)
        $triggers = @($timer,(New-ScheduledTaskTrigger -AtLogOn -User $account))
    } else {
        $triggers = @(New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes(1))
    }
    $settings = New-ScheduledTaskSettingsSet -StartWhenAvailable -MultipleInstances IgnoreNew -ExecutionTimeLimit (New-TimeSpan -Hours 3) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
    $user = New-ScheduledTaskPrincipal -UserId $account -LogonType Interactive -RunLevel Limited
    Register-ScheduledTask -Action $action -Trigger $triggers -Settings $settings -Principal $user -TaskName $taskName -TaskPath '\' -Force | Out-Null
    Write-Host "Installed $runMode for the signed-in user. First check in one minute."
    return
}
$lock = [IO.File]::Open((Join-Path $root 'running.lock'),'OpenOrCreate','ReadWrite','None')
try {
    $value = Get-Content -LiteralPath $secret -Raw
    $secure = ConvertTo-SecureString -String $value.Trim()
    try {
        $env:GITEE_TOKEN = [Net.NetworkCredential]::new('mirror',$secure).Password
        $env:GH_TOKEN = $null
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
