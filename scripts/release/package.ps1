# Stream tracked runtime assets and matching build outputs straight into versioned ZIPs.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^v?(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z]+([.-][0-9A-Za-z]+)*)?$')][string]$Version,
    # Optional test-channel suffix: -Rc 1 → version 1.2.6-rc.1 (do not also put -rc.n in -Version).
    [ValidatePattern('^([1-9][0-9]*)?$')][string]$Rc = '',
    # Filename/manifest GPU label. Empty omits the segment (…-windows-UPDATE.zip).
    [ValidateSet('nvidia', 'amd', 'NVIDIA', 'AMD', 'Nvidia', 'Amd', '')][string]$Gpu = 'nvidia',
    [ValidateSet('Both', 'FULL', 'UPDATE')][string]$Package = 'Both',
    [string]$OutputDirectory,
    [string]$ExecutablePath,
    [string]$ShaderDirectory,
    # Defaults to <repo>/packaging (private submodule). Tests may pass a fixture tree.
    [string]$PackagingRoot
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName System.IO.Compression.FileSystem
Add-Type -AssemblyName System.IO.Compression
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$Version = $Version -replace '^v', ''
if ($Rc -ne '') {
    if ($Version -match '-') {
        throw "Version already includes a prerelease suffix ($Version); omit -Rc or pass a plain X.Y.Z."
    }
    $Version = "$Version-rc.$Rc"
}
$Gpu = $Gpu.ToLowerInvariant()
$gpuSegment = if ($Gpu -ne '') { "-$Gpu" } else { '' }
$gpuLabel = switch ($Gpu) {
    'nvidia' { 'NVIDIA' }
    'amd' { 'AMD' }
    default { '' }
}
$stem = "zlarp-v$Version-windows$gpuSegment"
if (-not $OutputDirectory) { $OutputDirectory = Join-Path $root 'dist' }
$OutputDirectory = [IO.Path]::GetFullPath($OutputDirectory)
$kinds = @(if ($Package -eq 'Both') { 'FULL'; 'UPDATE' } else { $Package })
$outputs = @($kinds | ForEach-Object { Join-Path $OutputDirectory "$stem-$_.zip" })
$checksumPath = Join-Path $OutputDirectory "$stem-$Package-SHA256SUMS.txt"
if (-not $ExecutablePath) {
    Push-Location -LiteralPath $root
    try {
        # Read the configured target directory only; packaging never invokes a build.
        $metadataText = & cargo metadata --no-deps --format-version 1 --offline
        if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed.' }
        $metadata = $metadataText | ConvertFrom-Json
        $ExecutablePath = Join-Path $metadata.target_directory 'release\larp.exe'
    } finally { Pop-Location }
}
if (-not $ShaderDirectory) { $ShaderDirectory = Join-Path $root 'target\shader-replace' }
$buildHint = 'Build first: run .\scripts\build\build.ps1 from the repository root, then retry packaging. For custom build outputs, supply -ExecutablePath and -ShaderDirectory.'
if (-not (Test-Path -LiteralPath $ExecutablePath -PathType Leaf)) { throw "Missing release executable: $ExecutablePath. $buildHint" }
if (-not (Test-Path -LiteralPath $ShaderDirectory -PathType Container)) { throw "Missing compiled shader directory: $ShaderDirectory. $buildHint" }
$ExecutablePath = (Resolve-Path -LiteralPath $ExecutablePath).Path
$ShaderDirectory = (Resolve-Path -LiteralPath $ShaderDirectory).Path

# Only explicitly selected files enter a package: never caches, game paths, saves, mods or logs.
$shared = [ordered]@{}
$localeDirectory = Join-Path $root 'locales'
if (-not (Test-Path -LiteralPath $localeDirectory -PathType Container)) {
    throw "Missing locale catalog directory: $localeDirectory"
}
foreach ($locale in Get-ChildItem -LiteralPath $localeDirectory -Filter '*.json' -File | Sort-Object Name) {
    $shared["Larp/locales/$($locale.Name)"] = $locale.FullName
}
$rootEntrypoints = @('configure.cmd', 'series-x.cmd', 'series-s.cmd')
Get-ChildItem -LiteralPath (Join-Path $root 'scripts\launchers') -File | Where-Object {
    $_.Extension -in '.cmd', '.bat'
} | Sort-Object Name | ForEach-Object {
    $path = if ($_.Name -in $rootEntrypoints) { "Larp/$($_.Name)" } else { "Larp/scripts/launchers/$($_.Name)" }
    $shared[$path] = $_.FullName
}
foreach ($layer in @('runtime', 'maintenance', 'diagnostics')) {
    Get-ChildItem -LiteralPath (Join-Path $root "scripts\$layer") -File | Where-Object {
        $_.Extension -in '.ps1', '.cmd', '.bat'
    } | Sort-Object Name | ForEach-Object {
        $shared["Larp/scripts/$layer/$($_.Name)"] = $_.FullName
    }
}
$shared['Larp/bin/larp.exe'] = $ExecutablePath
$shaderFiles = @(Get-ChildItem -LiteralPath $ShaderDirectory -File -Recurse | Where-Object {
    $_.Extension -in '.dxil', '.views', '.interface'
} | Sort-Object FullName)
if (-not ($shaderFiles | Where-Object { $_.Extension -eq '.dxil' })) { throw "No compiled replacement shaders found in $ShaderDirectory. $buildHint" }
foreach ($file in $shaderFiles) {
    $relative = $file.FullName.Substring($ShaderDirectory.TrimEnd('\').Length + 1).Replace('\', '/')
    $shared["Larp/bin/shader-replace/$relative"] = $file.FullName
}
if (-not $PackagingRoot) { $PackagingRoot = Join-Path $root 'packaging' }
$PackagingRoot = [IO.Path]::GetFullPath($PackagingRoot)
$runtimeManifestPath = Join-Path $PackagingRoot 'windows\runtime-manifest.json'
if (-not (Test-Path -LiteralPath $runtimeManifestPath -PathType Leaf)) {
    throw "Missing packaging runtime manifest: $runtimeManifestPath. Run git submodule update --init and git lfs pull in packaging/, or pass -PackagingRoot."
}
$shared['Larp/controls.example.ini'] = Join-Path $root 'docs\controls.example.ini'
$shared['Larp/LICENSE'] = Join-Path $root 'LICENSE'
$shared['Larp/RUNTIME-NOTICE.md'] = Join-Path $PackagingRoot 'windows\RUNTIME-NOTICE.md'
# User-facing performance self-test + log feedback (Chinese body; ASCII zip path).
$shared['Larp/PERF-SELFTEST.zh-CN.md'] = Join-Path $root 'docs\user-perf-selftest.zh-CN.md'

$shared['Larp/runtime-manifest.json'] = $runtimeManifestPath
$runtimeManifest = Get-Content -LiteralPath $runtimeManifestPath -Raw | ConvertFrom-Json
$runtime = [ordered]@{}
foreach ($file in $runtimeManifest.files) {
    if ($file.path -notmatch '^bin/(D3D12|dlss|fsr|streamline)/[^/]+\.dll$|^bin/(msvcp140|vcruntime140|vcruntime140_1)\.dll$|^bin/xess/[^/]+$|^bin/anr/dlssg/.+$') {
        throw "Unexpected runtime manifest path: $($file.path)"
    }
    $path = Join-Path $PackagingRoot "windows\runtime\$($file.path)"
    if ((Get-Item -LiteralPath $path).Length -ne $file.bytes -or
        (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $file.sha256) {
        throw "Runtime asset differs from runtime-manifest.json: $path"
    }
    if ($runtime.Contains("Larp/$($file.path)")) { throw "Duplicate runtime asset: $($file.path)" }
    $runtime["Larp/$($file.path)"] = $path
}
foreach ($required in @('bin/D3D12/D3D12Core.dll', 'bin/D3D12/d3d12SDKLayers.dll',
        'bin/dlss/nvngx_dlss.dll', 'bin/dlss/nvngx_dlssd.dll', 'bin/dlss/nvngx_dlssg.dll',
        'bin/dlss/nvngx_dlssnr.dll', 'bin/dlss/nvngxruntime.dll',
        'bin/fsr/amd_fidelityfx_loader_dx12.dll', 'bin/fsr/amd_fidelityfx_framegeneration_dx12.dll',
        'bin/fsr/amd_fidelityfx_upscaler_dx12.dll', 'bin/msvcp140.dll', 'bin/vcruntime140.dll', 'bin/vcruntime140_1.dll',
        'bin/streamline/sl.interposer.dll', 'bin/streamline/sl.common.dll', 'bin/streamline/sl.dlss.dll',
        'bin/streamline/sl.dlss_g.dll', 'bin/streamline/sl.reflex.dll', 'bin/streamline/sl.pcl.dll',
        'bin/xess/libxess_fg.dll', 'bin/xess/libxell.dll', 'bin/anr/dlssg/anr_fg.dll')) {
    if (-not $runtime.Contains("Larp/$required")) { throw "Missing runtime asset: $required" }
}

Push-Location -LiteralPath $root
try {
    $commit = & git rev-parse HEAD
    if ($LASTEXITCODE -ne 0) { throw 'Cannot determine source commit.' }
    $dirty = [bool](& git status --porcelain --untracked-files=normal)
    if ($LASTEXITCODE -ne 0) { throw 'Cannot determine source status.' }
} finally { Pop-Location }
$exeHash = (Get-FileHash -LiteralPath $ExecutablePath -Algorithm SHA256).Hash.ToLowerInvariant()
$timestamp = [DateTimeOffset]::UtcNow

function Add-TextEntry($Archive, [string]$Name, [string]$Text) {
    $entry = $Archive.CreateEntry($Name, [IO.Compression.CompressionLevel]::Optimal)
    $entry.LastWriteTime = $timestamp
    $stream = $entry.Open()
    try {
        $bytes = [Text.UTF8Encoding]::new($false).GetBytes($Text.Replace("`r`n", "`n"))
        $stream.Write($bytes, 0, $bytes.Length)
    } finally { $stream.Dispose() }
}

$platformTitle = if ($gpuLabel -ne '') { "Windows ($gpuLabel)" } else { 'Windows' }
# Both ZIPs use these exact bytes for shared files and metadata.
$readme = @"
zlarp v$Version - $platformTitle

Extract the Larp folder. On first installation, run configure.cmd and select
the folder containing game_scarlett_master.exe.
Start series-x.cmd / series-s.cmd. Input-specific keyboard/gamepad launchers
and the alternate game-folder selector live in scripts/launchers/.
NVIDIA shader heap setup and the optional Defender exclusion shortcut live
in scripts/maintenance/. GPU timing and log-bundle shortcuts live in scripts/diagnostics/.
Performance self-test (Chinese): open PERF-SELFTEST.zh-CN.md,
or run scripts\diagnostics\perf-selftest-zh.cmd; then scripts\diagnostics\zip-logs.cmd.
F10 opens settings. Frame-rate limits are controlled and saved in F10 (default: unlimited).
Legacy options.ini frame_rate entries are ignored, including the old default of 60.

FULL includes the runtime DLLs and initial options.ini. UPDATE requires an
existing complete installation. Extract it over that installation, replacing
program files while keeping options.ini, controls.ini, game-dir.txt, data and cache.
Both packages contain the same executable, replacement shaders and launch scripts.
Keep the entire scripts/ folder intact, including scripts/runtime/.
After upgrading an older package, obsolete numbered BAT files and
series-x-gpu-times.cmd at the Larp root can be removed; use their scripts/ copies.
Old bin/launch.ps1 and bin/configure.ps1 are unused by these launchers.

No game files are included. Third-party runtime provenance: RUNTIME-NOTICE.md.
Source: https://github.com/Zk3619/zlarp
Commit: $commit (working tree modified: $dirty)
"@
$buildInfo = "zlarp v$Version - $platformTitle`nCommit: $commit`nWorking tree modified: $dirty`nlarp.exe SHA-256: $exeHash`nBuilt package UTC: $($timestamp.ToString('o'))`n"
New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
$outputRoot = (Resolve-Path -LiteralPath $OutputDirectory).Path
# Serialize backup and publication in this directory. Keep the empty lock file so
# another process cannot acquire it between unlocking and deleting its pathname.
$lockPath = Join-Path $outputRoot '.package.lock'
$packageLock = [IO.File]::Open($lockPath, [IO.FileMode]::OpenOrCreate, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
$completed = @()
try {
    # Archive every previous release in the output root, including other versions
    # and package kinds. Existing backups and unrelated files stay in place.
    $previous = @(Get-ChildItem -LiteralPath $outputRoot -File | Where-Object {
        $_.Name -match '^zlarp-v.+-windows(-(nvidia|amd))?-((FULL|UPDATE)\.zip|(Both|FULL|UPDATE)-SHA256SUMS\.txt)$'
    } | Sort-Object Name)
    if ($previous.Count -gt 0) {
        $backupName = '{0}-{1}-bak' -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'), [Guid]::NewGuid().ToString('N')
        $backup = [IO.Path]::GetFullPath((Join-Path $outputRoot $backupName))
        if ([IO.Path]::GetDirectoryName($backup) -ne $outputRoot) { throw 'Backup path escaped the output directory.' }
        New-Item -ItemType Directory -Path $backup | Out-Null
        foreach ($file in $previous) {
            $source = [IO.Path]::GetFullPath($file.FullName)
            $destination = [IO.Path]::GetFullPath((Join-Path $backup $file.Name))
            if ([IO.Path]::GetDirectoryName($source) -ne $outputRoot -or
                [IO.Path]::GetDirectoryName($destination) -ne $backup -or
                ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw "Invalid release backup path: $source"
            }
            [IO.File]::Move($source, $destination)
        }
        Write-Host "Previous releases backed up: $backup"
    }
    for ($index = 0; $index -lt $kinds.Count; $index++) {
        $kind = $kinds[$index]
        $files = [ordered]@{}
        foreach ($name in $shared.Keys) { $files[$name] = $shared[$name] }
        if ($kind -eq 'FULL') {
            foreach ($name in $runtime.Keys) { $files[$name] = $runtime[$name] }
            $files['Larp/options.ini'] = Join-Path $PackagingRoot 'windows\options.ini'
        }
        $records = @()
        $output = $outputs[$index]
        # Backups are retained even if this run fails; never overwrite a file.
        $fileStream = [IO.File]::Open($output, [IO.FileMode]::CreateNew)
        $completed += $output
        try {
            $zip = [IO.Compression.ZipArchive]::new($fileStream, [IO.Compression.ZipArchiveMode]::Create, $true)
            try {
                foreach ($name in ($files.Keys | Sort-Object)) {
                    $path = $files[$name]
                    $entry = $zip.CreateEntry($name, [IO.Compression.CompressionLevel]::Optimal)
                    $entry.LastWriteTime = $timestamp
                    $sourceStream = [IO.File]::OpenRead($path)
                    try {
                        $entryStream = $entry.Open()
                        try { $sourceStream.CopyTo($entryStream) } finally { $entryStream.Dispose() }
                    } finally { $sourceStream.Dispose() }
                    $records += [ordered]@{
                        path = $name; bytes = (Get-Item -LiteralPath $path).Length
                        sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
                    }
                }
                Add-TextEntry $zip 'Larp/README.txt' $readme
                Add-TextEntry $zip 'Larp/BUILD.txt' $buildInfo
                $manifest = [ordered]@{
                    product = 'zlarp'; version = $Version; platform = 'windows'
                    package = $kind; root = 'Larp'; commit = $commit; dirty = $dirty
                    executable_sha256 = $exeHash; runtime_source_sha256 = $runtimeManifest.source_sha256
                    files = $records
                }
                if ($Gpu -ne '') { $manifest['gpu'] = $Gpu }
                Add-TextEntry $zip 'Larp/release-manifest.json' ($manifest | ConvertTo-Json -Depth 6)
                if ($kind -eq 'UPDATE') {
                    Add-TextEntry $zip 'INSTALL-UPDATE.txt' "zlarp v$Version UPDATE`nExtract Larp over an existing complete Larp installation. Keep user options.ini, controls.ini, game-dir.txt, data, cache and mods. This ZIP contains no default options.ini.`n"
                }
            } finally { $zip.Dispose() }
        } finally { $fileStream.Dispose() }
    }
    $checksums = @($outputs | ForEach-Object {
        '{0}  {1}' -f (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash.ToLowerInvariant(), [IO.Path]::GetFileName($_)
    }) -join "`n"
    $checksumStream = [IO.File]::Open($checksumPath, [IO.FileMode]::CreateNew)
    $completed += $checksumPath
    try {
        $checksumBytes = [Text.UTF8Encoding]::new($false).GetBytes($checksums + "`n")
        $checksumStream.Write($checksumBytes, 0, $checksumBytes.Length)
    } finally { $checksumStream.Dispose() }
    $outputs | ForEach-Object { Write-Host "Packaged: $_" }
    Write-Host "Checksums: $checksumPath"
} catch {
    # Only remove files created by this invocation; previous releases remain in backup.
    foreach ($created in $completed) { Remove-Item -LiteralPath $created -Force }
    throw
} finally { $packageLock.Dispose() }
