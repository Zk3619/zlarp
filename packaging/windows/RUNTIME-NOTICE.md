# Windows runtime libraries

These unmodified DLLs were imported from the user-provided
`larp-v1.1.11-windows-nvidia-FULL.zip` (D3D12 / DLSS / FSR / VC++ runtimes),
NVIDIA Streamline SDK `streamline-sdk-v2.14.16.zip` (Streamline plugins),
Intel XeSS SDK `XeSS_SDK_3.0.2.zip` (XeFG / XeLL), and Apex ANR FG
`anr-fg-V.B20-full.zip` (provider tree under `bin/anr/dlssg`, with the package
`nvngx_dlssg.dll` renamed to `anr_fg.dll` so it never shadows NVIDIA DLSS-G).
Archive SHA-256 digests and every imported file's size and SHA-256 are recorded
in `runtime-manifest.json` in the source repository. Release packaging verifies
these records before writing either ZIP.

- `bin/D3D12`: Microsoft DirectX Agility SDK runtime and debug layer.
- `bin/dlss`: NVIDIA DLSS Super Resolution and Frame Generation runtimes (`nvngx_dlss.dll`, `nvngx_dlssg.dll`). `nvngx_dlssd.dll` is shipped for a future Ray Reconstruction integration and is **not wired** (`larp_gpu::dlssrr`, `LARP_RR_PROBE`). `nvngx_dlssnr.dll` (DLSS 5 Neural Rendering) is **not** shipped; place a verified build yourself (or set `LARP_DLSS_NR_PATH`) and enable with `LARP_DLSS_NR` / F10 → DLSS 5 (`larp_gpu::dlssnr`). Do **not** confuse NVIDIA `nvngx_dlssg.dll` here with Apex ANR's similarly named package file (see `bin/anr`).
- `bin/streamline`: NVIDIA Streamline production plugins for optional SR/FG backends (`sl.interposer.dll`, `sl.common.dll`, `sl.dlss.dll`, `sl.dlss_g.dll`, `sl.reflex.dll`, `sl.pcl.dll`). The DLSS-G model `nvngx_dlssg.dll` is **not** duplicated here; Streamline resolves it from `bin/dlss` via `paths_to_plugins`. Loaded when `LARP_SR_BACKEND` / `LARP_FG_BACKEND` select Streamline (or MFG Unlocker prefers it). `sl.dlss_d.dll` (RR) is **not** shipped until RR is wired; discovery is opt-in via `plugins_for(..., want_rr)`.
- `bin/fsr`: AMD FidelityFX loader, upscaler and frame generation runtimes.
- `bin/xess`: Intel XeSS SDK 3.0.2 redistributables for opt-in XeFG (`LARP_FRAME_GENERATOR=xefg` / `6` on native Windows AMD): `libxess_fg.dll`, `libxell.dll`, and `libxess.dll` (dependency). Loaded from `<larp.exe dir>\xess\`.
- `bin/anr/dlssg`: Apex ANR FG V.B20 provider tree for opt-in `LARP_FRAME_GENERATOR=anr` / `5`. The package's `nvngx_dlssg.dll` is stored as **`anr_fg.dll`** (SHA-256 `94dc4f10…`) plus its `nr_fg.ini` / tables / `programs` / kernels. This is **not** NVIDIA DLSS-G and must not overwrite `bin/dlss/nvngx_dlssg.dll`. OptiScaler `dxgi.dll` from the full zip is **not** imported. MAKO remains Linux/Proton-only via `LARP_MAKO_CONFIG`.
- `bin/msvcp140.dll`, `bin/vcruntime140*.dll`: Microsoft Visual C++ runtime.

These third-party DLLs retain their respective vendors' terms; the repository's
GPL license does not relicense them. The supplied base archive contains no
separate vendor license texts. Streamline redistributables remain under NVIDIA's
Streamline license. When updating or distributing these libraries, maintain their
applicable notices and redistribution terms alongside this file.

The base archive's old executable and replacement shaders are replaced with
outputs from this repository. Launch/setup scripts and default options are
maintained under `scripts/` and `packaging/windows/options.ini`; release README,
build details and manifests are generated from the requested release version.
No game files, user paths, saves, mods, logs or caches are imported.
