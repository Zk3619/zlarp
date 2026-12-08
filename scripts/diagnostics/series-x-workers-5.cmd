@echo off
rem Original title worker layout. Async compute follows the saved F10 choice.
rem Keep that choice fixed when comparing recording thread counts.
rem Same release executable and saved graphics settings; no GPU timestamps.
call "%~dp0..\..\series-x.cmd" -RecordingThreads 5 %*
