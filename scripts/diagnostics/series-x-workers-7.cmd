@echo off
rem Same release and graphics settings; seven recording threads, GPU timestamps off by default.
call "%~dp0..\..\series-x.cmd" -RecordingThreads 7 %*
