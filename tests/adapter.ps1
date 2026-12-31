# Synthetic log samples, not hardware performance results.
$ErrorActionPreference = 'Stop'
$log = [IO.Path]::GetTempFileName()
try {
    $check = "$PSScriptRoot/../tools/Confirm-Adapter.ps1"
    $prefix = '[   0.841][v][vo/gpu/d3d11] Device Name: '
    foreach ($name in 'Intel(R) Arc(TM)', 'AMD Radeon RX', 'NVIDIA GeForce RTX') {
        [IO.File]::WriteAllText($log, $prefix + $name)
        if ((& $check $log $name) -ne $name) { throw 'Missing DXGI name' }
        foreach ($bad in '', ('media ' + $prefix + $name), ($prefix + 'Other'),
            ($prefix + $name + "`n" + $prefix + 'Other')) {
            [IO.File]::WriteAllText($log, $bad)
            $rejected = $false
            try { & $check $log $name } catch { $rejected = $true }
            if (!$rejected) { throw 'Unconfirmed GPU accepted' }
        }
    }
} finally { [IO.File]::Delete($log) }
'DXGI name checks passed'
