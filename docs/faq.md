# Frequently Asked Questions (Community Q&A)

Answers to the most common questions from Reddit and GitHub Issues.

---

### 1. Why is `larp`'s RAM usage (~10 GB) and FPS so much better than earlier builds? How does it handle UMA?
Console titles expect a 16 GB **Unified Memory Architecture (UMA)** where CPU and GPU share the same physical RAM. Earlier layers spent heavy CPU/PCIe time comparing, guarding, and mirroring memory pages every frame. `larp` avoids that overhead in four ways:
1. **Direct Graphics Heap Feed (`heapfeed.rs`):** Feeds the title's graphics heap (`0x10340000+0xae00000`) into a single GPU buffer over the async copy queue at title announcements — no page guards, no byte-by-byte CPU diffing, and no readbacks.
2. **D3D12 Tiled / Reserved Resources (`sparse.rs`):** Ray-tracing acceleration structures (BVH), triangle position pools, and streamed geometry use hardware tiled resources (`Tier 2+`), mapping physical VRAM tiles only where used.
3. **Pooled Placed Textures (`texheap.rs`):** Cuts textures from 64 MB `D3D12MemAlloc` heaps within your GPU's VRAM budget.
4. **Disk-Backed PSO Release (`pipeline/make.rs`):** Unasked graphics pipelines are compiled once to disk blobs and immediately freed from host RAM — saving **~11.7 GB of system RAM** compared to keeping all ~95,000 PSOs resident!

---

### 2. Is Ray Tracing on by default? What resolution does `series-s` vs `series-x` run at?
- **Ray Tracing:** **Yes!** Hardware Ray Tracing (DXR `Tier 1.1+` via `bvh.rs` / `rt.rs`) is **enabled automatically** in both `series-s` and `series-x` whenever your GPU supports hardware ray tracing.
- **Resolution:**
  - **`series-s.cmd`** outputs a `1920x1080` picture (upscaled via DLSS or FSR from internal render scale, e.g. 720p at Quality or 540p at Performance).
  - **`series-x.cmd`** defaults to `3840x2160` (4K) output (upscaled via DLSS or FSR from internal render scale, e.g. 1440p at Quality or 1080p at Performance).
  - **Playing Series X below 4K (to reduce VRAM usage):** You can set output resolution to `2560x1440` (`1440p`), `1920x1080` (`1080p`), `1664x936` (`936p`), or `1280x720` (`720p`) via **`F10` → Picture → `Resolution`** (standard 16:9 modes apply at a renderer reset on the supported retail build; ultrawide changes still require a restart), `settings.ini` (`resolution = 1440p`), or `$env:LARP_RESOLUTION = '1440p'`. The retail UI pool budget is updated with the output size so HUD/menus keep their 4K UI plane while render-target/G-buffer VRAM drops substantially. Unsupported builds retain restart-only behavior; see the [implementation and manual validation notes](live-resolution.zh-CN.md). Combine with **`--card-budget <MB>`** / **`--stream-budget <MB>`** or **`Texture Detail`** in `F10` if needed.
  - When you press **`Alt + Enter`** for Borderless Fullscreen, the window stretches cleanly to fill your monitor.

---

### 3. How do I go Fullscreen?
- Press **`Alt + Enter`** at any time in-game to toggle Borderless Fullscreen.
- Or, in Enhanced `larp.exe`, add `$env:LARP_DISPLAY_MODE = 'borderless'` inside `Larp\scripts\runtime\launch.ps1` to start in Borderless Fullscreen automatically every time.

---

### 4. I don't see `series-s.cmd`, `series-x.cmd`, or `configure.cmd`!
Two possibilities:
1. **Windows hides file extensions by default:** Look for files simply named **`configure`**, **`series-s`**, and **`series-x`** (with gear/command icons) in your `Larp\` folder.
2. **You downloaded the GitHub *Source code* ZIP instead of the release FULL ZIP:** Always download the **`...-FULL.zip`** asset from [**Releases**](https://github.com/Zk3619/zlarp/releases) (not "Source code (zip)"). The FULL zip contains the complete `Larp\` folder (`configure.cmd`, `series-s.cmd`, `series-x.cmd`, `bin\larp.exe`, `bin\dlss\`, `bin\fsr\`, `bin\D3D12\`, and `bin\shader-replace\`). Use the smaller **`...-UPDATE.zip`** only when updating an existing `Larp\` folder.

---

### 5. Do I still need NVIDIA Profile Inspector? Why did Profile Inspector not stop my crashes?
- **With Enhanced `larp.exe`:** **No** — just run `& "C:\path\to\Larp\bin\larp.exe" nv-profile --mb 2048` (or `1024` on 8 GB GPUs) once from an **Administrator PowerShell**.
- **Why manual Profile Inspector failed for many people:** Early guides copied from older builds told users to add `victory.exe` in step 10 instead of **`larp.exe`**! Because the executable is named **`larp.exe`**, adding `victory.exe` leaves `larp.exe` at the default 512 MiB heap (our startup `[advisor]` warns you if `larp.exe` is still at 512 MiB).
- **Manual NVIDIA Profile Inspector steps (if using stock `larp.exe`):**
  1. Open `nvidiaProfileInspector.exe`, click **Create new profile** (sun/star icon), name it `larp`.
  2. Enable the **Show unknown settings** filter icon (top bar) so hidden driver hex keys appear.
  3. Find **`0x001ABC0F`** and set it to **`0x80000000`** (2 GB, for 12 GB+ GPUs) or **`0x40000000`** (1 GB, for 8–10 GB GPUs).
  4. Click **Add application to current profile** and select **`Larp\bin\larp.exe`** *(NOT `victory.exe`!)*.
  5. Click **Apply changes** (top right).

---

### 6. Why does my game crash after 5–10 minutes on an 8 GB GPU (e.g., RTX 3070 Laptop / 4060), or have random frame drops while driving?
- **Crashes after 5–10 minutes:**
  1. Verify the NVIDIA shader heap (`0x001ABC0F`) is actually applied to **`larp.exe`** (`& "C:\path\to\Larp\bin\larp.exe" nv-profile` should say `1024 MiB` or `2048 MiB`, not `512 MiB`).
  2. Open `Larp\options.ini` and set **`stream_budget = 2000`** (or `2200`) so streamed textures don't exceed 8 GB VRAM as you drive across the map.
  3. Press **`F10`** in-game and set **Texture Detail** to **`-1`** if VRAM still hits 100%.
  4. On 16 GB RAM PCs, make sure your Windows **Pagefile (Virtual Memory)** is enabled on an SSD (System Managed or 16–32 GB).
- **Stutters / frame drops in new areas:**
  - Update to **v1.1.8+**, which fixes the progressive host RAM leak (`#795`/`#826`), removes the blocking 5-second GPU settle hitch (`#464`), and decouples XMA audio decoding from mixer stalls (`#515` + `LARP_AUDIO_LOCK=1`).
  - Ensure the game and `Larp\cache` are on an **NVMe SSD** (you can move `cache\pipelines` to another SSD with `LARP_PIPELINE_CACHE_DIR` or `pipeline_cache_dir` in `settings.ini`), and optionally run `scripts/maintenance/2b-Optional-Defender-Exclusion-RunAsAdmin.bat` to stop Windows Defender from scanning 75,000 `.blob` writes.
  - Since **v1.1.7 (#376)**, native Windows caches are automatically scoped by GPU and driver version (`blobs-windows-v1-...`), so you no longer need to manually wipe `cache\` after updating GPU drivers (though you can delete old legacy `cache\pipelines\blobs\` folders afterwards to reclaim ~6 GB).

---

### 7. Copying saves crashed Larp or started a new game from scratch!
- **Started from scratch:** The active profile directory is normally `Larp\data\7952987A\` when using the bundled `series-s.cmd` / `series-x.cmd` launchers, which set `LARP_DATA_DIR` to the package's `data` folder. For a custom launcher, check its `LARP_DATA_DIR`; `larp.exe config` prints the effective `data_dir` when run in the same environment. If `LARP_DATA_DIR` is unset, the Windows default is `%LOCALAPPDATA%\larp\data`. Copy **both** `saves\` **and** `storage\` into that profile directory, with no extra nested folder.
- **Crashed on launch after copying:** Do **NOT** copy `settings.ini` or `temp\` from Darner/VIctory — only copy the **`saves`** and **`storage`** folders! Delete `Larp\data\7952987A\settings.ini` if you accidentally copied another port's settings file.

---

### 8. Where did the source code come from, and what if I don't trust prebuilt `.exe` files?
- The original `src.zip` (`commit 1c2a608`, `GPL-3.0-or-later`) was published by CNF in Fluxer announcements.
- The [`stock-original`](https://github.com/gamingwithhomie/larp/tree/stock-original) branch is the **exact, unmodified** source archive.
- Every single line added in our Enhanced Fork (`main`) is public and auditable via GitHub commit diffs. If you never run prebuilt `.exe` binaries from the internet (good security practice!), simply install Rust + Visual Studio C++ Build Tools + Windows SDK and run `cargo build --release -p larp` yourself.

### What changed in the December 7 performance integration?

Community changes through `eb85fe3` reduce repeated GPU submission bookkeeping, shader analysis, audio scratch allocation and texture decoding work. DirectStorage retains zlarp's bounded backfill fairness while adding RAM-based automatic decompression limits. These changes passed source-level checks; gameplay FPS, audio quality, GPU validation and Wine behavior still require machine-specific testing. See the [integration report](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-eb85fe3-2026-12-07.md).

`LARP_WAIT_SPIN_US` is an optional latency experiment, disabled by default. Its polling phase can extend finite wait timeouts. TAA is no longer automatically disabled by an external upscaler; choose the TAA setting explicitly if needed.


- **If an NVIDIA device-removal crash persists after correcting the shader heap:** follow the [D3D12 device-removal diagnostics](troubleshooting-and-crashes.md#2-detailed-fixes-for-common-errors). `LARP_D3D12_DRED=1` requests command-list breadcrumbs and faulting GPU addresses where the driver provides them. In older logs, `no breadcrumbs (0x887A0004)` means DRED data was unavailable; it is not necessarily the device-removal reason.

---

### 9. Can I disable lens flares or the vignette effect?
There is currently no confirmed setting that disables the title's vignette or lens-flare effects. The settings menu exposes an **Untested** option named **Lens flare resolution shift** (`lens_flares_screen_res_div_exponent`, values `0`–`4`); its description says it divides the flare resolution by a power of two. This is a resolution control, not an on/off switch, and the project marks it untested, so it is not a verified fix for HDR or frame-generation artifacts. If you experiment with it, change only this value at a time and restore the original value if the image gets worse. For a useful bug report, include the Larp build, GPU/driver, HDR state, frame-generation mode, and a comparison with HDR or frame generation disabled.

## DXR capability and current community compatibility

zlarp requires DXR tier 1.1 for host ray tracing. Tier 1.0 runs with a warning and host RT disabled; a device reporting no DXR stops with exit 78 unless `LARP_ALLOW_NO_RT=1` explicitly bypasses the check. The bypass is for diagnosis and does not establish playable support. New performance options remain opt-in where documented; see [the 0d5e92c integration record](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0d5e92c-2026-12-07.md) for actual coverage and tests.


### Why does one key trigger several actions?
Aircraft action/movement/trigger keys suppress conflicting generic keyboard camera bindings and their prompts. Arrow alternatives can still activate shared D-pad navigation. Other bindings that share a physical key can send several controller buttons together; they are not mutually exclusive just because their labels describe different actions. Vehicle, aircraft and puzzle modes also route actions differently. In zlarp, use the F10 Controls page or the active `controls.ini` to give actions distinct keys, and check both primary and secondary bindings. The local semantic action names differ from community profiles; do not copy the community's raw button/action examples as local defaults. See [Controls & Input](controls-and-input.md).

### Where are the active cache, settings and saves?

Run `.\larp.exe config` (or the full executable path) in the same environment as the game. Bundled launchers set `LARP_CACHE_DIR` and `LARP_DATA_DIR` to their `Larp\cache` and `Larp\data` directories. Without overrides, the root is `LOCALAPPDATA`, then `XDG_CACHE_HOME`, then `$HOME/.cache`, with `larp/cache` and `larp/data` appended. Thus the non-Windows fallback data directory is also under `.cache`; this implementation does not use `XDG_DATA_HOME`. The title's settings, saves and storage are below `data_dir/7952987A`.

Set overrides before launch; changing a path does not copy existing saves. Keep both `saves` and `storage`, and preserve backups. `LARP_PIPELINE_CACHE_DIR` overrides the saved `pipeline_cache_dir` for pipeline storage only. See [setup](setup-and-quickstart.md) and the [December 8 compatibility record](community-main-06c7b85-2026-12-08.md) for the source-level changes and remaining hardware acceptance.
