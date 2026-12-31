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
    $inspect = "$PSScriptRoot/../tools/Read-SurfacePool.ps1"
    $row = '[   0.041][v][vd] Allocated a fixed pool of 18 hw surfaces.'
    [IO.File]::WriteAllLines($log, [string[]]@(("title " + $row), $row.Replace('[vd]','[cplayer]'), $row.Replace('18','0')))
    $empty = & $inspect $log
    if ($empty.FixedPoolEvents -ne 0 -or $null -ne $empty.LargestFixedPool) { throw 'Spurious allocation' }
    [IO.File]::WriteAllLines($log, [string[]]@($row, $row.Replace('18','12'), $row.Replace('[vd]','[vd/ffmpeg]')))
    $pool = & $inspect $log
    if ($pool.FixedPoolEvents -ne 3 -or $pool.LargestFixedPool -ne 18) { throw 'Incorrect fixed pool count' }
} finally { [IO.File]::Delete($log) }
'DXGI name checks passed'
