# Windows runtime libraries

These 11 unmodified DLLs were imported from the user-provided
`larp-v1.1.11-windows-nvidia-FULL.zip`. The archive SHA-256 and every imported
file's size and SHA-256 are recorded in `runtime-manifest.json` in the source
repository. Release packaging verifies these records before writing either ZIP.

- `bin/D3D12`: Microsoft DirectX Agility SDK runtime and debug layer.
- `bin/dlss`: NVIDIA DLSS, Ray Reconstruction and Frame Generation runtimes.
- `bin/fsr`: AMD FidelityFX loader, upscaler and frame generation runtimes.
- `bin/msvcp140.dll`, `bin/vcruntime140*.dll`: Microsoft Visual C++ runtime.

These third-party DLLs retain their respective vendors' terms; the repository's
GPL license does not relicense them. The supplied base archive contains no
separate vendor license texts. When updating or distributing these libraries,
maintain their applicable notices and redistribution terms alongside this file.

The base archive's old executable and replacement shaders are replaced with
outputs from this repository. Launch/setup scripts and default options are
maintained under `scripts/` and `packaging/windows/options.ini`; release README,
build details and manifests are generated from the requested release version.
No game files, user paths, saves, mods, logs or caches are imported.
