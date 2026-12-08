# Windows runtime libraries

These unmodified DLLs were imported from the user-provided
`larp-v1.1.11-windows-nvidia-FULL.zip` (D3D12 / DLSS / FSR / VC++ runtimes) and
from NVIDIA Streamline SDK `streamline-sdk-v2.14.16.zip` (Streamline plugins).
Archive SHA-256 digests and every imported file's size and SHA-256 are recorded
in `runtime-manifest.json` in the source repository. Release packaging verifies
these records before writing either ZIP.

- `bin/D3D12`: Microsoft DirectX Agility SDK runtime and debug layer.
- `bin/dlss`: NVIDIA DLSS Super Resolution and Frame Generation runtimes (`nvngx_dlss.dll`, `nvngx_dlssg.dll`). `nvngx_dlssd.dll` is shipped for a future Ray Reconstruction integration and is **not wired** (`larp_gpu::dlssrr`, `LARP_RR_PROBE`). `nvngx_dlssnr.dll` (DLSS 5 Neural Rendering) is **not** shipped; place it yourself (or set `LARP_DLSS_NR_PATH`) and enable with `LARP_DLSS_NR` / F10 → DLSS 5 (`larp_gpu::dlssnr`).
- `bin/streamline`: NVIDIA Streamline production plugins for optional SR/FG backends (`sl.interposer.dll`, `sl.common.dll`, `sl.dlss.dll`, `sl.dlss_g.dll`, `sl.reflex.dll`, `sl.pcl.dll`). The DLSS-G model `nvngx_dlssg.dll` is **not** duplicated here; Streamline resolves it from `bin/dlss` via `paths_to_plugins`. Loaded when `LARP_SR_BACKEND` / `LARP_FG_BACKEND` select Streamline (or MFG Unlocker prefers it). `sl.dlss_d.dll` (RR) is **not** shipped until RR is wired; discovery is opt-in via `plugins_for(..., want_rr)`.
- `bin/fsr`: AMD FidelityFX loader, upscaler and frame generation runtimes.
- XeFG (`LARP_FRAME_GENERATOR=xefg` / `6`) and Apex ANR (`anr`) are **not** shipped: place Intel XeSS FG/XeLL DLLs under `xess/` (or `bin/xess`) yourself for native Windows AMD, or ANR under `anr/dlssg/`. MAKO is Linux/Proton-only via `LARP_MAKO_CONFIG` and is not a Windows runtime import.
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
