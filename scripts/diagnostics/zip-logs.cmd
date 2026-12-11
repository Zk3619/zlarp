@echo off
rem Bundle logs/settings into Larp\logs\larp-logs-<timestamp>.zip for support reports.
cd /d "%~dp0..\.."
if not exist "bin\larp.exe" (
    echo Missing bin\larp.exe. Run this from a packaged Larp folder.
    pause
    exit /b 1
)
"bin\larp.exe" zip-logs
echo.
echo If successful, find larp-logs-*.zip under logs\
pause
