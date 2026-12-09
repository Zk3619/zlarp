# Releases — which one do I download?

For **zlarp** releases, first run `scripts/build/build.ps1`, then package the existing build outputs, locally maintained runtime and scripts using
[`scripts/release/package.ps1 -Version X.Y.Z`](../scripts/README.md). It produces
`zlarp-vX.Y.Z-windows-nvidia-FULL.zip` / `-UPDATE.zip`, a fixed `Larp/` root and
matching version metadata. The guide below describes the upstream community releases.

Maintainers: [upload or continue a GitHub release](../scripts/release/README.md)
with `scripts/release/publish.py`. Per-version release notes live in
[`docs/changelog/`](changelog/) (for example [`v0.0.1.md`](changelog/v0.0.1.md)).
Packages in `dist/` are ignored by Git and must be copied separately when
continuing from another device.

## Choose a build by its source and platform

[zlarp releases](https://github.com/Zk3619/zlarp/releases) contain this fork's integration. [Community releases](https://github.com/larpcity/larp/releases) are separate builds; community LarpCity branding, version numbers and platform labels do not prove zlarp coverage. This guide reflects the assessed community source `06c7b85`, not a live inventory of release assets. Linux/Proton and Windows AMD guidance must be checked against the selected build and its runtime; those hardware paths have not been validated locally.

A **FULL** archive supplies a complete runtime layout for a first install; an **UPDATE** archive updates an existing complete install. Neither includes game files. Keep the executable, generated replacement shaders, runtime DLL versions and vendor hash manifest together. A GitHub source ZIP is source, not a ready-to-run FULL runtime. The private `packaging/` submodule and Git LFS supply the locally maintained base files; see the packaging instructions above.

## Preserve saves and diagnose cache changes

Close the game and back up the effective data directory before updating. For bundled launchers this is `Larp/data`; custom launches can override it. Preserve both `saves` and `storage` under the title directory. Updating or moving an install does not migrate those paths automatically; verify `larp.exe config` in the same environment.

Keep existing caches. Native Windows blobs are separated by adapter, driver and PIX mode; translation, runtime and replacement-shader changes can require new compiled artifacts. `LARP_PIPELINE_CACHE_DIR` overrides the saved `pipeline_cache_dir`. A warm manifest can skip eligible prewarm work when its identity and blobs match; it does not eliminate PSO creation for actual draws. For suspected manifest issues, use `LARP_WARM_MANIFEST=off|verify` or back up only `warm-manifest-v1.bin` after shutdown before considering broader cache repair.

Release cache labels describe expected effects relative to the stated previous build: **NONE** means no planned cache invalidation, **PARTIAL** means affected pipelines/features need work, and **FULL** means broader translation/replacement changes require rebuilding. They are estimates, not guarantees: newly encountered pipelines, different settings, drivers or runtimes can still compile. Maintainers should inspect the complete translator, replacement-shader and pipeline identity diff and record the exact comparison refs; do not infer the cache label solely from a version number.

## Verify an archive

Compare published SHA-256 values against the exact downloaded asset: `Get-FileHash .\the-file.zip -Algorithm SHA256`. Preserve the release's source revision and runtime provenance with reports. Do not assume every historic/community release publishes the same files or digest fields.
