# Optional Kerosene feature backend

Source: [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene),
`fa6cc9a` (`origin/main` at the 0.12.0-alpha tag; the last commits are README edits), version 0.12.0-alpha
(Training Levels, Spawn by Hash, Spooner, Sandbox, NPC gear in the Wardrobe, Restore Character (Failsafe),
Reset Kerosene, Swap Character, spendable BuckMe, 27 ped categories). The earlier port baseline was `9bdbe08`,
version 0.11.1-alpha (the Vehicles overhaul, Mod Shop, Saved Vehicles and Brake Power), and before that
`e185d444912bb926d7f6a9d07d6467403c50535e`, version 0.11.0-alpha.

The MIT license and upstream attribution are retained in
`../../KEROSENE-LICENSE` and `../../KEROSENE-CREDITS.md`.

This directory contains the offline feature sources, SDK declarations and eight data catalogs
(`vehicles`, `peds`, `objects` new in 0.12, `weapons`, `locations`, `scenarios`, `vehicle_parts`,
`vehicle_model_parts`). The original entry point, standalone UI, graphics assets, fonts, themes, updater,
installer and self-test/lab modules are excluded. `../bridge.cpp` supplies the zlarp host adapter: script-thread
fibers, native dispatch, shared localization, menu snapshots, controller input and HUD drawing.
Host-reserved keys and zlarp language selection take precedence over upstream settings. The adapter does not run
upstream's standalone menu renderer.

Host adaptations carried by this tree (kept when syncing upstream):

- `src/util.cpp`: `dataDir()` returns the host's trainer data directory (`trainerDataDir`), and `writeFileSoon`
  writes synchronously (this build is a static library inside the host process, so upstream's short-lived writer
  thread with `FreeLibraryAndExitThread` does not apply). `holdFiles` still drops writes.
- `src/perflog.cpp`: upstream defines these in `main.cpp`; `on()` returns false and `add()` is a no-op.
- `../bridge.cpp`: implements the symbols upstream defines in the excluded files — the `ui::` menu model and
  drawing, `i18n` (one shared language; `setLanguage` refuses), `instance::rescan/status`, `pads` (host merges
  pads; `keepCameraPad` is recorded but does not reach the game's pad reading, so `cameraPadKept()` is false),
  `updates` (disabled), and the 0.12 helpers `ui::panelLook/textWidth/fitText/panelHGrad/panelVGrad/
  padButtonName/vhReloadable`. `PanelLook` is a neutral dark panel in the host accent, not the host theme.
  `ui::Hotkey::Spooner` defaults to `Home` under zlarp.
- `build.rs` watches every file under `native/` (`rerun-if-changed` on the directory alone did not rebuild after
  a source sync).

`cpp-backend` is an optional Cargo feature, included in the default build to
keep the fallback available. Runtime defaults to Rust; selecting
`LARP_TRAINER_BACKEND=cpp` before launch selects this entire backend instead.
Source inclusion is not proof of complete host compatibility. Remaining Rust
and C++ adapter differences are listed in
`../../KEROSENE-PORTING-STATUS.md`.
