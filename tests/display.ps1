# Run on a disposable native Windows desktop. Each trial starts a fresh process.
param([string]$PlayerPath)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Viewport {
    [StructLayout(LayoutKind.Sequential)]
    struct Rect { public int left, top, right, bottom; }
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr w, out Rect r);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr w, out Rect r);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr w, IntPtr z, int x, int y, int width, int height, uint flags);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr w, int index);
    [DllImport("user32.dll")] static extern int SetWindowLongW(IntPtr w, int index, int value);
    [DllImport("user32.dll")] static extern int GetSystemMetrics(int index);
    [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr w, int mode);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr w);
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr w, uint msg, IntPtr key, IntPtr flags);
    [DllImport("user32.dll")] static extern uint MapVirtualKeyW(uint key, uint kind);
    public static void Tap(IntPtr w, int vk) {
        int bits = 1 | ((int)MapVirtualKeyW((uint)vk, 0) << 16);
        if (!PostMessageW(w, 0x100, (IntPtr)vk, (IntPtr)bits) ||
            !PostMessageW(w, 0x101, (IntPtr)vk, (IntPtr)(bits | unchecked((int)0xc0000000))))
            throw new Exception("Could not send key");
    }
    static Rect Bounds(IntPtr w) {
        Rect r;
        if (!GetWindowRect(w, out r)) throw new Exception("Player window missing");
        return r;
    }
    public static void Mini(IntPtr w) {
        Rect old = Bounds(w);
        Console.WriteLine("Original {0}x{1}",old.right-old.left,old.bottom-old.top);
        int frame = GetWindowLongW(w,-16) & 0xc00000;
        int pin = GetWindowLongW(w,-20) & 8;
        Tap(w,119); // F8
        System.Threading.Thread.Sleep(1000);
        Rect small = Bounds(w);
        Console.WriteLine("Mini {0}x{1}", small.right-small.left, small.bottom-small.top);
        if ((GetWindowLongW(w,-20) & 8) == 0 ||
            (GetWindowLongW(w,-16) & 0xc00000) != 0 || small.right <= small.left ||
            small.bottom <= small.top || small.right-small.left >= old.right-old.left)
            throw new Exception("Expected a smaller frameless topmost video");
        if (Math.Abs((small.right-small.left)*9.0/16-(small.bottom-small.top))>2)
            throw new Exception("Mini client area does not match the video aspect");
        Tap(w,119);
        System.Threading.Thread.Sleep(1000);
        Rect back = Bounds(w);
        Console.WriteLine("Restored {0}x{1} frame {2}->{3} pin {4}->{5}",back.right-back.left,
            back.bottom-back.top, frame, GetWindowLongW(w,-16) & 0xc00000, pin, GetWindowLongW(w,-20) & 8);
        if ((GetWindowLongW(w,-16) & 0xc00000) != frame || (GetWindowLongW(w,-20) & 8) != pin ||
            Math.Abs((back.right-back.left)-(old.right-old.left)) > 3 ||
            Math.Abs((back.bottom-back.top)-(old.bottom-old.top)) > 3)
            throw new Exception("Window state lost on mini exit");
    }
    public static void Borderless(IntPtr w) {
        // Hosted desktops can be only 1024x768. Overlapped windows are
        // constrained by SM_CXMAXTRACK. Use a borderless popup for both test
        // processes so the swap chain can extend outside the physical desktop.
        Console.WriteLine("Desktop {0}x{1}", GetSystemMetrics(0), GetSystemMetrics(1));
        int style = GetWindowLongW(w, -16);
        int popup = (style & ~0x00cf0000) | unchecked((int)0x80000000);
        if (SetWindowLongW(w, -16, popup) == 0 || !SetWindowPos(w, IntPtr.Zero, 0, 0, 640, 360, 0x24))
            throw new Exception("Cannot configure test viewport");
    }
    public static void Resize(IntPtr w, int x, int y) {
        Rect a, b;
        for (int i=0; i<6; i++) {
            if (!GetWindowRect(w, out a) || !GetClientRect(w, out b) ||
                !SetWindowPos(w, IntPtr.Zero, 0, 0, x+a.right-a.left-b.right, y+a.bottom-a.top-b.bottom, 4))
                throw new Exception("Resize failed");
            System.Threading.Thread.Sleep(100);
            if (GetClientRect(w, out b) && b.right == x && b.bottom == y) return;
            Console.WriteLine("Requested {0}x{1}, received {2}x{3}",x,y,b.right,b.bottom);
        }
        throw new Exception("Could not obtain requested client size");
    }
}
'@
$env:APPDATA = Join-Path $env:RUNNER_TEMP 'display-test'
New-Item -ItemType Directory -Force "$env:APPDATA/zPlayer" | Out-Null
"language=en`ntheme=light`nresume=false`nauto_update=false" | Set-Content "$env:APPDATA/zPlayer/settings.ini" -Encoding ascii
$baseline = $env:BASELINE_VERSION
if (-not $baseline) { $baseline = 'baseline' }
$bins = @{$baseline = 'baseline/zPlayer/zPlayer.exe'; 'candidate' = 'candidate/zPlayer.exe'}
$rows = @()
function Measure-Window($build) {
    $finished = $false
    $env:ZPLAYER_LOG = Join-Path $env:RUNNER_TEMP "display-$build.log"
    $app = Start-Process -FilePath (Resolve-Path $bins[$build]).Path -PassThru
    try {
        for ($n = 0; $n -lt 100; $n++) {
            Start-Sleep -Milliseconds 100
            $app.Refresh()
            if ($app.HasExited) { throw 'Player exited' }
            $hwnd = $app.MainWindowHandle
            if ($hwnd -ne [IntPtr]::Zero) { break }
        }
        if ($hwnd -eq [IntPtr]::Zero) { throw 'Missing window' }
        $dpi = [Viewport]::GetDpiForWindow($hwnd)
        Write-Host "$build DPI=$dpi"
        [Viewport]::Borderless($hwnd)
        Start-Sleep -Milliseconds 900
        $app.Refresh()
        $startCpu = $app.TotalProcessorTime.TotalMilliseconds
        $sizes = '640x360','1280x720','1366x768','1920x1080','1080x1920','2560x1440','3440x1440','3840x2160'
        foreach ($size in $sizes) {
            $w, $h = $size.Split('x')
            [Viewport]::Resize($hwnd, [int]$w, [int]$h)
            Start-Sleep -Milliseconds 500
        }
        Start-Sleep -Milliseconds 750
        $app.Refresh()
        $resize = $app.TotalProcessorTime.TotalMilliseconds - $startCpu
        $peak = $app.PeakWorkingSet64
        $before = $app.TotalProcessorTime.TotalMilliseconds
        Start-Sleep -Milliseconds 2000
        $app.Refresh()
        $idle = $app.TotalProcessorTime.TotalMilliseconds - $before
        if ($app.HasExited) { throw 'Window closed during test' }
        $finished = $true
        return [ordered]@{
            resize_cpu_ms = $resize
            resize_peak_MiB = $peak / 1MB
            idle_cpu_ms = $idle
            idle_ws_MiB = $app.WorkingSet64 / 1MB
            idle_private_MiB = $app.PrivateMemorySize64 / 1MB
        }
    } finally {
        if (!$app.HasExited) {
            $null = $app.CloseMainWindow()
            if (!$app.WaitForExit(5000)) { $app.Kill(); $app.WaitForExit() }
        }
        $log = Get-Content $env:ZPLAYER_LOG -Raw
        $log -split '\n' | Where-Object { $_ -match 'Window size:|DPI detected' } | ForEach-Object { Write-Host $_ }
        if ($finished) {
            foreach ($size in $sizes) {
                if (!$log.Contains("Window size: $size ")) { throw "Missing output size $size" }
            }
        }
        Remove-Item Env:ZPLAYER_LOG
    }
}
# Sample a packaged process, verifying real playback across EOF boundaries.
function Measure-Loop($build) {
    $folder = Join-Path $env:APPDATA 'zPlayer'
    $prefs = Join-Path $folder 'settings.ini'
    $saved = [IO.File]::ReadAllBytes($prefs)
    $env:ZPLAYER_LOG = Join-Path $env:RUNNER_TEMP "loop-$build-$PID.log"
    $app = $null
    try {
        Add-Content -LiteralPath $prefs -Value 'repeat=true' -Encoding ascii
        $app = Start-Process -FilePath (Resolve-Path $bins[$build]).Path -ArgumentList '--new-window','.github/compare/video-only.mp4' -PassThru
        $watch = [Diagnostics.Stopwatch]::StartNew()
        foreach ($sample in 1..6) {
            Start-Sleep -Seconds 5
            $app.Refresh()
            if ($app.HasExited -or !$app.Responding) { throw 'Looping player stopped responding' }
            $row = [ordered]@{
                elapsed = $watch.Elapsed.TotalSeconds
                cpu_s = $app.TotalProcessorTime.TotalSeconds
                working_set = $app.WorkingSet64
                private_bytes = $app.PrivateMemorySize64
                handles = $app.HandleCount
                threads = $app.Threads.Count
            }
            Write-Host "Loop sample $($row | ConvertTo-Json -Compress)"
        }
        [Viewport]::Mini($app.MainWindowHandle)
        [Viewport]::Tap($app.MainWindowHandle,120) # F9, enter mini with pin already active
        Start-Sleep -Milliseconds 450
        [Viewport]::Mini($app.MainWindowHandle)
        [Viewport]::Tap($app.MainWindowHandle,120)
        $null = $app.CloseMainWindow()
        if (!$app.WaitForExit(5000)) { throw 'Loop player did not quit' }
        $count = @(Select-String -Path $env:ZPLAYER_LOG -SimpleMatch 'playback restart complete').Count
        if ($count -lt 3 -or $count -gt 6) { throw "Unexpected loop count $count for 8-second video" }
        Write-Host "Playback restarts $count"
    } finally {
        if ($app -and !$app.HasExited) { $app.Kill(); $app.WaitForExit() }
        [IO.File]::WriteAllBytes($prefs, $saved)
        Remove-Item Env:ZPLAYER_LOG
    }
}
function Measure-Minimized($build) {
    $app = Start-Process -FilePath (Resolve-Path $bins[$build]).Path -ArgumentList '--new-window','.github/compare/video-only.mp4' -PassThru
    try {
        for ($n = 0; $n -lt 100; $n++) {
            Start-Sleep -Milliseconds 100
            $app.Refresh()
            if ($app.HasExited) { throw 'Player exited' }
            $hwnd = $app.MainWindowHandle
            if ($hwnd -ne [IntPtr]::Zero) { break }
        }
        if ($hwnd -eq [IntPtr]::Zero) { throw 'Missing player window' }
        Start-Sleep -Milliseconds 800
        [Viewport]::Tap($hwnd, 32)
        [Viewport]::Tap($hwnd, 73)
        Start-Sleep -Milliseconds 1400
        $null = [Viewport]::ShowWindowAsync($hwnd, 6)
        Start-Sleep -Milliseconds 800
        if (![Viewport]::IsIconic($hwnd)) { throw 'Minimize failed' }
        $app.Refresh()
        $before = $app.TotalProcessorTime.TotalMilliseconds
        Start-Sleep -Milliseconds 2600
        $app.Refresh()
        $cpu = $app.TotalProcessorTime.TotalMilliseconds - $before
        $null = [Viewport]::ShowWindowAsync($hwnd, 9)
        Start-Sleep -Milliseconds 900
        if ($app.HasExited -or [Viewport]::IsIconic($hwnd) -or !$app.Responding) { throw 'Restore failed' }
        Write-Host "Minimized $build for 2600 ms, process CPU $cpu ms"
        return $cpu
    } finally {
        if (!$app.HasExited) {
            $null = $app.CloseMainWindow()
            if (!$app.WaitForExit(5000)) { $app.Kill(); $app.WaitForExit() }
        }
    }
}
function Measure-Playback($build) {
    $exe = (Resolve-Path $bins[$build]).Path
    # PowerShell can return before a GUI executable closes its output pipe.
    $lines = python -c 'import subprocess, sys; print(subprocess.check_output([sys.argv[1], "--measure", ".github/compare/video-only.mp4"], text=True, timeout=40))' $exe
    if ($LASTEXITCODE -or !($lines -match 'restart_ms=')) { throw 'Playback failed' }
    Write-Host ($lines -join ' ')
    $values = @{}
    foreach ($entry in ($lines -split '\s+')) {
        $key, $value = $entry -split '=', 2
        if ($key) { $values[$key] = $value }
    }
    if (!$values.play_cpu_pct -or !$values.peak_working_set_mib -or [double]$values.play_s -lt 7) { throw 'Incomplete measurement' }
    return [ordered]@{play_cpu_pct = [double]$values.play_cpu_pct; play_peak_MiB = [double]$values.peak_working_set_mib}
}
$null = [Viewport]::SetThreadDpiAwarenessContext([IntPtr](-4))
if ($PlayerPath) {
    $bins['candidate'] = $PlayerPath
    $result = Measure-Window 'candidate'
    $result['minimized_cpu_ms'] = Measure-Minimized 'candidate'
    Measure-Loop 'candidate'
    Write-Host "Packaged resize $($result | ConvertTo-Json -Compress)"
    return
}
foreach ($build in $baseline,'candidate','candidate',$baseline,$baseline,'candidate') {
    $result = Measure-Window $build
    Write-Host "$build $($result | ConvertTo-Json -Compress)"
    $result['minimized_cpu_ms'] = Measure-Minimized $build
    $play = Measure-Playback $build
    foreach ($key in $play.Keys) { $result[$key] = $play[$key] }
    $rows += [pscustomobject]@{build=$build; values=$result}
}
foreach ($key in $rows[0].values.Keys) {
    $medians = foreach ($build in $baseline,'candidate') {
        $samples = $rows | Where-Object build -eq $build | ForEach-Object { $_.values[$key] } | Sort-Object
        [Math]::Round($samples[1],2)
    }
    Write-Host "MEDIAN $key baseline=$($medians[0]) candidate=$($medians[1])"
}
