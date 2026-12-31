# Optional external sampling. Never launch a monitoring loop inside the player.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateRange(1,2147483647)][int] $ProcessId,
    [ValidateRange(1,600)][int] $Samples = 10
)
$ErrorActionPreference = 'Stop'
$process = Get-Process -Id $ProcessId
$started = $process.StartTime
$prefix = "pid_${ProcessId}_"
$class = 'Win32_PerfRawData_GPUPerformanceCounters_GPUProcessMemory'
$available = $true
for ($i = 0; $i -lt $Samples; $i++) {
    if ($i) { Start-Sleep -Milliseconds 1000 }
    $process.Refresh()
    if ($process.HasExited -or $process.StartTime -ne $started) { break }
    $rows = @()
    if ($available) {
        try {
            $rows = @(Get-CimInstance -ClassName $class -Filter "Name LIKE '${prefix}%'" |
                Where-Object { $_.Name.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase) })
        } catch {
            # The GPU provider is optional on VMs and older display drivers.
            # Continue reporting process resources, keeping GPU readings null.
            Write-Warning 'GPU counters are unavailable. Recording process resources only.'
            $available = $false
        }
    }
    if ($process.HasExited) { break }
    $dedicated = $shared = $null
    if ($rows.Count -gt 0) {
        [double]$d = 0
        [double]$s = 0
        foreach ($row in $rows) {
            if ($null -eq $row.DedicatedUsage -or $null -eq $row.SharedUsage) {
                throw 'Incomplete Windows GPU process counters'
            }
            $d += $row.DedicatedUsage
            $s += $row.SharedUsage
        }
        $dedicated = [math]::Round($d / 1MB, 2)
        $shared = [math]::Round($s / 1MB, 2)
    }
    [pscustomobject]@{
        Time = [DateTime]::UtcNow.ToString('o')
        ProcessId = $ProcessId
        ProviderAvailable = $available
        CounterRows = $rows.Count
        PrivateMiB = [math]::Round($process.PrivateMemorySize64 / 1MB, 2)
        Handles = $process.HandleCount
        Threads = $process.Threads.Count
        CpuSeconds = [math]::Round($process.TotalProcessorTime.TotalSeconds, 3)
        DedicatedMiB = $dedicated
        SharedMiB = $shared
        WorkingSetMiB = [math]::Round($process.WorkingSet64 / 1MB, 2)
    }
}
