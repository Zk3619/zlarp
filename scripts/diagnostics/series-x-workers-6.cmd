@echo off
rem Same release and graphics settings; six recording threads, GPU timestamps off by default.
call "%~dp0..\..\series-x.cmd" -RecordingThreads 6 %*
