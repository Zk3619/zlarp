# Integration tests: PowerShell/.NET/Git and checked-in DLLs; no game/system changes.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName System.IO.Compression.FileSystem
Add-Type -AssemblyName System.IO.Compression
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$work = Join-Path $root ('target\package-test-' + [Guid]::NewGuid().ToString('N'))
$savedEnvironment = @{}
Get-ChildItem Env:LARP_* | ForEach-Object { $savedEnvironment[$_.Name] = $_.Value }
function Assert($Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
function Entry-Text($Archive, [string]$Name) {
    $entry = $Archive.GetEntry($Name)
    Assert ($null -ne $entry) "Missing ZIP entry: $Name"
    $reader = [IO.StreamReader]::new($entry.Open())
    try { $reader.ReadToEnd() } finally { $reader.Dispose() }
}
function Entry-Hash($Entry) {
    $stream = $Entry.Open()
    $hash = [Security.Cryptography.SHA256]::Create()
    try { [BitConverter]::ToString($hash.ComputeHash($stream)).Replace('-', '').ToLowerInvariant() }
    finally { $hash.Dispose(); $stream.Dispose() }
}
function New-FixturePackaging([string]$Dir) {
    # Tiny stand-in for the private packaging submodule so public CI does not need LFS secrets.
    $required = @(
        'bin/D3D12/D3D12Core.dll', 'bin/D3D12/d3d12SDKLayers.dll',
        'bin/dlss/nvngx_dlss.dll', 'bin/dlss/nvngx_dlssd.dll', 'bin/dlss/nvngx_dlssg.dll',
        'bin/dlss/nvngx_dlssnr.dll', 'bin/dlss/nvngxruntime.dll',
        'bin/fsr/amd_fidelityfx_loader_dx12.dll', 'bin/fsr/amd_fidelityfx_framegeneration_dx12.dll',
        'bin/fsr/amd_fidelityfx_upscaler_dx12.dll', 'bin/msvcp140.dll', 'bin/vcruntime140.dll', 'bin/vcruntime140_1.dll',
        'bin/streamline/sl.interposer.dll', 'bin/streamline/sl.common.dll', 'bin/streamline/sl.dlss.dll',
        'bin/streamline/sl.dlss_g.dll', 'bin/streamline/sl.reflex.dll', 'bin/streamline/sl.pcl.dll',
        'bin/xess/libxess_fg.dll', 'bin/xess/libxell.dll', 'bin/anr/dlssg/anr_fg.dll'
    )
    $records = @()
    foreach ($rel in $required) {
        $path = Join-Path $Dir ('windows\runtime\' + ($rel -replace '/', '\'))
        New-Item -ItemType Directory -Path (Split-Path -Parent $path) -Force | Out-Null
        $bytes = [Text.Encoding]::ASCII.GetBytes("fixture:$rel")
        [IO.File]::WriteAllBytes($path, $bytes)
        $records += [ordered]@{
            path = $rel
            bytes = $bytes.Length
            sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
        }
    }
    New-Item -ItemType Directory -Path (Join-Path $Dir 'windows') -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $Dir 'windows\RUNTIME-NOTICE.md'), "fixture RUNTIME-NOTICE`n")
    [IO.File]::WriteAllText((Join-Path $Dir 'windows\options.ini'), "stream_budget = default`nblock_ime = on`n")
    $manifest = [ordered]@{
        source = 'package-test-fixture'
        source_sha256 = ('0' * 64)
        files = $records
    }
    $utf8 = [Text.UTF8Encoding]::new($false)
    [IO.File]::WriteAllText((Join-Path $Dir 'windows\runtime-manifest.json'),
        (($manifest | ConvertTo-Json -Depth 6) + "`n"), $utf8)
}
try {
    New-Item -ItemType Directory -Path "$work\shaders\heap-2097152", "$work\empty", "$work\game folder", "$work\packaging" -Force | Out-Null
    New-FixturePackaging "$work\packaging"
    [IO.File]::WriteAllText("$work\larp.exe", 'fixture executable - never run')
    [IO.File]::WriteAllText("$work\shaders\0123456789abcdef.compute.dxil", 'fixture shader')
    [IO.File]::WriteAllText("$work\shaders\heap-2097152\0123456789abcdef.compute.dxil", 'wide heap shader')
    [IO.File]::WriteAllText("$work\shaders\0123456789abcdef.compute.views", 'view metadata')
    [IO.File]::WriteAllText("$work\shaders\ignore.tmp", 'must not ship')
    [IO.File]::WriteAllText("$work\game folder\game_scarlett_master.exe", 'fixture game - never run')
    $packager = Join-Path $root 'scripts\release\package.ps1'
    $packaging = "$work\packaging"
    # Missing build outputs must stop packaging with an actionable build hint.
    foreach ($case in @(
        @{ ExecutablePath = "$work\missing.exe"; ShaderDirectory = "$work\shaders"; Error = 'Missing release executable:*' },
        @{ ExecutablePath = "$work\larp.exe"; ShaderDirectory = "$work\missing-shaders"; Error = 'Missing compiled shader directory:*' },
        @{ ExecutablePath = "$work\larp.exe"; ShaderDirectory = "$work\empty"; Error = 'No compiled replacement shaders*' }
    )) {
        $failed = $false
        try {
            & $packager -Version '1.2.0-test' -ExecutablePath $case.ExecutablePath `
                -ShaderDirectory $case.ShaderDirectory -OutputDirectory "$work\missing-output" `
                -PackagingRoot $packaging
        } catch {
            $failed = $_.Exception.Message -like $case.Error -and
                $_.Exception.Message.Contains('Build first: run .\scripts\build\build.ps1')
        }
        Assert $failed 'Missing build output did not provide a build command'
        Assert (-not (Test-Path "$work\missing-output")) 'Missing build output created release files'
    }
    foreach ($version in @('1.2.3-test', '1.2.4-test')) {
        & $packager -Version $version -ExecutablePath "$work\larp.exe" `
            -ShaderDirectory "$work\shaders" -OutputDirectory "$work\output" -PackagingRoot $packaging
    }
    $previousNames = @{}
    $firstPackageDirectory = $null
    foreach ($version in @('1.2.3-test', '1.2.4-test')) {
        $fullPath = @(Get-ChildItem -LiteralPath "$work\output" -Recurse -File -Filter "zlarp-v$version-windows-nvidia-FULL.zip")
        Assert ($fullPath.Count -eq 1) 'Previous version was lost or duplicated during backup'
        $versionDirectory = $fullPath[0].DirectoryName
        if ($version -eq '1.2.3-test') { $firstPackageDirectory = $versionDirectory }
        $full = [IO.Compression.ZipFile]::OpenRead("$versionDirectory\zlarp-v$version-windows-nvidia-FULL.zip")
        $update = [IO.Compression.ZipFile]::OpenRead("$versionDirectory\zlarp-v$version-windows-nvidia-UPDATE.zip")
        try {
            foreach ($pair in @(@('FULL', $full), @('UPDATE', $update))) {
                $kind, $archive = $pair
                $names = @($archive.Entries | ForEach-Object { $_.FullName } | Sort-Object)
                Assert (($names | Select-Object -Unique).Count -eq $names.Count) 'Duplicate ZIP entries'
                Assert (-not ($names | Where-Object { $_ -notlike 'Larp/*' -and $_ -ne 'INSTALL-UPDATE.txt' })) 'Unexpected root'
                Assert (-not ($names -match '(^|/)(data|cache|logs|mods)/|game-dir\.txt$|/controls\.ini$|ignore\.tmp$')) 'Private or temporary files shipped'
                $rootScripts = @($names | Where-Object { $_ -match '^Larp/[^/]+\.(cmd|bat|ps1)$' })
                Assert (-not (Compare-Object @('Larp/configure.cmd', 'Larp/series-s.cmd', 'Larp/series-x.cmd') $rootScripts)) 'Unexpected root script layout'
                foreach ($layer in @('launchers', 'maintenance', 'diagnostics', 'runtime')) {
                    foreach ($source in Get-ChildItem -LiteralPath (Join-Path $root "scripts\$layer") -File | Where-Object {
                        $_.Extension -in '.cmd', '.bat', '.ps1' -and $_.Name -notin 'configure.cmd', 'series-x.cmd', 'series-s.cmd'
                    }) {
                        Assert ($names -contains "Larp/scripts/$layer/$($source.Name)") "Missing layered script: $layer/$($source.Name)"
                    }
                }
                if ($previousNames.ContainsKey($kind)) {
                    Assert (-not (Compare-Object $previousNames[$kind] $names)) 'Version changed internal layout'
                }
                $previousNames[$kind] = $names
                $manifest = Entry-Text $archive 'Larp/release-manifest.json' | ConvertFrom-Json
                Assert ($manifest.version -eq $version -and $manifest.package -eq $kind) 'Wrong manifest version/kind'
                foreach ($record in $manifest.files) {
                    $entry = $archive.GetEntry($record.path)
                    Assert ($entry.Length -eq $record.bytes -and (Entry-Hash $entry) -eq $record.sha256) "Manifest mismatch: $($record.path)"
                }
                foreach ($document in @('Larp/README.txt', 'Larp/BUILD.txt')) {
                    Assert ((Entry-Text $archive $document).Contains("v$version")) "Stale version in $document"
                }
                Assert ($names -contains 'Larp/PERF-SELFTEST.zh-CN.md') 'Missing PERF-SELFTEST.zh-CN.md'
                Assert ((Entry-Text $archive 'Larp/PERF-SELFTEST.zh-CN.md') -match 'zip-logs') 'Self-test guide missing zip-logs steps'
                Assert ((Entry-Text $archive 'Larp/README.txt') -match 'PERF-SELFTEST|zip-logs|self-test') 'README omits self-test / zip-logs pointer'
            }
            Assert ($null -ne $full.GetEntry('Larp/options.ini')) 'FULL missing default options'
            Assert ((Entry-Text $full 'Larp/options.ini') -notmatch '(?m)^\s*frame_rate\s*=') 'Default options still configure a launcher cap'
            Assert ($null -eq $update.GetEntry('Larp/options.ini')) 'UPDATE overwrites user options'
            Assert ($null -eq $update.GetEntry('Larp/bin/dlss/nvngx_dlss.dll')) 'UPDATE unexpectedly ships DLLs'
            Assert ($null -eq $update.GetEntry('Larp/bin/streamline/sl.interposer.dll')) 'UPDATE unexpectedly ships Streamline DLLs'
            Assert ($null -ne $full.GetEntry('Larp/bin/streamline/sl.interposer.dll')) 'FULL missing Streamline runtime'
            Assert ((Entry-Text $update 'INSTALL-UPDATE.txt').Contains("v$version")) 'Wrong update version'
            foreach ($entry in $update.Entries | Where-Object { $_.FullName -like 'Larp/*' -and $_.FullName -ne 'Larp/release-manifest.json' }) {
                Assert ((Entry-Hash $entry) -eq (Entry-Hash ($full.GetEntry($entry.FullName)))) "FULL/UPDATE differ: $($entry.FullName)"
            }
        } finally { $full.Dispose(); $update.Dispose() }
        foreach ($line in Get-Content "$versionDirectory\zlarp-v$version-windows-nvidia-Both-SHA256SUMS.txt") {
            $digest, $name = $line -split '  ', 2
            Assert ((Get-FileHash -LiteralPath "$versionDirectory\$name" -Algorithm SHA256).Hash -eq $digest) 'Wrong ZIP checksum'
        }
    }
    Assert (@(Get-ChildItem "$work\output" -Directory -Filter '*-bak').Count -eq 1) 'Version change did not create a backup'
    [IO.File]::WriteAllText("$work\output\keep.txt", 'unrelated output')
    $before = @{}
    Get-ChildItem "$work\output" -File -Filter 'zlarp-*' | ForEach-Object {
        $before[$_.Name] = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash
    }
    # Repack the same version twice, preserving every previous ZIP and checksum.
    foreach ($count in @(2, 3)) {
        & $packager -Version '1.2.4-test' -Package UPDATE -ExecutablePath "$work\larp.exe" `
            -ShaderDirectory "$work\shaders" -OutputDirectory "$work\output" -PackagingRoot $packaging
        $backups = @(Get-ChildItem "$work\output" -Directory -Filter '*-bak')
        Assert ($backups.Count -eq $count) 'Repeated packaging reused a backup directory'
        Assert ([IO.File]::ReadAllText("$work\output\keep.txt") -eq 'unrelated output') 'Unrelated file moved'
        Assert (Test-Path "$firstPackageDirectory\zlarp-v1.2.3-test-windows-nvidia-FULL.zip") 'Existing backup changed'
        foreach ($name in $before.Keys) {
            $matches = @(Get-ChildItem "$work\output" -Recurse -File -Filter $name | Where-Object {
                $_.DirectoryName -ne "$work\output" -and (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash -eq $before[$name]
            })
            Assert ($matches.Count -ge 1) "Old release bytes lost: $name"
        }
    }
    $failed = $false
    try {
        & $packager -Version '1.2.5-test' -Package UPDATE -ExecutablePath "$work\larp.exe" `
            -ShaderDirectory "$work\empty" -OutputDirectory "$work\output" -PackagingRoot $packaging
    }
    catch { $failed = $_.Exception.Message -like '*No compiled replacement shaders*' }
    Assert $failed 'Empty shader set accepted'
    Assert (@(Get-ChildItem "$work\output" -Directory -Filter '*-bak').Count -eq 3) 'Failed validation moved existing releases'
    Assert (Test-Path "$work\output\zlarp-v1.2.4-test-windows-nvidia-UPDATE.zip") 'Failed validation removed current release'
    Assert (-not (Test-Path "$work\output\zlarp-v1.2.5-test-windows-nvidia-UPDATE.zip")) 'Failed package left a ZIP'
    # Single-kind output and v-prefixed versions must use the same version everywhere.
    & $packager -Version 'v1.2.5-test' -Package UPDATE -ExecutablePath "$work\larp.exe" `
        -ShaderDirectory "$work\shaders" -OutputDirectory "$work\output" -PackagingRoot $packaging
    Assert (Test-Path "$work\output\zlarp-v1.2.5-test-windows-nvidia-UPDATE.zip") 'Single UPDATE / version normalization failed'
    # Optional -Rc / -Gpu attachments: rc.n in the version, amd or omitted vendor segment.
    & $packager -Version '1.2.6' -Rc 1 -Gpu amd -Package UPDATE -ExecutablePath "$work\larp.exe" `
        -ShaderDirectory "$work\shaders" -OutputDirectory "$work\output" -PackagingRoot $packaging
    $rcAmd = "$work\output\zlarp-v1.2.6-rc.1-windows-amd-UPDATE.zip"
    Assert (Test-Path $rcAmd) 'Rc + amd naming failed'
    $rcZip = [IO.Compression.ZipFile]::OpenRead($rcAmd)
    try {
        $rcManifest = Entry-Text $rcZip 'Larp/release-manifest.json' | ConvertFrom-Json
        Assert ($rcManifest.version -eq '1.2.6-rc.1' -and $rcManifest.gpu -eq 'amd') 'Rc/amd manifest mismatch'
    } finally { $rcZip.Dispose() }
    & $packager -Version '1.2.7' -Rc 2 -Gpu '' -Package UPDATE -ExecutablePath "$work\larp.exe" `
        -ShaderDirectory "$work\shaders" -OutputDirectory "$work\output" -PackagingRoot $packaging
    $rcPlain = "$work\output\zlarp-v1.2.7-rc.2-windows-UPDATE.zip"
    Assert (Test-Path $rcPlain) 'Rc without GPU segment failed'
    $plainZip = [IO.Compression.ZipFile]::OpenRead($rcPlain)
    try {
        $plainManifest = Entry-Text $plainZip 'Larp/release-manifest.json' | ConvertFrom-Json
        Assert ($plainManifest.version -eq '1.2.7-rc.2') 'Plain rc version mismatch'
        Assert (-not $plainManifest.PSObject.Properties['gpu']) 'Omitted GPU still present in manifest'
    } finally { $plainZip.Dispose() }
    $failed = $false
    try {
        & $packager -Version '1.2.8-rc.1' -Rc 2 -Package UPDATE -ExecutablePath "$work\larp.exe" `
            -ShaderDirectory "$work\shaders" -OutputDirectory "$work\output" -PackagingRoot $packaging
    } catch { $failed = $_.Exception.Message -like '*already includes a prerelease*' }
    Assert $failed 'Combined Version prerelease and -Rc was accepted'

    # Exercise scripts at installed paths, including whitespace in installation/game paths.
    $installationParent = "$work\installed with spaces"
    [IO.Compression.ZipFile]::ExtractToDirectory("$firstPackageDirectory\zlarp-v1.2.3-test-windows-nvidia-FULL.zip", $installationParent)
    $installed = "$installationParent\Larp"
    & "$installed\scripts\runtime\configure.ps1" -GameDir "$work\game folder"
    foreach ($profile in @('auto', 'mnk', 'xbox', 'playstation')) {
        foreach ($seriesS in @($false, $true)) {
            $selection = & "$installed\scripts\runtime\launch.ps1" -InputProfile $profile -SeriesS:$seriesS -ValidateOnly
            Assert ($selection.Executable -eq "$installed\bin\larp.exe") 'Wrong executable root'
            Assert ($selection.Cache -eq "$installed\cache" -and $selection.Data -eq "$installed\data") 'Wrong user data root'
            Assert ([string]::IsNullOrEmpty($selection.FrameRate)) 'Launcher forced a frame cap'
            Assert ($selection.Console -eq $(if ($seriesS) { 'series-s' } else { 'series-x' })) 'Wrong console'
            $prompt = @{ auto = 'auto'; mnk = 'keys'; xbox = 'xbox'; playstation = 'playstation' }[$profile]
            Assert ($selection.Prompts -eq $prompt) 'Wrong input prompts'
            Assert ([string]::IsNullOrEmpty($env:LARP_DISPLAY_MODE)) 'Launcher overrides saved display mode'
        }
    }
    [IO.File]::WriteAllText("$installed\options.ini", "frame_rate = 144`nstream_budget = default`n")
    $selection = & "$installed\scripts\runtime\launch.ps1" -CardTimes -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.FrameRate) -and $selection.CardTimes -eq '1' -and $selection.Filter -eq 'info') 'Legacy cap overrides F10 or diagnostics options lost'
    # Reproduce upgrading a community FULL with the old default still in options.ini.
    [IO.File]::WriteAllText("$installed\options.ini", "frame_rate = 60`nstream_budget = default`n")
    [IO.File]::WriteAllText("$installed\controls.ini", 'user bindings')
    $zip = [IO.Compression.ZipFile]::OpenRead("$firstPackageDirectory\zlarp-v1.2.3-test-windows-nvidia-UPDATE.zip")
    try {
        foreach ($entry in $zip.Entries) {
            $destination = Join-Path $installationParent $entry.FullName
            New-Item -ItemType Directory -Path (Split-Path -Parent $destination) -Force | Out-Null
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $destination, $true)
        }
    } finally { $zip.Dispose() }
    Assert ([IO.File]::ReadAllText("$installed\options.ini").Contains('60')) 'Update overwrote options'
    $env:LARP_FRAME_RATE = '60'
    $selection = & "$installed\scripts\runtime\launch.ps1" -ValidateOnly
    Assert ([string]::IsNullOrEmpty($selection.FrameRate)) 'UPDATE retained the legacy 60 FPS environment override'
    Assert ([IO.File]::ReadAllText("$installed\controls.ini") -eq 'user bindings') 'Update overwrote bindings'
    Assert (Test-Path "$installed\game-dir.txt") 'Update removed game directory selection'
    # Check the real BAT/CMD quoting and relative references, not just direct PS invocation.
    Push-Location -LiteralPath "$work\empty"
    try {
        foreach ($entrypoint in Get-ChildItem -LiteralPath (Join-Path $root 'scripts\launchers') -File | Where-Object {
            $_.Extension -in '.bat', '.cmd'
        }) {
            $relative = if ($entrypoint.Name -in 'configure.cmd', 'series-x.cmd', 'series-s.cmd') {
                $entrypoint.Name
            } else { "scripts\launchers\$($entrypoint.Name)" }
            $installedEntry = Join-Path $installed $relative
            $arguments = if ($entrypoint.Name -in 'configure.cmd', '1-Select-Game-Folder.bat') {
                "-GameDir `"$work\game folder`""
            } else { '-ValidateOnly' }
            $null = & $env:ComSpec /d /c "call `"$installedEntry`" $arguments"
            Assert ($LASTEXITCODE -eq 0) "Entrypoint failed: $relative"
        }
        $null = & $env:ComSpec /d /c "call `"$installed\scripts\diagnostics\series-x-gpu-times.cmd`" -ValidateOnly"
        Assert ($LASTEXITCODE -eq 0) 'GPU timing entrypoint failed'
    } finally { Pop-Location }
    Write-Host 'PASS: release versions, automatic backups, repeated packaging, FULL/UPDATE hashes, config preservation, failures and installed entrypoints.'
} finally {
    Get-ChildItem Env:LARP_* | ForEach-Object { Remove-Item "Env:$($_.Name)" }
    foreach ($name in $savedEnvironment.Keys) { Set-Item "Env:$name" $savedEnvironment[$name] }
    $expected = Join-Path $root 'target\package-test-'
    if ($work.StartsWith($expected, [StringComparison]::OrdinalIgnoreCase) -and (Test-Path -LiteralPath $work)) {
        Remove-Item -LiteralPath $work -Recurse -Force
    }
}
