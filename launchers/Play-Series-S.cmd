@echo off
setlocal
powershell.exe -NoLogo -NoProfile -STA -ExecutionPolicy Bypass -File "%~dp0Launch-Larped.ps1" -Profile series-s %*
set "result=%errorlevel%"
if not "%result%"=="0" pause
exit /b %result%
