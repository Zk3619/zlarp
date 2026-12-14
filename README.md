# zlarp

English · [简体中文](README.zh.md)

**zlarp integrates CNF-Larp and the community-enhanced Larp fork.** It is based on [VIctory](https://github.com/Marvisak/VIctory), a compatibility layer for running an Xbox Series title natively on Windows using files you supply. The executable remains `larp.exe`, and existing `LARP_*` configuration names are retained.

This repository supplies the compatibility layer, replacement shaders and the Windows base package's runtime DLLs with a source hash manifest. It includes no proprietary game code or game assets. You need your own game files. This project is not affiliated with or endorsed by the game's developer or publisher.

Community changes through the fixed snapshot `06c7b85` have been reviewed and adapted with local memory, input, scheduling and settings safeguards. The [December 8 integration report](docs/community-main-06c7b85-2026-12-08.md) records adopted changes, existing coverage and explicit local policy differences. Source adaptation and passing tests do not establish game performance or hardware acceptance.

## Integration status

The integration started from these two supplied local snapshots:

- **CNF-Larp:** `345fcde44a671b57ef3ff3a296e7d5cc6acb6d90`, version `v2026.12.05.11.18 UTC`.
- **Community Larp:** `459db1396fe1703265add4bccf81753bbd016c0c`, the code and Git history base for zlarp.

The latest assessed community snapshot is `06c7b85` (2026-12-08). Earlier work is recorded in the [historical integration notes](docs/zlarp-integration.md). The current report covers that update interval; its separate historical full-difference inventory does not imply that every older difference has been ported.

The source histories are available locally as `official/main` and `community/main`. See the [integration notes](docs/zlarp-integration.md) (Chinese) for the imported fixes and decisions where the implementations overlap.

Build zlarp from this checkout. Downloads published by either upstream are their builds and do not contain this local integration. Runtime packages and launcher scripts mentioned below come from the community distribution; they are separate from this source checkout.

## Features

- **Official rendering fixes:** output and UI buffer budgets account for actual output dimensions using tiled allocation and alignment; restoring 4K output resets the separate UI plane. Water tile allocation includes the official per-lane correction. Binary and shader patches retain version, byte, or hash checks.
- **Audio:** official per-voice XMA decode scheduling and separate decode/ring-buffer locks, combined with the community carry/resume handling, ring-buffer bounds, CPU mono FFT reverb, and Opus-to-PCM voice conversion.
- **Keyboard, mouse, and controllers:** Raw Input, live key binding in the settings menu, multiple gamepads, and native DualSense, DualSense Edge, and DualShock 4 support over USB/Bluetooth. DualSense adaptive triggers and controller feedback are available where supported.
- **Rendering options:** DLSS/FSR upscaling, community frame-generation backends including MVFG/Ditto, and an opt-in Streamline path with Reflex integration. Availability depends on the selected backend, hardware, driver, and accompanying libraries.
- **Display and settings:** persistent settings, exposure/HDR options, native ultrawide support, and an experimental virtual HUD. Overlapping buffer-budget patches are coordinated with the ultrawide path; settings marked for the next start require a restart.
- **Utilities:** NVIDIA shader-heap profile inspection and management, configuration inspection, log packaging, and launcher templates for keyboard/mouse, Xbox, and PlayStation prompts.
- **Other community enhancements:** AMD shader fixes, a built-in DLL/ASI mod loader, a startup hardware/driver advisor, DirectStorage/preload tuning, and an opt-in pipeline wait budget through `LARP_PIPELINE_WAIT_MS`.
- **Driving stutter fixes:** bounded DirectStorage backfilling and concurrent positional archive reads, plus automatic history of up to 4,096 requested graphics pipelines for native PSO preloading and retention at the next startup. This requires a learning run and restart; new pipelines can still wait on first use. See the [driving stutter guide](docs/performance-and-stutter.md).
- **Explicit add-on ownership:** `LARP_OWNED` accepts a comma-separated list of Store IDs for durable content you own. An empty or unset list does not grant add-on licenses.
- **Eleven UI languages:** translated catalogs cover the controls catalogue and settings labels/descriptions, including NR and save/conflict messages. Catalog keys and placeholders are checked at build time; CJK text uses UTF-8-safe wrapping and truncation.

## Requirements

For building:

- Windows 10/11 x64 and the MSVC toolchain.
- Rust **1.98.1**, pinned by [rust-toolchain.toml](rust-toolchain.toml). With rustup installed, Cargo uses this project's toolchain file.
- Visual Studio C++ build tools with C++17 support and a Windows SDK.
- DirectX Shader Compiler, `dxc.exe`. The build checks the `DXC` environment variable, then installed Windows SDK tools, then `PATH`.

For running, provide your unpacked game files, a compatible D3D12 GPU/driver, and a configured runtime folder with the required support libraries. Optional upscalers and frame generators need their corresponding libraries. See [setup and folder layout](docs/setup-and-quickstart.md). The validation reported here was performed on Windows; Linux/Proton operation was not validated for this integration.

## Build and deploy

Run from the zlarp repository in a Visual Studio C++ build environment:

```powershell
cargo build --release -p larp
```

The executable is `target\release\larp.exe`. The build also compiles replacement shaders into `target\shader-replace\`. If DXC is installed separately, set its executable path before building:

```powershell
$env:DXC = 'C:\Tools\DXC\bin\x64\dxc.exe'
cargo build --release -p larp
```

You can also run `target\release\larp.exe` in place from this checkout after configuring runtime libraries and effective data/cache paths. Generated replacements are discovered in `target\shader-replace\`; a source build does not install optional DLSS/FSR or the D3D12 runtime folders. For custom output layouts use the compiled DXIL directory, not HLSL sources. See [source builds and direct launch](docs/setup-and-quickstart.md#source-builds-and-direct-launch).

To update an **existing complete runtime folder**, back up its executable and replacement shaders, then copy both outputs. Adjust `D:\Larp` to your runtime location:

```powershell
Copy-Item .\target\release\larp.exe 'D:\Larp\bin\larp.exe' -Force
Copy-Item .\target\shader-replace\* 'D:\Larp\bin\shader-replace\' -Recurse -Force
```

The base package's runtime DLLs live in the private Git submodule `packaging/`
([Zk3619/zlarp-runtime](https://github.com/Zk3619/zlarp-runtime), Git LFS). Clone with
`--recurse-submodules`, then `git lfs install` and `git lfs pull` inside `packaging/`.
Create complete and update release ZIPs, including the [launchers](scripts/launchers/README.md), from this checkout:

```powershell
.\scripts\build\build.ps1
.\scripts\release\package.ps1 -Version 1.2.0
```

Build and packaging are separate commands. The packager uses existing outputs and writes `dist/zlarp-v1.2.0-windows-nvidia-FULL.zip` and `-UPDATE.zip`; missing outputs produce an error asking you to build first. Names and embedded version details use the supplied version; both keep a stable `Larp/` installation root. See [script layout and packaging](scripts/README.md) for existing build outputs, runtime provenance and validation.

## First launch

1. Prepare the complete runtime folder and deploy the zlarp executable and shaders as above.
2. Run the runtime package's `configure.cmd` or `scripts/launchers/1-Select-Game-Folder.bat` to select the game directory containing `game_scarlett_master.exe`. Keep the package's entire `scripts/` directory intact; see [script layout](scripts/README.md) for manual installation paths.
3. For NVIDIA GPUs, check and configure the shader heap as described below. On a laptop or multi-GPU system, set `Larp\bin\larp.exe` to use the high-performance GPU in Windows graphics settings.
4. Launch through the runtime's `series-s.cmd` / `series-x.cmd`, or a matching launcher template. These scripts set runtime, cache, data, and library paths. Series S is a useful starting point when VRAM is limited; Series X has a larger memory demand. These are starting profiles, not hardware compatibility guarantees.
5. Allow the initial pipeline compilation to complete. Input is held during precompilation; wait until the compilation counter reaches 100% before testing controls.
6. Press **F10** for settings and live controls configuration; **F9** toggles the performance overlay. F10 or Alt+Tab releases the captured mouse.

The offline trainer is part of the zlarp runtime. **F8** opens its modifications menu and **F6** confirms an action by default; the menu can rebind both keys in `trainer.ini`. F10 remains the zlarp settings and language menu, so the trainer follows the same locale selection and fallback policy. Online features and other non-modification utilities from the upstream trainer projects are not included.

For direct execution in an already configured runtime environment:

```powershell
.\bin\larp.exe --lang en run 'D:\Game\game_scarlett_master.exe' --console series-s --execute
```

When running without the launchers, configure cache/data paths and the replacement-shader and optional SDK paths yourself. See [direct launch setup](docs/setup-and-quickstart.md).

## NVIDIA shader heap

zlarp retains the community profile manager. Driver profiles are changed through an explicit command or menu action; the official automatic startup writer is not also enabled.

Check the setting from a normal PowerShell window:

```powershell
& 'D:\Larp\bin\larp.exe' nv-profile
```

To apply a setting, open PowerShell **as Administrator** and choose one command:

```powershell
# Starting point for 12 GB or more VRAM:
& 'D:\Larp\bin\larp.exe' nv-profile --mb 2048
# Alternative starting point for 8–10 GB VRAM:
& 'D:\Larp\bin\larp.exe' nv-profile --mb 1024
```

These values follow the community setup guidance. Shader-heap allocation consumes VRAM; adjust the game profile and memory budget to your system. Launch the game normally after configuration.

For manual configuration with [NVIDIA Profile Inspector](https://github.com/Orbmu2k/nvidiaProfileInspector/releases/download/v3.0.2.3/nvidiaProfileInspector.zip), create or select a profile, enable the display of all settings, find `0x001ABC0F`, and apply the chosen value: `0x40000000` means 1024 MiB; `0x80000000` means 2048 MiB. Associate the profile with the actual host executable, normally `larp.exe`. An old profile associated only with `victory.exe` does not target `larp.exe`. This is the manual route from the official guide, adapted to zlarp's executable name.

`nv-profile --remove` requires Administrator rights and removes the managed **Larp (shader heap)** profile. Settings written into a pre-existing driver profile are not reset by that command.

## Languages and controls

Available languages: English (`en`), German (`de`), French (`fr`), Spanish (`es`), Polish (`pl`), Brazilian Portuguese (`pt-BR`), Turkish (`tr`), Simplified Chinese (`zh-CN`), Traditional Chinese (`zh-TW`), Russian (`ru`), and Italian (`it`).

By default, the UI follows the OS language and falls back to English. Switch live in F10, pass `--lang <code>`, or set the environment variable before calling your launcher:

```powershell
$env:LARP_LANGUAGE = 'zh-CN'
.\series-s.cmd
```

`--lang` takes precedence over `LARP_LANGUAGE`; `auto` selects the OS language. Translation covers the settings, overlays, and command output wired into the catalogs. CLI help, diagnostic logs, configuration keys, environment variable names, and key codes are not all translated. See [translation coverage and maintenance](docs/translations.md) (Chinese).

For input presets, use `LARP_CONTROLS=auto|mnk|pad` and `LARP_PROMPTS=auto|keys|xbox|playstation`. The [controls guide](docs/controls-and-input.md) and [example controls.ini](docs/controls.example.ini) describe bindings and controller options. Adaptive triggers apply to DualSense-family hardware, not DualShock 4.

## Settings, saves, and optional features

- Use F10 for settings and `controls.ini` for bindings. Some settings apply immediately; startup-only settings apply on the next launch. `options.ini` belongs to the runtime launcher package.
- Use F8 for the offline modifications menu and F6 to confirm actions by default. Rebind these trainer keys from the menu; trainer text follows the language selected by zlarp in F10.
- **Optional mouse control for drawn panels:** set `LARP_PANEL_MOUSE=1` before launch, add `panel_mouse=1` to `trainer.ini`, or use F10 → Controls → Mouse in panels. Hover highlights a row, left click activates it, right click goes back, and the wheel scrolls. While a panel is open the game releases mouse capture, the system cursor is shown, and clicks are consumed by the panel instead of firing weapons or moving the camera. Keyboard control is unchanged, and the default remains off.
- Keep both `saves` and `storage` when migrating saves. Bundled launchers use `Larp\data\7952987A\`; custom/direct launches use the effective `data_dir` shown by `larp.exe config` in the same environment; back up the existing data and avoid accidentally nesting one `7952987A` directory inside another. See [save migration](docs/setup-and-quickstart.md).
- Preserve the cache between normal launches. If troubleshooting identifies stale or corrupt translation/pipeline cache, back up or rename the relevant cache before rebuilding it. Save data and cache are separate.
- Streamline can be selected through `LARP_FG_BACKEND=streamline` or the F10 menu, or automatically after MFG Unlocker loads successfully with its required plugins; other backends and DLL paths are described in the [environment-variable reference](docs/environment-variables.md).
- Configure `LARP_OWNED` only with the durable Store IDs you own. It does not download or provide content.

## Troubleshooting

- **Stutter while driving or entering an area:** use a release build, retain caches, and follow the [measurement and tuning guide](docs/performance-and-stutter.md). The streaming scheduler fix is automatic; in-game frame-time improvement still requires route testing.
- **`-2005270523` / `0x887A0005` (Device Removed):** inspect the crash log, NVIDIA shader-heap setting where applicable, GPU selection, and memory budget. This code can have multiple causes.
- **`-1073741819` / `0xC0000005` (access violation):** use the faulting module and log to narrow the cause. Follow the AMD-specific instructions only if the fault points to `amdxc64.dll`.
- **`WaterTarget` / `-1073740791`:** check that the dedicated GPU is selected and that the configured profile fits available VRAM.
- **Missing replacement shaders:** verify `bin\shader-replace\`, deploy the shaders from the same source build, and check `LARP_SHADER_REPLACE` when using a custom layout.
- **Missing data or startup assertions:** check the unpacked game files and supported game build. UI-pool failures depend on the build and output configuration; include those details in a report.
- **No input:** wait for precompilation, check the input mode and bindings, and check for conflicts from Steam Input or controller-mapping software.

See the [crash guide](docs/troubleshooting-and-crashes.md) and [FAQ](docs/faq.md) for further diagnosis. Run `larp.exe config` to inspect configured paths and `larp.exe zip-logs` from the configured runtime to collect logs. Common Windows and Linux profile paths in text are masked; review file names and contents before sharing. Include the source commit, GPU/driver, game build, console profile, and reproduction steps with a report. Upstream release announcements and support channels are listed in the [upstream release guide](docs/releases.md).

## Verification

Recorded on **2026-12-06**, using Rust 1.98.1 on Windows/MSVC:

- Default and `diagnostics` workspace checks passed for all targets.
- Workspace library/binary tests: **244 passed, 15 ignored, 0 failed**.
- The optimized release build passed `--version`, `--help`, and Simplified/Traditional Chinese `config` startup checks.

To repeat the checks:

```powershell
cargo check --workspace --all-targets
cargo check --workspace --all-targets --features diagnostics
cargo test --workspace --lib --bins --config profile.dev.debug=0 --config profile.dev.incremental=false
cargo build --release -p larp
```

A real game launch and driving frame times have not been verified. Long audio sessions, frame generation across GPUs, and ultrawide behavior still need runtime testing. The existing ignored tests require their dedicated environment or manual execution.

## Sources, credits, and license

- [CNF-Larp](https://git.gtahub.st/recklessfish/CNF-Larp): official fixes adapted into this integration.
- [Community Larp](https://github.com/larpcity/larp): integration base, enhanced features, runtime documentation, and launcher templates. Its [Codeberg mirror](https://codeberg.org/gamingwithhomie/larp) is an upstream resource.
- [VIctory — Marvisak](https://github.com/Marvisak/VIctory): original compatibility-layer foundation, GPL-3.0-or-later.
- [Darner — tyr0nsur](https://github.com/tyr0nsur/Darner): credited by the community fork for DualSense HID, button prompts, NVIDIA profile management, HDR10, exposure, AMD fixes, and controller hold support; GPL-3.0-or-later.
- [XCL — ivall](https://github.com/ivall/xcl): behavioral reference, GPL-2.0-only; the upstream credits describe referenced fixes as written anew.

zlarp retains **GPL-3.0-or-later**. See [LICENSE](LICENSE) and the third-party notices and licenses included with individual dependencies and runtime libraries.
