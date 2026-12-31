# Exercise the PID filter, accounting and unavailable-data behavior without
# claiming the Windows CI runner has a discrete graphics adapter.
$ErrorActionPreference = 'Stop'
$tool = Join-Path $PSScriptRoot '../tools/Measure-VideoMemory.ps1'
function Get-CimInstance {
    param($ClassName, $Filter)
    if ($absent) { throw "Missing GPU provider" }
    if ($ClassName -ne 'Win32_PerfRawData_GPUPerformanceCounters_GPUProcessMemory' -or
        $Filter -notlike "*pid_${PID}_*") { throw 'Unexpected counter request' }
    [pscustomobject]@{Name="pid_${PID}1_luid_0";DedicatedUsage=900MB;SharedUsage=900MB}
    if ($include) {
        [pscustomobject]@{Name="pid_${PID}_luid_0";DedicatedUsage=2MB;SharedUsage=1MB}
        [pscustomobject]@{Name="pid_${PID}_luid_1";DedicatedUsage=3MB;SharedUsage=512KB}
    }
}
$include = $true
$values = & $tool -ProcessId $PID -Samples 1
if ($values.CounterRows -ne 2 -or $values.DedicatedMiB -ne 5 -or
    $values.SharedMiB -ne 1.5 -or $values.WorkingSetMiB -le 0) { throw 'Incorrect totals' }
$include = $false
$values = & $tool -ProcessId $PID -Samples 1
if ($values.CounterRows -ne 0 -or $null -ne $values.DedicatedMiB -or
    $null -ne $values.SharedMiB) { throw 'Missing counters reported as zero usage' }
if (!$values.ProviderAvailable -or $values.Threads -lt 1 -or $values.CpuSeconds -lt 0) {
    throw 'Missing process counters'
}
$absent = $true
$values = & $tool -ProcessId $PID -Samples 1
if ($values.ProviderAvailable -or $values.WorkingSetMiB -le 0 -or $null -ne $values.SharedMiB) {
    throw 'Missing provider should not disable CPU accounting or invent VRAM values'
}
'Video memory accounting passed'
