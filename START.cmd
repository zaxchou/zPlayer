@echo off
setlocal
cd /d "%~dp0"
powershell.exe -NoProfile -File "%~dp0Run-GPU.ps1"
if errorlevel 1 echo Check the output above. If present, keep the Results ZIP even when a test fails.
pause
