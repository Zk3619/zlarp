@echo off
rem Sample CPU phases with the same 8 recording workers as the preceding comparison.
rem Ordinary release; no GPU timestamps. Use series-x.cmd -CpuTimes for default workers.
call "%~dp0..\..\series-x.cmd" -CpuTimes -RecordingThreads 8 %*
