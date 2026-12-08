@echo off
rem Baseline for the six-thread comparison; same release and graphics settings.
call "%~dp0..\..\series-x.cmd" -RecordingThreads 8 %*
