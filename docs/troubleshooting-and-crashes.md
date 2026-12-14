# Troubleshooting, Exit Codes & Crash Address Self-Diagnosis

Use this guide to diagnose any startup error, exit code, or mid-game crash in seconds using `Larp\logs\play.log` and `Larp\data\7952987A\crashes.log`.

---

## 1. Quick Exit Code Lookup Table

| Exit Code (Decimal) | Hex Code | Meaning | Primary Fix |
|---|---|---|---|
| **`-2005270523`** | `0x887A0005` | `DXGI_ERROR_DEVICE_REMOVED` (inspect the removal reason) | **NVIDIA:** Run `larp.exe nv-profile --mb 2048` (or `1024`) as Admin.<br>**AMD / Low VRAM:** Inspect DRED, adapter/driver and memory budget; try Series S. Preserve caches unless diagnostics identify a corrupt one. |
| **`-2005270522`** | `0x887A0006` | `DXGI_ERROR_DEVICE_HUNG` | See section 2A. Include the removal reason and DRED output from `play.log` when reporting the hang. |
| **`-1073741819`** | `0xC0000005` | Access violation | Check the faulting module first. If it names `amdxc64.dll` during shader compilation, see section 2B; this code alone does not identify an AMD compiler failure. |
| **`-1073740791`** | `0xC0000409` | Abort | Check the last diagnostic in `play.log` or `crashes.log` first. If it says `(WaterTarget): no host copy of the texture; stopping`, follow section 2C. |
| **`78`** | `0x4E` | larp's own stop: the GPU has no DirectX ray tracing (`host device: unsupported GPU` in `play.log`) | Not supported (see the GTX 10-Series entry in section 4). `LARP_ALLOW_NO_RT=1` runs anyway, expect a crash in 3D scenes. Under Wine/Proton, check `VKD3D_CONFIG` for `nodxr`. |
| **`-2147483645`** | `0x80000003` | Engine breakpoint / assertion (`int3`) | Check the `+0x...` offset in `Larp\data\7952987A\crashes.log` against **Section 3** below! (Usually missing `ttdb_graphics.ttpf` or custom `resolution` in `settings.ini`). |

---

## 2. Detailed Fixes for Common Errors

### A. Device removed (`0x887A0005`) versus device hung (`0x887A0006`)

`-2005270523` / `0x887A0005` is `DXGI_ERROR_DEVICE_REMOVED`; `-2005270522` / `0x887A0006` is `DXGI_ERROR_DEVICE_HUNG`. Record the failing call and `GetDeviceRemovedReason` result separately. DRED breadcrumbs/page faults may help narrow invalid GPU work or a reset; missing DRED data is not proof that the layer was uninvolved.

- **On NVIDIA GPUs:** An exhausted default **512 MiB shader heap** is one possible cause. Check the startup heap report; correcting it does not explain every hang or removal.
  - **Fix:** Open **PowerShell as Administrator** and run one command:
    ```powershell
    & "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048
    ```
    *(Use `--mb 1024` on 8 GB cards.)* Verify it applied by running `& "C:\path\to\Larp\bin\larp.exe" nv-profile`.
  - Make sure **Resizable BAR** is enabled in BIOS and Windows **Hardware-Accelerated GPU Scheduling (HAGS)** is on.
- **NVIDIA, removal minutes into play with the shader heap already set:** the log line `no breadcrumbs (... 0x887A0004)` in older builds is *not* the reason (it only means device-removed data was off); record the failing call and removal reason separately. To narrow the conditions associated with the removal, run one change at a time from a `cmd` window in the `Larp` folder, each until it crashes or clearly outlasts the usual time:
  1. `set LARP_D3D12_DRED=1` — request diagnostic breadcrumbs and page-fault data for the next run. Availability and timing depend on the runtime/driver. Attach that `play.log` to the issue. No in-flight list or page fault in the captured report does not prove that the layer was uninvolved; inspect the heap report and other evidence too.
  2. `set LARP_BYTE_VIEWS=0` — buffer views by element instead of the 1.620 byte-offset views.
  3. `set LARP_SHADER_REPLACE=0` — no replacement shaders (first start rebuilds the affected pipelines).
  Then `series-s.cmd`. A switch that changes reproducibility narrows the investigation; repeat the comparison before assigning a cause. The log also names Windows' TDR settings (`TdrLevel`, `TdrDelay`, `TdrDdiDelay`), and warns when a GPU hang would freeze the PC or blue-screen it instead of ending the run with a device removal.
- **On AMD GPUs (e.g., RX 6700 XT / 6900 XT / 7000 / 9000):**
  - Launch with **`series-s.cmd`** first (Series X mode allocates significantly larger heaps and ray-tracing pools).
  - Keep caches initially; driver-scoped Windows blobs are separated automatically. Rebuild only the affected cache if evidence points to stale or corrupt data.
  - In `options.ini`, set `stream_budget = 2500` (for 8–12 GB cards) to prevent VRAM eviction hangs during world entry.
- **Which D3D12 runtime runs:** larp.exe asks Windows for the Agility SDK runtime in `bin\D3D12\` (1.620). If that `D3D12Core.dll` is missing, or is another version, larp uses Windows' own runtime or the file's version, and says so in the log (`D3D12 runtime: asking Windows for SDK version ...`). To bisect a device removal, `set LARP_AGILITY=0` runs on Windows' own D3D12 runtime instead (it also turns byte-offset buffer views off).

### B. `exit -1073741819` (`0xC0000005`) on AMD RX 9060 XT / RX 9070 / RX 9070 XT
- **Cause:** AMD's `amdxc64.dll` shader compiler had two null-pointer crashes on RDNA 3/4 drivers:
  1. When a buffer's `getDimensions` size query shared a uniform heap handle with the buffer's loads.
  2. When compiling pixel shader `cad3ecfdcdcf2a7d` (breakable-glass alpha prepass).
- **Fix:**
  1. Use a current zlarp build containing the translator fixes and a compatible AMD driver. Keep the binary and its runtime package together; a community AMD test binary is a separate build, not proof that the local build has been validated.
  2. If upgrading across a translator change, back up and rebuild the affected pipeline cache so old DXIL is not reused. Preserve settings and unrelated game data.
  3. Launch `series-s.cmd`.
  4. If a specific new shader hash still faults on an experimental AMD driver, you can skip it via `$env:LARP_LEAVE_OUT = '<16-char-hex-hash>'`.

### C. `exit -1073740791` (`(WaterTarget): no host copy of the texture; stopping`)
- **First check host-device initialization.** The final `WaterTarget` message means the CPU readback path has no usable host copy; by itself it does **not** prove VRAM exhaustion. Inspect the earlier startup lines in `play.log`:
  - `host device: no D3D12 device; command lists will not run` marks host-device initialization failure. Use the attached `error` field and the preceding adapter lines to distinguish missing enhanced-barrier support or interfaces (`D3D12_OPTIONS12.EnhancedBarriersSupported`, `ID3D12Device10`, or `ID3D12GraphicsCommandList7`), a failed `D3D12CreateDevice` call (the default-adapter fallback can report an earlier candidate's error), and command-queue or fence creation failing after adapter selection. If the error points to missing capabilities, verify that your GPU meets the D3D12 requirements and update its driver.
  - `host device: skipping adapter without enhanced barriers` or `host device: skipping adapter (D3D12CreateDevice failed)` only means that candidate adapter was rejected; check whether `host device: selected high-performance adapter` appears afterward. Note that if all enumerated candidates are skipped and the default-adapter fallback succeeds without logging `selected`, startup continues normally — `host device: no D3D12 device; command lists will not run` is the definitive host-initialization failure line.
- **If a host device was created successfully**, investigate why the texture/readback copy could not be made:
  - Scroll up above the final `ERROR` in `play.log` for a `WARN` line saying `no host texture`, which includes the creation error, resource description, and layout; include that line in bug reports.
  - **Laptops & desktop CPUs with an iGPU:** set `Larp\bin\larp.exe` to **High Performance** in **Windows Settings > System > Display > Graphics** so Windows does not route it to integrated graphics.
  - **Tight VRAM on 6–8 GB GPUs:** use **`series-s.cmd`** (not `series-x.cmd`), keep `stream_budget = default` (on cards with less than 10 GiB of dedicated VRAM, automatic sizing picks one-third of the smaller of dedicated VRAM and the process's current card budget) or set `stream_budget = 2500` for 8–12 GB cards in `Larp\options.ini` (consistent with section 2A; avoid pinning overly low manual values unless testing 6 GB cards), and close VRAM-heavy background apps (web browsers, Wallpaper Engine, hardware-accelerated overlays).
  - **Windows commit pressure:** press `Win+R`, run `SystemPropertiesPerformance.exe`, then open **Advanced > Virtual memory** and choose **System managed size** on an SSD with free space.

### D. `Error: no replacement shaders: none of these folders exists`
- **Cause:** None of the logged shader replacement folders exists. Local source builds also probe the source-tree fallback; packaged builds should keep `shader-replace` beside the executable. With a custom target/runtime layout, set `LARP_SHADER_REPLACE` to the actual generated folder and check the logged search paths.
- **Fix:** Deploy the executable and generated DXIL from the same build into the complete runtime folder, or use [source-build discovery](setup-and-quickstart.md#source-builds-and-direct-launch) to run in place. The HLSL source folder is not a substitute for generated DXIL. Configure runtime DLL locations separately.

### E. Command Prompt Opens and Closes Immediately
- **Cause:** Either `configure.cmd` was never run (`no game-dir.txt`), `game-dir.txt` points to the wrong folder (no `game_scarlett_master.exe`), `options.ini` has an invalid value (`frame_rate` accepts `default`, `unlimited`, or an integer from `0` to `1000`), or you double-clicked `larp.exe` directly.
- **Fix:** Run `configure.cmd` first, check `Larp\options.ini`, and run `series-s.cmd` from an open Command Prompt window to read any error message printed.

- **Frame-rate and display settings:** The launcher leaves `LARP_FRAME_RATE` unset by default, so F10 controls the saved cap. The default cap is unlimited and vertical sync is off; `0` or `unlimited` also explicitly selects an unlimited cap. F10's Display page offers windowed, borderless fullscreen, and DXGI exclusive fullscreen, applies the selection immediately, and saves it in `menu_style.ini`. An explicit `LARP_DISPLAY_MODE` override fixes that menu option for the run.

- **`options.ini: not an option: game_dir =`:** remove `game_dir` from `options.ini`; run `configure.cmd` to update `game-dir.txt`. For direct runtime invocation, the corresponding environment variable is `LARP_GAME_DIR`.

---

## 3. Diagnosing `exit -2147483645` (`0x80000003`) by Exact Crash Offset

Whenever the game exits with **`-2147483645`**, open **`Larp\data\7952987A\crashes.log`** in Notepad and look at `#0` at the end of the file:
```text
larp: unhandled exception 0x80000003 at larp-image-b99f876b74d4a77f.dll+0x3e42541
```
Match the **`+0x...`** offset after `dll` to the table below:

### `+0x3e42541` — Crashes a Few Seconds After the Title Screen
- **Registers:** `rcx = 0x1f31873945e`, `rsi = 0xf98c39ca2f0cd62a`, `rdi = 0x29db39a8e9fc1f17`
- **Exact Cause:** Your game folder is missing **`data\ttdb\graphics\ttdb_graphics.ttpf`** (exact size **`34,411,776` bytes**). Incomplete game dumps sometimes only have `ttdb_peds.ttpf`, `ttdb_props.ttpf`, and `textures_loose.ttpf` inside `data\ttdb\` with no `graphics\` subfolder. When the game looks up a graphics texture database key while entering the world, it hits this exact breakpoint.
- **Fix:** Check `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf`. Restore/recheck that file from a complete game package, and verify `Larp\game-dir.txt` points to the complete game directory.

### `+0x247af2d` — Crashes Immediately at Startup (`System Init, Frame 0`) After Changing Resolution
- **Exact Cause:** On older builds, changing `resolution` away from the console preset's native output size (`3840x2160` on `series-x.cmd`, `1920x1080` on `series-s.cmd`) asserted the UI render-target pool check at `+0x247af2d`. Current builds automatically patch the retail UI pool (`+0x247AD4A` / `+0x247AD45`) for supported presets (`2560x1440`, `1920x1080`, `1664x936`, `1280x720`, plus `3440x1440` and `5120x1440`), so this error now only triggers on older versions or unsupported custom dimensions.
- **Fix:**
  1. Update to a recent build that supports `2560x1440` / `1440p`, `1920x1080` / `1080p`, `1664x936` / `936p`, and `1280x720` / `720p` on Series X, or delete `resolution = ...` from `Larp\data\7952987A\settings.ini` to reset to console default.
  2. You can also keep output resolution higher and lower **`Upscaler Scale`** in the `F10` menu (`Quality` / `Balanced` / `Performance`) to reduce internal rendering load.
  3. For **21:9 / 32:9 Ultrawide**, use `resolution = 3440x1440` or `5120x1440` (or [VI-Ultrawide](https://github.com/outcome/VI-Ultrawide)).

### `+0x2473e88` — Render-Target Alias Pool Is Full
- **Observed Cause:** The title requested more aliased render targets for one step than its pool holds. This address is build-specific; attach the complete crash log when the context differs.
- **What to Try:** Lower the internal render size with `upscaler_mode = quality` or `balanced`. Restore experimental quality options to `default` before reporting.

### `+0x2219650` — Crashes During Boot Screens on Series S
- **Registers:** `rdx = rdi = 0x882000`, `r8 = rsi = 0x10000`
- **Reported scenario:** This offset has been reported during Series S boot with native scaling. The offset and a native scale alone do not prove a universal hardware or mode limitation; retain the full crash log.
- **Fix:** Open `Larp\data\7952987A\settings.ini` and change `upscaler_mode` to `quality` or `performance`, or use `series-x.cmd`.

### `+0x2237178` or `+0x2237320` — Crashes Within 1 Second (`System Init, Frame 0`)
- **Exact Cause:** Package mount failure — `appdata0.rpf` is missing, corrupted, renamed (e.g. `appdata0 (1).rpf`), or `game_scarlett_master.exe` is in a parent folder above the `.rpf` files.
- **Fix:** Keep `game_scarlett_master.exe` in the exact same directory as `appdata0.rpf` and the other `.rpf` archives, and re-run `configure.cmd`.

### `+0x1ce6e13` or `+0x29defb1` — Crashes During Boot or 1–4 Minutes Into Loading Screen
- **Exact Cause:** An extracted `.rpf` may be smaller than expected, or contain zeros at its expected size after an interrupted copy/extraction (often `pack\story000_restofworld\story000_restofworld.rpf` or `levels.rpf`).
- **Fix:** Compare the `.rpf` files with a fresh extraction from your verified original archive for the same build; compare size first, then SHA-256 if sizes match.

### `+0x4dcbc9d` — Crashes About 15 Seconds After Launch (`Frame: 82`)
- **Registers:** `rax = 0x17fb0`, `rbx = 0x50`, `rsi = r8 = 0x6c0`
- **Exact Cause:** The game could not set up your default playback device (it uses Windows spatial audio, `ISpatialAudioClient`, on it) and went on without an audio output. In that mode its audio mix takes the audio stream lock and returns without giving it back (a bug in the game that a console never reaches). The audio thread then waits on that lock forever, nothing empties the effect command buffers the game fills every tick, and the game breaks when one is full.
- **Fix:** Fixed in larp: the game's early return now goes through its own unlocking exit, so the game keeps running. It has no sound while it has no output, and the log says so (`audio: the title found no audio output it could use`); it may stay silent until the playback device changes or you restart the game. What may help: on the one PC where this was seen, the default playback device had never had its spatial sound set, and setting it once (**Settings → System → Sound → your device → Spatial sound → Windows Sonic for Headphones**, then back to **Off** if you like) made the game's setup succeed from then on. Which step of the setup failed there is not known.

### `+0x2279daa` — Streaming Deadlock Check During Prestream
- **Observed Cause:** The title's streaming deadlock check fired while a scripted prestream was paused and the stream pool was full. Reports associate this with a custom low `stream_budget` or low-memory GPUs; the address alone does not establish which condition applied.
- **What to Try:** Remove a custom `stream_budget` from `options.ini` to restore the automatic value. On low-memory GPUs, lower Texture Detail in F10 and include the full crash log in a report.

### `+0x2215c35` or `+0x23cf683` — Freeze for 30 Seconds Followed by Crash
- **Exact Cause:** The title's 30-second hang watchdog fired because the main loop stalled (usually heavy first-time shader compilation or disk I/O stall).
- **To see what stalled:** `set LARP_STACKS_AT_KILL=1` prints every thread's stack at the kill. **To ride out a stall:** `set LARP_TITLE_WATCHDOG=0` tells the watchdog to quit (a real hang then no longer ends by itself).
- **Fix:** Simply relaunch — already-compiled pipeline blobs in `Larp\cache` are kept, so the next start picks up right where it left off.

### `+0x29e0880` — 30-Second Watchdog Kill (Second Form)
- **Exact Cause:** The title's watchdog wrote `0x4d795ee1` to address 0 because its frame loop had not advanced for 30 seconds. This is the other form of the kill at `+0x23cf683`: the watchdog has two exit paths and both end by writing to address 0, which shows as an access violation `(write 0x0)` with `+0x2215c35` (the watchdog's own function) one frame up.
- **What the report now carries:** every other thread's stack, printed with this exception (`LARP_STACKS_AT_KILL=0` turns it off). That stack names what the frame loop stood in — pipelines compiling for the first time, a slow disk, or a stall in a layer.
- **What to Try:** Start again — pipelines already compiled are kept. `LARP_TITLE_WATCHDOG=0` tells the watchdog to quit instead of ending the run.

### `+0x22106e0` — Breakpoint During the Crash Dump, After the Watchdog Kill
- **Exact Cause:** A title worker thread reached the title's own assertion stub while the process was already being torn down by its watchdog. This breakpoint is listed **after** the kill (`+0x2215c35`, `+0x23cf683` or `+0x29e0880`) in the same `crashes.log` block; it is the tail of that kill, not what ended the run. `#1` is `+0x2219650`, the `int3` that follows a virtual call the title expects never to return.
- **What to Try:** Read the exception listed before it in `crashes.log` — that one names the real cause (a watchdog kill, above).

### `+0x1e1d3a7` — Resource Allocation Failed (Host Out of Commit)
- **Exact Cause:** The title's `CreateCommittedResource` wrapper got a null resource and its own check trapped (`call +0x5f3fcc0; test rax,rax; je +0x1e1d3a7`). The reported case had `r11 = 0xc000012d` (`STATUS_COMMITMENT_LIMIT`): Windows had no commit room left, which RAM and the page file make together.
- **What to Try:** Close memory-heavy applications, and give the page file space on a drive that has it (**Advanced > Virtual memory**); a page file on a drive with no free space cannot grow when the title needs it.

---

## 4. Visual, Audio & Input Quirks

- **Controller / Keyboard / Mouse Doesn't Respond at Title Screen:**
  - Wait for the pipeline compilation counter at the top of the screen to finish! Input is intentionally held until all queued pipelines finish compiling.
  - If a controller still doesn't respond afterward, close **Steam** (Steam Input hijacks controllers) and **DS4Windows** (not needed — DualSense & DS4 work natively in Enhanced `larp.exe`).
- **1440p Monitor Shows a White Picture When Pressing `Alt+Enter` on `series-x.cmd`:**
  - Known quirk when stretching a `3840x2160` Series X swapchain via `Alt+Enter` on certain `2560x1440` displays (opening the pause menu temporarily restores it).
  - **Workaround:** Play in the normal window (Windows DWM scales it cleanly without white-out), use a third-party borderless window utility (e.g. Borderless Gaming), or run `series-s.cmd`.
- **Missing Voices / Audio During Phone Calls:**
  - zlarp includes `DECODE_CONVERT_OPUS` / `CONVERT_PCM` sample-rate conversion and XMA2 carry/resume handling. This does not establish that every missing-voice case is fixed: record the affected call/scene, audio device and matching build/runtime files.
  - *(Note: if the caller icon or subtitles shimmer/flicker while FSR Frame Generation is enabled, try toggling **Frame Generation: Off** in `F10`.)*
- **Windows Defender Flagging `larp.exe` / `larp.zip`:**
  - False positive: `larp.exe` is an unsigned Rust compatibility layer that maps and patches an Xbox PE executable in memory, which triggers generic heuristic detections. Full GPL-3.0 source is in this repository if you prefer to audit and run `cargo build --release -p larp` yourself.
- **GTX 10-Series (Pascal, e.g., GTX 1080 Ti) / Older GPUs Without DXR or Mesh Shaders:**
  - The game heavily uses DirectX 12 Ultimate features (Shader Model 6.6, hardware ray tracing / DXR, tiled resources). Cards without DXR / SM 6.6 (GTX 10-series, GTX 16-series) are not supported by Larp's GPU layer.
- **Linux / Proton (`vkd3d-proton`):**
  - Use the **Linux/Proton release zip** and the `linux/` scripts inside it (see `README-LINUX.txt` in the zip) — do not use `configure.cmd`/`series-x.cmd` on Linux (Windows PowerShell wrappers). Scripts are pure LF.
  - Black world/models but UI fine on Linux = Wine's stub `d3dcompiler_47.dll`: run `linux/setup.sh` (installs Microsoft's real one) or `winetricks -q d3dcompiler_47`.
  - **NVIDIA 12 GB / Series X on Wine:** if VRAM is exhausted while entering the world, optionally try `LARP_WINE_NO_SPARSE=0` for one launch. It restores reserved/tiled buffers and may reduce card memory use on some systems (community [#900](https://github.com/gamingwithhomie/larp/pull/900)); this has not been verified locally. Keep the Wine default `1` otherwise, and switch back to `1` if `intermapRegisterDmaMapping` failures, hangs or instability appear. This is an experiment, not a recommended default.
- **`controls.ini` Seems Ignored / Wrong Keys:**
  - The log (`logs\play.log`) now tells you exactly: search `controls.ini` — either `loaded custom controls.ini path=... entries=N` or `no controls.ini found (default keybinds in use)` listing every path searched. Put `controls.ini` next to `options.ini` (the `Larp\` folder root), or set `LARP_CONTROLS_INI` to its full path. In-game, **F10 → Controls** (v1.1.3+) edits and saves it live.
- **Pipelines Compile Again on Every Launch (Same Version):**
  - Inspect the effective `cache_dir` and pipeline override using `config` in the launcher environment. Check whether two installs use different paths or a cleanup tool removes blobs. Driver/runtime, translation settings and replacement-shader changes can legitimately invalidate cache identities; a release label is not a guarantee that no new pipeline will compile. Preserve data and copy caches separately when moving an install.
- **Stuck in First-Person View After an Update:**
  - It's a saved setting, not your save file: press **F7** to toggle it back, or set `first_person = off` in `data\7952987A\settings.ini` (F10 → Picture → *First-person view* also shows its state). An accidental F7 press is the usual cause.
- **Pixelated / Blocky Shadows (Worse Above 1080p):**
  - Try in order: in-game RT Local Shadows on **Low**, `series-s.cmd` (its shadow setup differs), and F10 *Texture detail* at full. If the blocks appear only while pipelines are still compiling at launch and clear after a minute, that's pipeline warm-up, not settings. Still blocky afterwards? Attach `zip-logs` — we need the first `refused`/`dropped` lines.
- **Stutter Every 5 Seconds / Progressive Slowdown & Audio Crackle Over Time:**
  - **Update to v1.1.8+**, which removes the blocking 5-second GPU `settle()` hitch (`#464`), fixes the progressive host RAM leak (`#795`/`#826`), decouples XMA audio decoding from mixer stalls (`#515`), and adds `LARP_AUDIO_LOCK=1` (`#860`).
  - For shader-compile hitches while driving, launch with `LARP_PIPELINE_WAIT_MS=8`, keep your Windows pagefile on an SSD with room, and check pacing data in the `F9` panel.

---

## 5. How to Report a Bug Properly (`larp zip-logs`)

If your issue isn't solved above, bundle your logs with the following steps. The tool masks common Windows and Linux profile paths in text. Review file names and contents for personal information before sharing.

1. Open **PowerShell** or **Command Prompt** and run:
   ```powershell
   & "C:\path\to\Larp\bin\larp.exe" zip-logs
   ```
2. Find the generated `larp-logs-<timestamp>.zip` inside **`Larp\logs\`**.
3. Open a new issue at **[zlarp issues](https://github.com/Zk3619/zlarp/issues)** and attach:
   - The `larp-logs-*.zip` file
   - Your **GPU model + VRAM**, **driver version**, **CPU**, and **RAM** (builds that print the header below already have them in the log)
   - Whether you launched **`series-s.cmd`** or **`series-x.cmd`**

A log saying `host GPU has no mesh shaders (or no shader model 6.6)` identifies a missing pipeline capability. Reinstalling textures cannot add a D3D12 hardware feature. Distinguish this from corrupted assets using the actual adapter and driver capabilities.

## zlarp DXR startup check (0d5e92c compatibility)

A device with no DXR now stops during GPU creation with exit code 78 and `host device: unsupported GPU` in the log. `LARP_ALLOW_NO_RT=1` is an explicit diagnostic bypass, with host ray tracing disabled; 3D gameplay may stall or crash. DXR tier 1.0 starts with a warning and host RT off; tier 1.1 is required for host RT. Under Wine, inspect vkd3d-proton's reported capabilities and any `VKD3D_CONFIG=nodxr` setting. Clearing caches cannot add missing GPU features.

## Warm Manifest and Idle Startup Screen

The warm manifest is an optimization beside the native pipeline blobs (`warm-manifest-v1.bin`), not a save file. On a suspected incorrect warm hit, close the game and compare a launch with `LARP_WARM_MANIFEST=verify`, or `off` to bypass it. Alternatively back up/remove only that manifest after shutdown; retain the blob files and title data. Manifest identity includes build/translation settings, driver/runtime, selected environment inputs, static samplers and the loaded replacement shaders. A legitimate identity change can require warm-up; actual draws still create native PSOs.

A grey/idle title image is not by itself a successful launch. Only after the first compilation reaches 100% and input is released, try the controller's Start/Menu action for the corresponding idle state. If compilation is stalled or the process reports an error, collect logs instead. NVIDIA shadow workarounds and Wine sparse-buffer overrides are targeted experiments, not default fixes for unrelated crashes.


**What the zip holds:** every `*.log` and `*.txt` in `logs\` and `bin\logs\`, `options.ini`, `BUILD.txt`, `controls.ini`, each title's `crashes.log` and `settings.ini`, and the text files beside the compiled pipelines (`static-samplers.txt`, `quad-pipelines.txt`, `drawn-pipelines.txt`, under `cache/pipelines/` in the zip). Compiled pipelines, saves and Aftermath dumps are not included.

### What the first lines of `play.log` say

Each run starts its log with which larp it is and what it runs on, so a report can be read without asking:

```
larp           build v1.3.0-amd (AMD build), commit 0123456789ab
exe            larp.exe 41234432 bytes, SHA-256 <64 hex digits>
os             Windows 10.0 build 26100
cpu            AMD Ryzen 7 7800X3D 8-Core Processor, 16 logical processors
memory         32768 MB of RAM; commit limit 40960 MB (RAM and page file)
launch         --console series-s --execute; LARP_CONTROLS=mnk LARP_DATA_DIR=<path> ...
```

- `larp`: the release the program was built as. If it is not the version you meant to install, an older copy is being started.
- `exe`: compare the SHA-256 with the release's file to rule out a damaged or modified `larp.exe`.
- `os`: under Wine or Proton it names Wine's version and the host's kernel.
- `launch`: the options of `larp run` and every `LARP_*` variable set. A variable whose value is a path is listed by name only.
- `gpu` follows a few lines later, once the D3D12 device is made: the card's name, vendor and device id, driver version, its memory and the budget Windows gives the game.

No computer name, account name or serial number is written.

### "does not translate" lines

`shader: 29 of the title's 29 compute programs without a DXIL part did not translate ... (known, harmless, see #81)` is expected on every run that translates shaders and is not a crash cause. A `WARN ... shader: does not translate` line with a `hash=` is a different program: include it in a report.
