@echo off
rem Opens the packaged Chinese performance self-test guide, if present.
cd /d "%~dp0..\.."
set "DOC=%CD%\PERF-SELFTEST.zh-CN.md"
if not exist "%DOC%" (
    echo Guide not found. Expected PERF-SELFTEST.zh-CN.md next to series-x.cmd
    pause
    exit /b 1
)
start "" "%DOC%"
echo.
echo Quick path:
echo   1. series-x.cmd
echo   2. series-x.cmd -CardTimes
echo      ^(or scripts\diagnostics\series-x-gpu-times.cmd^)
echo   3. series-x.cmd -CpuTimes -PresentTimes
echo   4. scripts\diagnostics\zip-logs.cmd
echo See the opened document for full instructions.
pause
