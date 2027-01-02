# zPlayer RC3 local comparison. Windows PowerShell 5.1 / PowerShell 7.
[CmdletBinding()]
param([ValidateRange(1,10)][int]$Rounds=3, [switch]$CheckOnly, [switch]$SkipCounters)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$invariant = [Globalization.CultureInfo]::InvariantCulture
$clips = @('avc-1920x1080','hevc-3840x2160','hevc-7680x4320')
foreach($line in (Get-Content -LiteralPath "$root/payload.sha256")){
    $hash,$rel = $line -split '  ',2
    if((Get-FileHash -LiteralPath (Join-Path $root $rel) -Algorithm SHA256).Hash -ne $hash){
        throw "Hash mismatch: $rel"
    }
}
Write-Host 'Players, DLLs and test clips verified.'
if($CheckOnly){return}

if([Environment]::OSVersion.Platform -ne 'Win32NT'){throw 'Use a native Windows desktop.'}
if(Get-Process -Name zPlayer -ErrorAction SilentlyContinue){throw 'Close all zPlayer windows first.'}
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss-fff'
$dir = Join-Path $root "Results-$stamp"
[void][IO.Directory]::CreateDirectory($dir)
$meta = [ordered]@{RC3='3b42bb3'; Plain='3b42bb3'; RC2='6784c7e'; Rounds=$Rounds; OS=[Environment]::OSVersion.VersionString; LogicalCpus=[Environment]::ProcessorCount; RemoteDesktop=($env:SESSIONNAME -like 'RDP*'); CPU=$null; GPU=$null; RAMGiB=$null}
try{
    $meta.CPU = @(Get-CimInstance Win32_Processor | Select-Object -ExpandProperty Name)
    $meta.GPU = @(Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,CurrentHorizontalResolution,CurrentVerticalResolution,CurrentRefreshRate)
    $meta.RAMGiB = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB,1)
}catch{Write-Warning 'Some device information unavailable.'}
$meta | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath "$dir/system.json" -Encoding UTF8
Copy-Item -LiteralPath "$root/payload.sha256" -Destination $dir
function Get-Fields([string]$line){
    $map = @{}
    foreach($m in [regex]::Matches($line,'(?:^|\s)([a-z_0-9]+)=([^\s]*)')){
        $map[$m.Groups[1].Value] = $m.Groups[2].Value
    }
    return $map
}
function Save-GpuSample($process,$clip,$profile){
    # Separate counter run. No WMI calls during timed playback or seek trials.
    $prefix = 'pid_' + $process.Id + '_'
    $rows = @(Get-CimInstance -ClassName Win32_PerfRawData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE '$prefix%'" -OperationTimeoutSec 4 |
        Where-Object { $_.Name.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase) })
    $process.Refresh()
    if($process.HasExited -or !$rows.Count){return}
    $d=0.0
    $s=0.0
    foreach($row in $rows){
        if($null -eq $row.DedicatedUsage -or $null -eq $row.SharedUsage){return}
        $d += $row.DedicatedUsage
        $s += $row.SharedUsage
    }
    [pscustomobject]@{Clip=$clip;Profile=$profile;ElapsedMs=[math]::Round(([DateTime]::Now-$process.StartTime).TotalMilliseconds);DedicatedMiB=[math]::Round($d/1MB,2);SharedMiB=[math]::Round($s/1MB,2);PrivateMiB=[math]::Round($process.PrivateMemorySize64/1MB,2)} |
        Export-Csv -LiteralPath "$dir/gpu.csv" -NoTypeInformation -Encoding UTF8 -Append
}
function Invoke-PlayerTest([string]$clip,[string]$profile,[string]$mode,[int]$round){
    $ver = $profile.Split('-')[0]
    $flag = if($profile -eq 'RC3-Direct'){'--zero-copy'}elseif($profile -like '*-Lean'){'--lean-gpu'}elseif($profile -like '*-Low'){'--low-latency'}else{''}
    $cmd = switch($mode){'Seek' {'--measure-seek'} 'Probe' {'--probe'} default {'--measure'}}
    $si = New-Object System.Diagnostics.ProcessStartInfo
    $si.FileName = Join-Path $root "$ver/zPlayer/zPlayer.exe"
    $si.WorkingDirectory = Split-Path -Parent $si.FileName
    $si.Arguments = $cmd+' '+$flag+' "'+(Join-Path $root "clips/$clip.mp4")+'"'
    $si.UseShellExecute = $false
    $si.RedirectStandardOutput = $true
    $si.RedirectStandardError = $true
    $si.EnvironmentVariables.Remove('ZPLAYER_LOG')
    $si.EnvironmentVariables.Remove('ZPLAYER_REPLAY_SEEKS')
    $local = Join-Path $root "TestConfig/$ver"
    [void][IO.Directory]::CreateDirectory($local)
    $si.EnvironmentVariables['APPDATA']=$local
    $si.EnvironmentVariables['LOCALAPPDATA']=$local
    $p = $null
    $lines = @()
    $status = 'start-failed'
    $counter = 'not-sampled'
    Write-Host "[$round] $profile $mode $clip"
    try{
        $p = [Diagnostics.Process]::Start($si)
        $stdout = $p.StandardOutput.ReadToEndAsync()
        $stderr = $p.StandardError.ReadToEndAsync()
        if($mode -eq 'Counters'){
            $counter='no-data'
            for($i=0;$i -lt 7;$i++){
                if($p.WaitForExit(850)){break}
                try{
                    Save-GpuSample $p $clip $profile
                }catch{$counter='unavailable';break}
            }
        }
        $limit = if($mode -eq 'Seek'){210000}else{60000}
        if(!$p.WaitForExit($limit)){$status='timeout'}
        else{
            $lines = @($stdout.Result -split '\r?\n' | Where-Object {$_ -match '='})
            $status = if($p.ExitCode -eq 0){'ok'}else{"exit-$($p.ExitCode)"}
        }
    }catch{$status='launch-or-read-failed'}
    finally{
        if($p){
            if(!$p.HasExited){$p.Kill();[void]$p.WaitForExit(5000)}
            $p.Dispose()
        }
    }
    $f = Get-Fields ($lines -join ' ')
    $seek = @($lines | Where-Object {$_ -match '^target_s='} | ForEach-Object {Get-Fields $_})
    $allNative = $f.hwdec -eq 'd3d11va' -and $f.surface -eq 'd3d11'
    $worst = $null
    if($status -eq 'ok'){
        if(!$f.restart_ms -or !$f.hwdec){$status='missing-start'}
        elseif($mode -eq 'Probe'){
            if($f.video -ne $clip.Split('-')[1]){$status='unexpected-size'}
        }elseif($f.width+'x'+$f.height -ne $clip.Split('-')[1]){$status='unexpected-size'}
        elseif($profile -eq 'RC3-Direct' -and $f.zero_copy_requested -ne 'true'){$status='direct-not-applied'}
        elseif($mode -eq 'Seek'){
            if($seek.Count -ne 3){$status='missing-seek'}
            else{
                # These checksummed 6 s clips are CFR starting at zero.
                $requests = @(4.2,1.2,3.6)
                $answers = if($clip -like 'hevc-*'){@((101/24),(29/24),(87/24))}else{$requests}
                $nSeek = 0
                foreach($sample in $seek){
                    if($sample.target_s -notmatch '^\d+(\.\d+)?$' -or $sample.landed_s -notmatch '^\d+(\.\d+)?$' -or
                       [math]::Abs([double]::Parse($sample.target_s,$invariant)-$requests[$nSeek]) -gt 0.00001 -or
                       [math]::Abs([double]::Parse($sample.landed_s,$invariant)-$answers[$nSeek]) -gt 0.00001){$status='wrong-frame';break}
                    $nSeek++
                    if($sample.decoder -ne 'd3d11va' -or $sample.seek_surface -ne 'd3d11'){$allNative=$false}
                    if($sample.error_ms -notmatch '^\d+(\.\d+)?$' -or !$sample.seek_ms){$status='bad-seek';break}
                    $errMs=[double]::Parse($sample.error_ms,$invariant)
                    if($null -eq $worst -or $errMs -gt $worst){$worst=$errMs}
                }
            }
        }else{
            if(!$f.play_s -or !$f.hwdec_end){$status='missing-end'}
            $allNative=$allNative -and $f.hwdec_end -eq 'd3d11va' -and $f.surface_end -eq 'd3d11'
        }
    }
    if($status -eq 'ok' -and $mode -ne 'Probe'){
        if(!$allNative){$status='non-native'}
        elseif($profile -like '*-Low' -or $profile -like '*-Lean'){
            if($f.swapchain_depth -ne '1'){$status='wrong-depth'}
        }elseif($f.swapchain_depth -ne '2'){$status='wrong-depth'}
        $spares = if($clip -like 'hevc-*'){
            if($profile -eq 'RC3-Lean'){'1'}else{'2'}
        }elseif($profile -in @('RC3-Low','RC3-Lean')){'4'}
        elseif($profile -eq 'RC2-Lean'){'5'}else{'auto'}
        if($status -eq 'ok' -and ($f.hwdec_threads -ne '2' -or $f.extra_frames -ne $spares)){$status='policy-mismatch'}
        if($status -eq 'ok' -and $mode -ne 'Seek' -and
           ($f.vo_drop -ne '0' -or $f.decoder_drop -ne '0')){$status='check-drops'}
        if($status -eq 'ok' -and $mode -eq 'Seek' -and $worst -gt 42){$status='check-pts'}
    }
    if($mode -eq 'Probe' -or $status -ne 'ok'){$allNative=$null}
    if($mode -eq 'Counters' -and (Test-Path -LiteralPath "$dir/gpu.csv")){
        if(Import-Csv -LiteralPath "$dir/gpu.csv" | Where-Object {$_.Clip -eq $clip -and $_.Profile -eq $profile}){$counter='sampled'}
    }
    $r=[ordered]@{Clip=$clip;Profile=$profile;Mode=$mode;Round=$round;Status=$status;NativeAtSamples=$allNative;MaxErrorMs=$worst;GpuCounters=$counter}
    foreach($k in ('library_ready_ms engine_ready_ms preloaded_ms file_loaded_ms restart_ms vo hwdec zero_copy_requested hwdec_threads extra_frames swapchain_depth surface surface_path texture hwdec_end surface_end surface_end_path texture_end play_s duration frames vo_drop decoder_drop play_cpu_pct play_cpu_one_core_pct cpu_s seek_cpu_total_s peak_working_set_mib' -split ' ')){$r[$k]=$f[$k]}
    for($j=0;$j -lt 3;$j++){
        foreach($k in ('target_s landed_s error_ms seek_ms decoder seek_surface seek_surface_path seek_texture' -split ' ')){
            $r["s$($j+1)_$k"]=if($j -lt $seek.Count){$seek[$j][$k]}else{$null}
        }
    }
    [pscustomobject]$r | Export-Csv -LiteralPath "$dir/runs.csv" -NoTypeInformation -Encoding UTF8 -Append
    if($status -ne 'ok'){Write-Warning "$status in $profile $mode $clip"}
}
foreach($clip in $clips){
    $profiles=@('RC2-Default','RC3-Default','Plain-Default')
    foreach($profile in $profiles){Invoke-PlayerTest $clip $profile Probe 0}
    if($clip -like 'avc-*'){$profiles+=@('RC2-Low','RC3-Low','RC2-Lean','RC3-Lean')}
    if($clip -like 'hevc-*'){$profiles+=@('RC3-Direct','RC3-Lean','RC3-Low','RC2-Lean','RC2-Low')}
    for($n=1;$n -le $Rounds;$n++){
        foreach($profile in $profiles){
            if($profile -ne 'RC3-Direct'){Invoke-PlayerTest $clip $profile Probe $n}
            Invoke-PlayerTest $clip $profile Play $n
            Invoke-PlayerTest $clip $profile Seek $n
        }
        $profiles=@($profiles[1..($profiles.Count-1)])+@($profiles[0])
    }
}
if(!$SkipCounters){
    foreach($clip in $clips[1..2]){
        foreach($profile in @('RC2-Default','RC3-Default','RC3-Direct','RC3-Lean','RC3-Low','RC2-Lean','RC2-Low')){
            Invoke-PlayerTest $clip $profile Counters 0
        }
    }
}
$rows = @(Import-Csv -LiteralPath "$dir/runs.csv")
$failed = @($rows | Where-Object Status -ne 'ok').Count
"Rows=$($rows.Count) Failed=$failed" | Set-Content -LiteralPath "$dir/status.txt" -Encoding UTF8
# Keep bypassed and failed trials in runs.csv. Never count missing samples as zero.
function Get-Median($items,[string]$key) {
    $numbers = @($items | ForEach-Object {
        $v = $_.$key
        if($v -match '^\d+(\.\d+)?$'){[double]::Parse($v,$invariant)}
    } | Sort-Object)
    $n = $numbers.Count
    if(!$n){return $null}
    $i = [int][math]::Floor($n/2)
    if($n % 2){return $numbers[$i]}
    return ($numbers[$i-1]+$numbers[$i])/2
}
$overview = foreach($group in ($rows | Where-Object {[int]$_.Round -gt 0} | Group-Object Clip,Profile,Mode)){
    $valid = @($group.Group | Where-Object Status -eq 'ok')
    $first = $group.Group[0]
    $rec = [ordered]@{Clip=$first.Clip; Profile=$first.Profile; Mode=$first.Mode; Valid=$valid.Count; Total=$group.Count}
    $rec['NativeRuns'] = if($first.Mode -ne 'Probe'){@($valid | Where-Object NativeAtSamples -eq 'True').Count}else{$null}
    foreach($key in ('restart_ms play_cpu_pct peak_working_set_mib vo_drop decoder_drop s1_seek_ms s2_seek_ms s3_seek_ms' -split ' ')){
        $rec["median_$key"] = Get-Median $valid $key
    }
    [pscustomobject]$rec
}
$overview | Export-Csv -LiteralPath "$dir/summary.csv" -NoTypeInformation -Encoding UTF8
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($dir,"$dir.zip")
Write-Host "Rows=$($rows.Count) Failed=$failed"
Write-Host "Return this file: $dir.zip"
if($failed){exit 2}
