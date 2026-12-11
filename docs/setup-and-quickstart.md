# Setup, Quick Start & Save Migration Guide

> This repository contains the open-source compatibility layer and the Windows base package's runtime DLLs, with their source hashes and vendor provenance. It contains **no game files**. Build FULL / UPDATE packages using the [release script](../scripts/README.md).

---

## 1. Prerequisites & Folder Layout

To run the game, you need **two things**:
1. **Your unpacked game folder** containing `game_scarlett_master.exe`, the `.rpf` archives (`appdata0.rpf`, `common.rpf`, `levels.rpf`, etc.), and `data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes).
2. **The full Larp runtime folder** (including launchers, `scripts\runtime\`, `options.ini`, `bin\dlss\`, `bin\fsr\`, `bin\D3D12\` and `bin\shader-replace\`).

> [!WARNING]
> **Download a `...-FULL.zip` release package (not "Source code (zip)")!**
> Keep generated `shader-replace\` and runtime libraries available. Source builds can run in place using the discovery paths described below; an arbitrary copied executable without those files can fail with `Error: no replacement shaders`.
> Download the **`...-FULL.zip`** for your channel from [**Releases**](https://github.com/Zk3619/zlarp/releases) for a first install, or extract **`...-UPDATE.zip`** over an existing `Larp\` folder to update without losing saves or caches.

Expected `Larp\` folder layout:
```text
Larp\
├── configure.cmd
├── series-s.cmd
├── series-x.cmd
├── options.ini
├── controls.ini          (optional — see docs/controls.example.ini)
├── game-dir.txt          (created by configure.cmd)
├── mods\                 (optional — drop .dll / .asi trainers here)
├── mfg\                  (optional — external winmm.dll / MFGUnlocker.dll; enable LARP_MFG_UNLOCKER=1 and provide the complete Streamline runtime; see environment-variables.md)
├── scripts\
│   ├── runtime\
│   │   ├── launch.ps1
│   │   └── configure.ps1
│   ├── launchers\        (numbered keyboard/gamepad launchers and folder selector)
│   ├── maintenance\      (NVIDIA shader heap setup and optional Defender exclusion)
│   └── diagnostics\      (series-x-gpu-times.cmd)
└── bin\
    ├── larp.exe
    ├── D3D12\
    ├── dlss\
    ├── fsr\
    └── shader-replace\
```

---

## 2. Step-by-Step First Launch

### Step 1 — Point Larp to your game folder
Double-click **`configure.cmd`** inside your `Larp\` folder and select your unpacked game directory (the folder containing `game_scarlett_master.exe`). This writes `game-dir.txt`. The packaged launcher reads this file; do not add `game_dir` or the game path to `options.ini`. When invoking `larp.exe` directly, use the game executable argument or `LARP_GAME_DIR` as appropriate.

### Step 2 — Apply the NVIDIA Shader Heap Fix (NVIDIA GPUs only)
An unset NVIDIA shader-heap profile normally uses **512 MiB**. Exhausting it can cause **`exit -2005270523` (`0x887A0005` Device Removed)**, but removal has other causes too. Inspect the startup heap report before changing the driver profile; see the crash guide for DRED and device-hung diagnosis.

With the Enhanced `larp.exe`, you **do not** need NVIDIA Profile Inspector. Open **Windows PowerShell as Administrator** and run **one** line (replace the path with your actual `Larp\bin\larp.exe` path):

- **For 12 GB+ VRAM cards** (RTX 3060 12GB, 3080 12GB, 3090, 4070+, 5070+, 5080, 5090):
  ```powershell
  & "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048
  ```
- **For 8–10 GB VRAM cards** (RTX 3060 Ti, 3070, 3070 Ti, 3080 10GB, 4060, 4060 Ti 8GB):
  ```powershell
  & "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 1024
  ```

*(You can check the current setting anytime without admin rights using `& "C:\path\to\Larp\bin\larp.exe" nv-profile`.)*

### Step 3 — Laptop / Dual-GPU Users: Dedicated GPU Selection
Since **v1.1.8 (#852)**, `larp.exe` automatically prefers high-performance hardware D3D12 adapters that support Enhanced Barriers and skips integrated GPUs that lack it. If your laptop still routes `larp.exe` to an iGPU (e.g., `exit -1073740791` / `WaterTarget`), also set it manually:
1. Open **Windows Settings > System > Display > Graphics**.
2. Click **Add desktop app** and select `Larp\bin\larp.exe`.
3. Set GPU preference to **High Performance** (your dedicated RTX / Radeon GPU).

### Step 4 — Choose `series-s.cmd` or `series-x.cmd` by VRAM

| GPU VRAM | Recommended Launcher | Recommended `options.ini` | Recommended `F10` Menu Settings |
|---|---|---|---|
| **16–32 GB** (RTX 4080/4090/5070 Ti/5080/5090, RX 7900/9070 XT) | `series-x.cmd` | `stream_budget = default` | DLSS/FSR Quality, Frame Gen 2x–4x, Reflex On |
| **12 GB** (RTX 3060 12GB, 4070, 5070, RX 6700 XT / 9060 XT) | `series-s.cmd` *(or `series-x.cmd` w/ budget)* | `stream_budget = 3000` (if Series X) | DLSS/FSR Quality or Balanced, Frame Gen 2x |
| **8–10 GB** (RTX 3070, 3070 Ti, 3080 10GB, 4060 Ti 8GB) | **`series-s.cmd`** | `stream_budget = 2500` | DLSS Quality or Balanced, Frame Gen 2x, Texture Detail Default/-1 |
| **6 GB** (RTX 2060, 3060 Laptop, 4050 Laptop — *tight!*) | **`series-s.cmd`** | `stream_budget = 1500` | DLSS Performance, Texture Detail -2, close browsers/overlays |

> [!NOTE]
> **Do I always launch via `series-s.cmd` or `series-x.cmd`?**
> Use a configured launcher for normal packaged operation. Direct command-line execution is also supported (see below); double-clicking `larp.exe` does not supply the game argument — `series-s.cmd` and `series-x.cmd` set `LARP_CACHE_DIR`, `LARP_DATA_DIR`, `LARP_DLSS_PATH`, and `LARP_FSR_PATH`. You can right-click `series-s.cmd` or `series-x.cmd` and click **Send to > Desktop (create shortcut)** for one-click launching.
>
> **Prefer separate one-click launchers for KB+M, Xbox, and PlayStation gamepads?** See [scripts/launchers/README.md](../scripts/launchers/README.md) for pure-ASCII `.bat` templates with matching on-screen prompts (`keys` / `xbox` / `playstation` + DualSense adaptive triggers).

### Step 5 — Wait for Shader Precompilation at Startup!
On first launch (or after clearing `Larp\cache`), **all keyboard, mouse, and controller input is intentionally held** until the pipeline compilation counter at the top of the window reaches 100%. Once `play.log` prints:
```text
pipelines: every queued one is made, the title gets its input
```
your controller, keyboard, and mouse will immediately work!

---

## 3. Updating GPU Drivers, Moving the Cache, or Updating `larp.exe`

- **Driver updates (v1.1.7+):** Native Windows pipeline caches are automatically scoped by adapter, driver version, and PIX mode (`cache\pipelines\blobs-windows-v1-<adapter>-<driver>-plain`, PR #376), so driver updates safely create a fresh folder without colliding with old blobs. You can delete older driver folders (or the legacy `cache\pipelines\blobs\` folder) to reclaim ~6 GB of disk space.
- **Move pipeline cache to another drive (#512):** Set `LARP_PIPELINE_CACHE_DIR=D:\larp-pipelines` or add `pipeline_cache_dir = D:\larp-pipelines` in `data\7952987A\settings.ini`.
- **Faster first compilation on Windows:** Optionally run `scripts/maintenance/2b-Optional-Defender-Exclusion-RunAsAdmin.bat` (included in Windows zips) to exclude `cache\pipelines` from real-time antivirus scans.
- **Cache and saves are separate:** bundled launchers use `Larp\data\`; custom/direct launches use the effective `data_dir`. Inspect `larp.exe config` before moving or removing anything. For a warm-manifest problem, diagnose only that manifest first; do not delete all caches.

---

## 4. Migrating Game Saves (Darner / VIctory / FoxHound ↔ Larp)

These ports use the Xbox save container layout. For migration, keep a backup and copy **both `saves` and `storage` into the exact folder level**; a common layout is not a guarantee for every game build or damaged save:

1. **Close the game completely.**
2. Open your source save directory:
   - **Darner:** `%LOCALAPPDATA%\darner\data\7952987A\`
   - **VIctory / FoxHound:** `%LOCALAPPDATA%\victory\data\7952987A\`
3. Copy **both** the **`saves`** folder and the **`storage`** folder.
4. Paste both folders into the active data directory's `7952987A` folder:
   - **Bundled-launcher example** (`series-s.cmd` / `series-x.cmd`): `Larp\data\7952987A\saves\` and `Larp\data\7952987A\storage\`, because those launchers set `LARP_DATA_DIR` to the package's `data` folder.
   - **Custom launcher / custom data directory**: `<data_dir>\7952987A\saves\` and `<data_dir>\7952987A\storage\`, where `<data_dir>` is the effective `LARP_DATA_DIR` value. Run `larp.exe config` in the same environment to see it.



> [!IMPORTANT]
> If you only copy `saves` without `storage`, or accidentally create an extra nested folder (`Larp\data\7952987A\7952987A\saves`), the game will treat the profile as empty, start from scratch, and overwrite it! Always keep a backup copy first.

---

## 5. Using `larp` Inside AmericasLauncher (Optional)

Larp does not require an external launcher, but if you want to build and launch this fork from **AmericasLauncher** (credit to `u/xI_AM_AFRICAx`):

1. Close **AmericasLauncher**.
2. Open `<AmericasLauncher>\Data\runners.json` in Notepad.
3. Add a comma `,` after the last `}` entry before the closing `]`, and add:
   ```json
   {
     "id": "larp",
     "name": "zlarp",
     "gitUrl": "https://github.com/Zk3619/zlarp.git",
     "dependencies": [
       { "name": "Git", "wingetId": "Git.Git", "check": "command:git" },
       { "name": "Visual Studio Build Tools (C++)", "wingetId": "Microsoft.VisualStudio.2022.BuildTools", "check": "vsbuildtools" },
       { "name": "Rust (rustup)", "wingetId": "Rustlang.Rustup", "check": "command:rustup" }
     ],
     "buildCommands": [
       "cargo build --release -p larp"
     ],
     "exe": "target\\release\\larp.exe",
     "launchArgs": "run \"{gameExe}\" --execute",
     "notes": "zlarp; runtime libraries and generated replacement shaders required.",
     "recommended": {}
   }
   ```
4. Configure runtime libraries, data/cache paths and the console profile in the runner environment. See direct launch below. Building this source does not automatically fetch the private runtime submodule or vendor DLLs; package access and setup are separate.

When no stream budget is explicitly configured, cards below 10 GiB dedicated VRAM automatically use one third of the smaller physical VRAM/process budget, aligned to 64 KiB. An 8 GiB card with sufficient process budget therefore gets about 2731 MiB; a configured 2500 MiB remains an explicit choice.

## zlarp MFG and Streamline compatibility

For an external MFG Unlocker, use `LARP_MFG_UNLOCKER=1` (or an explicit `LARP_MFG_UNLOCKER_DLL`; `LARP_MFG_UNLOCKER=0` still turns it off), provide the Streamline DLL set, and choose DLSS frame generation. When the backend is unset, a successfully loaded external unlocker plus available Streamline files can select Streamline automatically; an explicit `LARP_FG_BACKEND=ngx|streamline|sl` wins. Review startup logs for the selected backend and missing files. Configure shell variables before launch or use the supported F10 startup settings; local launcher/config precedence is documented separately.

Keep `sl.interposer.dll`, `sl.common.dll`, `sl.dlss_g.dll`, `sl.reflex.dll`, `sl.pcl.dll` and `nvngx_dlssg.dll` together in `LARP_STREAMLINE_DIR` or a discovered streamline/dlss directory for Streamline **frame generation**. For optional Streamline **super resolution** (`LARP_SR_BACKEND=streamline` / F10), also provide `sl.dlss.dll` (and `sl.common.dll` if FG plugins are not already there). Missing required plugins abort Streamline init with a clear log line and leave NGX / plain present. The NGX Super Resolution model `nvngx_dlss.dll` may remain in `LARP_DLSS_PATH`, which is also supplied as a model/plugin search path. Upscaling and frame generation are independent: frame generation can run with the title's own upscaler via 1:1 passthrough inputs; Streamline SR does not require Streamline FG and vice versa. External unlockers have their own menu (commonly Backspace), where they may control the multiplier.

F10 startup rows `dlss_preset`, `dlss_rr_preset`, and `sr_backend` map to `LARP_DLSS_PRESET`, `LARP_DLSS_RR_PRESET`, and `LARP_SR_BACKEND` (next start; classic Picture page and new look). Enable Ray Reconstruction with F10 **Upscaler** → `dlss-rr` (or `LARP_UPSCALER=dlss-rr`); it needs `nvngx_dlssd.dll` in the model folder. `LARP_FG_PRESET` remains env-only (no official NGX/Streamline FG model-preset API). Sharpening under DLSS / DLSS-RR remains NVIDIA Image Scaling (NIS), not DLSS built-in sharpness.

The built-in unlocker retains zlarp's actual adapter/LUID, Ada/Blackwell, model/provider and safe multiplier checks. The presence of winmm.dll or an external menu does not prove that a requested multiplier works. RTX 20/30 external detours can interfere with Super Resolution even when Streamline FG works; DLL/driver and hardware acceptance remains open. This guide does not promise unrestricted 2x–6x support on every NVIDIA card.

---

## ANR frame generation (optional, separate install)

[ANR](https://github.com/apex-compute/ANR) (Apex Neural Rendering) is an optional frame generator that runs on LARP's own native frame-generation presenter and pacer. It is not bundled and LARP never downloads it: install it yourself, and check the publisher's archive digest before extracting.

1. **Download the provider.** From the [FG-V.B20 release](https://github.com/apex-compute/ANR/releases/tag/FG-V.B20), download `anr-fg-V.B20-addon.zip`. Its expected SHA-256 is `750885d982b0e58e815004da698999f3b85f20c84a28c33cc15ae54e555f70ae`. Check it before extracting (`Get-FileHash anr-fg-V.B20-addon.zip -Algorithm SHA256` in PowerShell) and stop if the digest differs.
2. **Copy the provider beside `larp.exe`.** Extract the archive and copy its complete `Apex Neural Rendering FG\dlssg\` folder to `<larp.exe dir>\anr\dlssg\` (normally `Larp\bin\anr\dlssg\`). Inside that folder, rename **only** `nvngx_dlssg.dll` to `anr_fg.dll`, and leave the other files (`nr_fg.ini`, `path_table.json`, `size_table.json`, `adapters\`, `kernels\`, `kernels-portable\`, `programs\`) as shipped. LARP loads ANR only from that fixed path.
3. **Turn on frame generation.** ANR needs a supported camera hook and an active LARP upscaler (DLSS, FSR, or DittoSR). In F10 → **Frame generation**, choose `2x`–`6x`. Use LARP's own pacing: set `LARP_FG_BACKEND=ngx` (not Streamline) and restart if needed.
4. **Choose ANR.** In F10 → **Frame generator**, select **ANR**, or set `LARP_FRAME_GENERATOR=anr` or `5`. A missing `anr_fg.dll` is reported in status; ANR is never silently replaced by DLSS or FSR when explicitly named.

LARP clamps the effective multiplier to the cap the provider reports at first present.

## Source Builds and Direct Launch

From a configured Visual Studio C++ shell in the checkout:

```powershell
cargo build --release -p larp
.\target\release\larp.exe run 'D:\Game\game_scarlett_master.exe' --console series-s --execute
```

The build compiles replacements into `target\shader-replace\`. Discovery checks `shader-replace` beside the executable and one/two parent levels, plus the checkout fallback. Source builds can therefore run in place. For a custom target or runtime layout, set `LARP_SHADER_REPLACE` to the **generated DXIL directory**, not `shaders/replace` HLSL sources. Check the searched paths in startup logs.

Provide the runtime's `dlss`, `fsr` and `D3D12` folders as required by the chosen backends, and configure `LARP_DLSS_PATH` / `LARP_FSR_PATH` when they are outside discovery locations. Optional providers require their own complete DLL sets. Use explicit `LARP_CACHE_DIR` / `LARP_DATA_DIR` if reusing an existing install; run `config` in that environment to verify effective paths before migrating saves. See [runtime packaging](../scripts/README.md) for the private `packaging/` submodule and provenance.

In PowerShell, commands beside the current directory need a relative or full executable path: `.\larp.exe nv-profile`, not `larp.exe nv-profile`. Query without elevation; explicit profile writes require an Administrator shell.
