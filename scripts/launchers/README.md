# Windows launchers

The packager installs only `configure.cmd`, `series-x.cmd` and `series-s.cmd`
at the `Larp/` root. Numbered BAT entrypoints live in `Larp/scripts/launchers/`,
and shared PowerShell scripts in `Larp/scripts/runtime/`. Preserve these paths
when installing manually; the executable and DLLs remain in `Larp/bin/`.

1. Run `configure.cmd` or `scripts/launchers/1-Select-Game-Folder.bat` to select the game folder.
   Unattended setup: `configure.cmd -GameDir D:\GTA6`.
2. Run `series-x.cmd` / `series-s.cmd` for automatic input selection, or choose from `scripts/launchers/`:
   - `3-Play-Series*-KBM.bat`: keyboard/mouse, key prompts, direct camera,
     keyboard driving and `controls.ini`.
   - `4-Play-Series*-Gamepad-Xbox.bat`: gamepad input and Xbox prompts.
   - `5-Play-Series*-Gamepad-PS.bat`: gamepad input, PlayStation prompts,
     native DualSense adaptive triggers.

All play launchers accept `-Intro`, `-CardTimes`, `-Diagnostics`, `-ValidateOnly`
and the shared runtime script's other switches. `-Diagnostics` requires a
separately built `bin/larp-diagnostics.exe`. Launch normally without elevation.
The frame cap follows F10 (unlimited on fresh installations); legacy `options.ini`
frame-rate entries are ignored. Saved display mode is honored.

Maintenance scripts (NVIDIA shader heap setup and optional Defender exclusion)
live in `scripts/maintenance/` in both source and the runtime package.
They run only when explicitly invoked. The GPU timing shortcut lives under
`scripts/diagnostics/` in both layouts.

See [script layout and release packaging](../README.md).
