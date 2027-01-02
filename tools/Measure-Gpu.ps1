# Windows PowerShell 5.1+. Local only. No filenames in the result objects.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string] $Player,
    [Parameter(Mandatory)][string] $Video,
    [ValidateRange(1, 10)][int] $Rounds = 3,
    [ValidatePattern('^[^"\\\r\n]+$')][string] $Adapter,
    [switch] $IncludeLean,
    [switch] $InspectPool,
    [switch] $RequireD3D11,
    [ValidateSet(1, 3, 4, 5)][int] $ExpectedLeanFrames
)
$ErrorActionPreference = 'Stop'
$exe = (Get-Item -LiteralPath $Player -ErrorAction Stop).FullName
$clip = (Get-Item -LiteralPath $Video -ErrorAction Stop).FullName
if (![IO.File]::Exists($exe) -or ![IO.File]::Exists($clip)) { throw 'Expected local files' }
$culture = [Globalization.CultureInfo]::InvariantCulture
function Read-Metric([string]$line, [string]$key) {
    if ($line -notmatch "(?:^|\s)$key=(\d+(?:\.\d+)?)(?:\s|$)") { throw "Missing metric $key" }
    return [double]::Parse($Matches[1], $culture)
}
function Measure-Profile([string]$name, [string]$flags, [int]$round) {
    $info = New-Object System.Diagnostics.ProcessStartInfo
    $info.FileName = $exe
    $info.Arguments = '--measure-seek ' + $flags + ' "' + $clip + '"'
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = $true
    $device = $null
    $pools = $null
    $log = $null
    $proc = $null
    try {
        if ($Adapter -or $InspectPool) {
            $log = [IO.Path]::GetTempFileName()
            $info.EnvironmentVariables['ZPLAYER_LOG'] = $log
        }
        if ($Adapter) {
            $info.Arguments = '--gpu-adapter "' + $Adapter + '" ' + $info.Arguments
        }
        $proc = [Diagnostics.Process]::Start($info)
        $read = $proc.StandardOutput.ReadToEndAsync()
        if (!$proc.WaitForExit(210000)) {
            $proc.Kill()
            throw 'Timed out waiting for three seeks'
        }
        if ($proc.ExitCode -ne 0) { throw "Player exited with code $($proc.ExitCode)" }
        $lines = $read.Result -split '\r?\n'
        if ($InspectPool) {
            $pools = & "$PSScriptRoot/Read-SurfacePool.ps1" -LogPath $log
        }
        if ($Adapter) {
            $device = & "$PSScriptRoot/Confirm-Adapter.ps1" -LogPath $log -Expected $Adapter
        }
    } finally {
        if ($proc) { $proc.Dispose() }
        if ($log) { [IO.File]::Delete($log) }
    }
    $start = $lines[0]
    $seeks = @($lines | Where-Object { $_ -match '^target_s=' })
    $totals = $lines -join ' '
    if ($seeks.Count -ne 3 -or $start -notmatch '\bhwdec=(\S+)') { throw 'Expected zPlayer 0.9.0+ and a seekable video' }
    $decoder = $Matches[1]
    $requested = $flags.Contains('--zero-copy').ToString().ToLowerInvariant()
    if ($start -notmatch "\bzero_copy_requested=$requested\b") { throw 'Mapper setting mismatch' }
    $pool = if ($start -match '\bextra_frames=(\S+)') { $Matches[1] } else { 'unreported' }
    # The lean limit is file-specific. Pin it for known fixtures and check
    # presentation depth separately from hardware decoder concurrency.
    if ($flags.Contains('--lean-gpu')) {
        if ($pool -notin @('1','3','4','5') -or ($ExpectedLeanFrames -and $pool -ne "$ExpectedLeanFrames")) {
            throw "Unexpected lean spare count: $pool"
        }
        if ($start -notmatch '\bswapchain_depth=1\b' -or $start -notmatch '\bhwdec_threads=(2|4)\b') {
            throw 'Unexpected lean queue depth or decoder thread count'
        }
    }
    $native = $decoder -eq 'd3d11va' -and $start -match '\bsurface=d3d11\b'
    $latencies = @()
    $errors = @()
    foreach ($line in $seeks) {
        if ($line -notmatch '\bseek_surface=(other|d3d11)\b') { throw 'Missing seek surface. Use zPlayer 0.9.0 or newer.' }
        if ($line -notmatch '\bdecoder=d3d11va\b' -or $line -notmatch '\bseek_surface=d3d11\b') { $native = $false }
        $latencies += Read-Metric $line 'seek_ms'
        $errors += Read-Metric $line 'error_ms'
    }
    if ($RequireD3D11 -and !$native) { throw "Native D3D11VA missing in $name" }
    [pscustomobject]@{
        Round = $round
        Profile = $name
        Device = $device
        InitialDecoder = $decoder
        ExtraFrames = $pool
        FixedPoolEvents = $pools.FixedPoolEvents
        LargestFixedPool = $pools.LargestFixedPool
        NativeAtAllSamples = $native
        RestartMs = Read-Metric $start 'restart_ms'
        ForwardMs = $latencies[0]
        BackwardMs = $latencies[1]
        ForwardAgainMs = $latencies[2]
        MaxErrorMs = ($errors | Measure-Object -Maximum).Maximum
        CpuSeconds = Read-Metric $totals 'seek_cpu_total_s'
        PeakMiB = Read-Metric $totals 'peak_working_set_mib'
    }
}
$profiles = [ordered]@{
    Default = '--no-zero-copy'
    Direct = '--zero-copy'
    LowLatency = '--no-zero-copy --low-latency'
    DirectLowLatency = '--zero-copy --low-latency'
}
if ($IncludeLean) {
    $profiles.Add('Lean', '--lean-gpu --no-zero-copy')
    $profiles.Add('DirectLean', '--lean-gpu --zero-copy')
}
$order = @($profiles.Keys)
for ($i = 1; $i -le $Rounds; $i++) {
    foreach ($name in $order) { Measure-Profile $name $profiles[$name] $i }
    [array]::Reverse($order)
}
