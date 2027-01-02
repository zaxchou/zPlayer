# Run from the interactive local Windows desktop, outside the timings in Run-GPU.
[CmdletBinding()]
param([ValidateRange(1,10)][int]$Rounds=3)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
& "$root/Run-GPU.ps1" -CheckOnly
if([Environment]::OSVersion.Platform -ne 'Win32NT'){throw 'Use a native Windows desktop.'}
if(Get-Process -Name zPlayer -ErrorAction SilentlyContinue){throw 'Close zPlayer first.'}
$python=(Get-Command python -CommandType Application | Select-Object -First 1).Source
foreach($bin in @('ffmpeg','ffprobe')){[void](Get-Command $bin -CommandType Application)}
$dir=Join-Path $root ('Results-reverse-'+(Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
$scratch=Join-Path $root ('scratch/'+(Split-Path -Leaf $dir))
[void][IO.Directory]::CreateDirectory($dir)
$failures=@()
function Invoke-Check([string]$name, [string[]]$arguments) {
    Write-Host "Checking $name"
    & $python -B @arguments
    $code=$LASTEXITCODE
    "$name $code" | Add-Content -LiteralPath "$dir/status.txt" -Encoding UTF8
    if($name -eq 'rc1-control' -and $code -eq 2 -and (Test-Path -LiteralPath "$dir/rc1-control.csv")){
        $control = @(Import-Csv -LiteralPath "$dir/rc1-control.csv")
        if($control.Count -eq 200 -and @($control | Where-Object Status -ne 'match').Count -gt 0){
            Write-Warning 'RC1 control reproduced a mismatch. Review control rows.'
            return
        }
    }
    if($code -ne 0){$script:failures+=$name}
}
$reverse=Join-Path $root 'Reverse.py'
Invoke-Check 'prepare' @($reverse, "$dir/prepared.csv", '--mode','prepare','--scratch',$scratch)
if($failures.Count){throw 'PTS check failed'}
Invoke-Check 'pair' @($reverse,"$dir/pair.csv",'--mode','pair','--scratch',$scratch,'--rounds',"$Rounds",'--profile','all')
Invoke-Check 'frozen' @($reverse,"$dir/frozen.csv",'--mode','frozen','--scratch',$scratch,'--rounds',"$Rounds")
Invoke-Check 'keys' @($reverse,"$dir/keys.csv",'--mode','keys','--scratch',$scratch,'--rounds',"$Rounds")
Invoke-Check 'lean-frozen' @($reverse,"$dir/lean-frozen.csv",'--mode','frozen','--profile','lean','--scratch',$scratch,'--rounds',"$Rounds")
Invoke-Check 'lean-keys' @($reverse,"$dir/lean-keys.csv",'--mode','keys','--profile','lean','--scratch',$scratch,'--rounds',"$Rounds")
Invoke-Check 'plain-keys' @($reverse,"$dir/plain-keys.csv",'--mode','keys','--scratch',$scratch,'--rounds','1','--exe',"$root/Plain/zPlayer/zPlayer.exe")
Invoke-Check 'rc1-control' @($reverse,"$dir/rc1-control.csv",'--mode','keys','--scratch',$scratch,'--rounds','1','--exe',"$root/RC1/zPlayer/zPlayer.exe")
Invoke-Check 'isolate' @("$root/Isolate.py","$scratch/stress30.mp4","$dir/isolate.csv")
Write-Host "Results: $dir"
Write-Host 'RC1 control drift and single-worker wrong frames are diagnostics. Inspect their rows.'
if($failures.Count){Write-Warning ('Inspect: '+($failures -join ', '))}
if($failures.Count){exit 2}
