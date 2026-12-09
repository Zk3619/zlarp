@echo off
rem Prints the performance-probe workflow. Does not launch the game.
rem Attribution launches (CPU/GPU) are separate from ordinary FPS baselines.
echo.
echo Performance probe workflow (docs/performance-hotspot-mining-2026-12-08.zh-CN.md section 6)
echo.
echo 1. Baseline FPS: series-x.cmd   ^(all timing off^)
echo 2. GPU stages:   scripts\diagnostics\series-x-gpu-stages.cmd
echo 3. CPU phases:   scripts\diagnostics\series-x-cpu-times.cmd
echo 4. While running with a probe log ^(also samples CPU/mem/GPU/VRAM occupancy^):
echo      powershell -NoProfile -File tools\perf-probe\Probe-Live.ps1 -ProcessName larp -LogPath ^<log^> -Tag ordinary -ResourcesSeconds 30
echo 5. Occupancy only:
echo      powershell -NoProfile -File tools\perf-probe\Sample-Resources.ps1 -ProcessId ^<pid^> -OutDir target\diagnostic-tools\occ -Seconds 30
echo 6. Offline only:
echo      powershell -NoProfile -File tools\perf-probe\Probe-Live.ps1 -AnalyzeOnly -LogPath ^<log^> -StacksPath ^<stacks^> -ResourcesPath ^<tag^>.resources.json
echo.
echo Evidence: target\diagnostic-tools\fps-^<stamp^>-^<tag^>\
echo Constraints: timing/stacks excluded from FPS; WS/private/VRAM/shared are separate ledgers.
echo.
