[CmdletBinding()]
param(
    [string]$RuntimeRoot = 'F:\GTA.6.Recomp-InsaneRamZes\larp',
    [string]$BuiltExe = '',
    [ValidateRange(15, 120)][int]$FgSampleSeconds = 30,
    [ValidateRange(10, 60)][int]$NativeSampleSeconds = 20
)

# Controlled 1k-scene comparison for the deployed binary and the just-built binary.
# Collects the same window-title frame-time and Streamline PresentTimes evidence as
# the earlier perf-probe scripts. It preserves the complete settings file in finally.
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($BuiltExe)) {
    $BuiltExe = Join-Path $PSScriptRoot '..\..\target\release\larp.exe'
}
$RuntimeRoot = [IO.Path]::GetFullPath($RuntimeRoot)
$BuiltExe = [IO.Path]::GetFullPath($BuiltExe)
$settings = Join-Path $RuntimeRoot 'data\7952987A\settings.ini'
$runtimeExe = Join-Path $RuntimeRoot 'bin\larp.exe'
$runtimeExeName = [IO.Path]::GetFileName($runtimeExe)
$launchSource = Join-Path $RuntimeRoot 'scripts\runtime\launch.ps1'
$enterScript = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
foreach ($path in @($settings, $runtimeExe, $launchSource, $enterScript, $BuiltExe)) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Required file missing: $path" }
}

$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$evidence = Join-Path $RuntimeRoot "performance-evidence\fg2x-regression-ab-$stamp"
New-Item -ItemType Directory -Path $evidence | Out-Null
$originalSettings = [IO.File]::ReadAllBytes($settings)
$originalExeHash = (Get-FileHash -LiteralPath $runtimeExe -Algorithm SHA256).Hash
$builtExeHash = (Get-FileHash -LiteralPath $BuiltExe -Algorithm SHA256).Hash
$originalExeCopy = Join-Path $evidence 'runtime-before-deploy.exe'
    Copy-Item -LiteralPath $runtimeExe -Destination $originalExeCopy
Copy-Item -LiteralPath $settings -Destination (Join-Path $evidence 'settings-original.ini')
if ((Get-FileHash -LiteralPath $originalExeCopy -Algorithm SHA256).Hash -ne $originalExeHash) {
    throw 'Could not verify the preserved runtime executable.'
}

$statusPath = Join-Path $evidence 'status.txt'
$results = New-Object System.Collections.Generic.List[object]
function Say([string]$Message) {
    $line = '{0} {1}' -f (Get-Date -Format 'HH:mm:ss'), $Message
    Add-Content -LiteralPath $statusPath -Encoding UTF8 -Value $line
    Write-Host $line
}
function Median($Values) {
    $a = @($Values | Sort-Object)
    if ($a.Count -eq 0) { return $null }
    return [double]$a[[int][math]::Floor(($a.Count - 1) / 2)]
}
function Get-GameProcesses {
    @(Get-CimInstance Win32_Process -Filter "Name='$runtimeExeName'" -ErrorAction SilentlyContinue |
        Where-Object { $_.ExecutablePath -and [IO.Path]::GetFullPath($_.ExecutablePath) -ieq $runtimeExe })
}
function Stop-Game {
    $found = @(Get-GameProcesses)
    foreach ($item in $found) {
        $p = Get-Process -Id $item.ProcessId -ErrorAction SilentlyContinue
        if ($p) { [void]$p.CloseMainWindow() }
    }
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-GameProcesses).Count -gt 0 -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
    foreach ($item in @(Get-GameProcesses)) {
        Stop-Process -Id $item.ProcessId -Force -ErrorAction SilentlyContinue
    }
    $deadline = (Get-Date).AddSeconds(10)
    while ((Get-GameProcesses).Count -gt 0 -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    if ((Get-GameProcesses).Count -gt 0) { throw 'Target game process did not exit; refusing to replace files or settings.' }
}
function Set-Settings([string]$Fg) {
    $text = [IO.File]::ReadAllText($settings)
    $values = @{
        resolution = '1920x1080'
        frame_rate = 'unlimited'
        # Streamline DLSS FG requires Reflex frame markers. Keep it off for the
        # native control, and enable it for every FG leg so the comparison
        # measures an operational FG path.
        reflex = if ($Fg -eq 'off') { 'off' } else { 'on' }
        upscaler = 'off'
        upscaler_mode = 'native'
        scaling_mode = '1/1'
        frame_generation = $Fg
        fg_backend = 'streamline'
    }
    foreach ($key in $values.Keys) {
        $pattern = "(?m)^$([regex]::Escape($key))\s*=.*$"
        if ($text -match $pattern) {
            $text = [regex]::Replace($text, $pattern, "$key = $($values[$key])")
        } elseif ($key -eq 'fg_backend') {
            $text = $text.TrimEnd() + "`r`n$key = $($values[$key])`r`n"
        } else { throw "Expected setting not found: $key" }
    }
    if ($text -match '(?m)^record_priority\s*=') {
        $text = [regex]::Replace($text, '(?m)^record_priority\s*=.*$', 'record_priority = on')
    }
    [IO.File]::WriteAllText($settings, $text)
}
function New-LegLauncher([string]$OutDir, [string]$Buffers, [string]$InFlight) {
    $src = [IO.File]::ReadAllText($launchSource)
    $marker = 'Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }'
    if (-not $src.Contains($marker)) { throw 'Runtime launch environment-clear marker changed; refusing an uncontrolled launch.' }
    $rootMarker = '$here = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot ''..\..''))'
    if (-not $src.Contains($rootMarker)) { throw 'Runtime root calculation changed; refusing an uncontrolled launch.' }
    $src = $src.Replace($rootMarker, "`$here = '$RuntimeRoot'")
    $inject = "`r`n# Controlled perf-probe; applied after launch.ps1 clears inherited LARP_*.`r`n"
    if ($Buffers -ne 'default') { $inject += "`$env:LARP_SL_BUFFERS = '$Buffers'`r`n" }
    $inject += "`$env:LARP_PRESENT_IN_FLIGHT = '$InFlight'`r`n"
    $inject += "if (-not `$Diagnostics) { `$env:LARP_LOG = 'info' }`r`n"
    $path = Join-Path $OutDir 'launch-leg.ps1'
    [IO.File]::WriteAllText($path, $src.Replace($marker, $marker + $inject))
    return $path
}
function Get-WindowSample($Process) {
    $title = $Process.MainWindowTitle
    if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
        return [pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = [int]$Matches[3] }
    }
    return [pscustomobject]@{ fps = 0; ms = 0.0; draws = 0 }
}
function Capture-Logs([string]$OutDir, [datetime]$Started) {
    $logDir = Join-Path $RuntimeRoot 'logs'
    foreach ($file in @(Get-ChildItem -LiteralPath $logDir -File -Filter 'release-*.log*' -ErrorAction SilentlyContinue |
                Where-Object { $_.LastWriteTime -ge $Started.AddSeconds(-2) })) {
        Copy-Item -LiteralPath $file.FullName -Destination (Join-Path $OutDir $file.Name) -Force
    }
    foreach ($name in @('play.log', 'play.log.err', 'play.log.settings.txt')) {
        $path = Join-Path $logDir $name
        if (Test-Path -LiteralPath $path -PathType Leaf) { Copy-Item $path (Join-Path $OutDir $name) -Force }
    }
}
function Read-Present([string]$OutDir) {
    $present = New-Object System.Collections.Generic.List[double]
    $block = New-Object System.Collections.Generic.List[double]
    foreach ($file in @(Get-ChildItem -LiteralPath $OutDir -File -Filter 'release-*.log*' -ErrorAction SilentlyContinue)) {
        foreach ($line in [IO.File]::ReadLines($file.FullName)) {
            $clean = $line -replace '\x1b\[[0-9;]*m', ''
            if ($clean -match 'present_ms=([\d.]+)') { [void]$present.Add([double]$Matches[1]) }
            if ($clean -match 'block_ms=([\d.]+)') { [void]$block.Add([double]$Matches[1]) }
        }
    }
    $p = @($present | Select-Object -Last 40)
    $b = @($block | Select-Object -Last 8)
    return [pscustomobject]@{
        present_p50 = Median $p
        present_avg = if ($p.Count) { [double](($p | Measure-Object -Average).Average) } else { $null }
        block_avg = if ($b.Count) { [double](($b | Measure-Object -Average).Average) } else { $null }
        present_n = $p.Count
    }
}
function Run-Leg([string]$Tag, [string]$Binary, [string]$Fg, [string]$Buffers, [string]$InFlight, [int]$Seconds) {
    $out = Join-Path $evidence $Tag
    New-Item -ItemType Directory -Path $out | Out-Null
    Stop-Game
    Set-Settings $Fg
    $launcher = New-LegLauncher $out $Buffers $InFlight
    Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini')
    $binaryHash = (Get-FileHash -LiteralPath $runtimeExe -Algorithm SHA256).Hash
    if ($binaryHash -ne $Binary) { throw "Binary changed unexpectedly before $Tag." }
    Say "$Tag start FG=$Fg buffers=$Buffers present_in_flight=$InFlight exe_path=$runtimeExe exe_sha256=$binaryHash"
    $started = Get-Date
    $args = "-NoProfile -ExecutionPolicy Bypass -STA -File `"$launcher`" -PresentTimes"
    $launcherOut = Join-Path $out 'launcher.stdout.txt'
    $launcherErr = Join-Path $out 'launcher.stderr.txt'
    try {
    $launcher = Start-Process -FilePath 'powershell.exe' -WorkingDirectory $RuntimeRoot -ArgumentList $args `
        -RedirectStandardOutput $launcherOut -RedirectStandardError $launcherErr -PassThru
    $deadline = (Get-Date).AddSeconds(120)
    $game = $null
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 2
        $game = Get-GameProcesses | Select-Object -First 1
        if ($game) { break }
    }
    if (-not $game) {
        $launcher.Refresh()
        $detail = if ($launcher.HasExited) { " launcher_exit=$($launcher.ExitCode)" } else { ' launcher_still_running=true' }
        if (Test-Path -LiteralPath $launcherErr) {
            $detail += ' stderr=' + ((Get-Content -LiteralPath $launcherErr -Tail 12) -join ' | ')
        }
        throw "$Tag did not start the target executable.$detail"
    }
    $gamePid = [int]$game.ProcessId
    Say "$Tag pid=$gamePid; waiting for 1k gameplay"
    $readyDeadline = (Get-Date).AddMinutes(12)
    $gameplayStreak = 0; $menuStreak = 0; $entered = $false; $missing = 0
    while ((Get-Date) -lt $readyDeadline) {
        Start-Sleep -Seconds 1
        $proc = Get-Process -Id $gamePid -ErrorAction SilentlyContinue
        if (-not $proc) {
            $found = Get-GameProcesses | Select-Object -First 1
            if ($found) { $gamePid = [int]$found.ProcessId; $proc = Get-Process -Id $gamePid; Say "$Tag pid changed=$gamePid" }
            else { $missing++; if ($missing -ge 5) { throw "$Tag game exited during load" }; continue }
        }
        $missing = 0
        $sample = Get-WindowSample $proc
        if (-not $entered) {
            if ($sample.draws -ge 1 -and $sample.draws -le 40) { $menuStreak++ } else { $menuStreak = 0 }
            if ($menuStreak -ge 8) {
                & $enterScript | Out-Null
                $entered = $true
                Say "$Tag sent Enter once"
            }
        }
        if ($sample.draws -ge 4000) { $gameplayStreak++ } else { $gameplayStreak = 0 }
        if ($gameplayStreak -ge 5) { break }
    }
    if ($gameplayStreak -lt 5) { throw "$Tag never reached stable gameplay (draws/frame >= 4000)." }
    Say "$Tag sampling=${Seconds}s"
    $samples = New-Object System.Collections.Generic.List[object]
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt $Seconds) {
        Start-Sleep -Seconds 1
        $proc = Get-Process -Id $gamePid -ErrorAction SilentlyContinue
        if (-not $proc) { break }
        $sample = Get-WindowSample $proc
        if ($sample.draws -ge 4000) {
            $samples.Add([pscustomobject]@{ elapsed_s = [math]::Round($timer.Elapsed.TotalSeconds, 1); fps = $sample.fps; ms = $sample.ms; draws = $sample.draws })
        }
    }
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation -Encoding UTF8
    } finally {
        try { Stop-Game } catch { Say "$Tag cleanup: $($_.Exception.Message)" }
        Capture-Logs $out $started
    }
    $heavy = @($samples | Where-Object { $_.draws -ge 8000 })
    if ($heavy.Count -lt 5) { $heavy = @($samples | Where-Object { $_.draws -ge 4000 }) }
    if ($heavy.Count -lt 5) { throw "$Tag produced fewer than five usable frame samples." }
    $present = Read-Present $out
    $result = [pscustomobject]@{
        tag = $Tag; exe_sha256 = $binaryHash; fg = $Fg; buffers = $Buffers; present_in_flight = $InFlight
        frame_samples = $heavy.Count; fps_p50 = Median $heavy.fps; ms_p50 = Median $heavy.ms
        draws_p50 = Median $heavy.draws; present_ms_p50 = $present.present_p50
        present_ms_avg = $present.present_avg; present_block_ms_avg = $present.block_avg
        present_samples = $present.present_n; output = $out
    }
    $results.Add($result)
    $result | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $out 'result.json') -Encoding UTF8
    Say ("$Tag result fps_p50={0} ms_p50={1} draws_p50={2} Present_p50={3} Present_avg={4} n={5}" -f `
        $result.fps_p50, $result.ms_p50, $result.draws_p50, $result.present_ms_p50, $result.present_ms_avg, $result.frame_samples)
    return $result
}

try {
    Set-Content -LiteralPath $statusPath -Encoding UTF8 -Value "runtime=$RuntimeRoot`nlauncher=series-x.cmd`nselected_exe=$runtimeExe`nselected_process_name=$runtimeExeName`nbuilt_exe=$BuiltExe`nselected_before_sha256=$originalExeHash`nbuilt_sha256=$builtExeHash"
    if ((Get-GameProcesses).Count -gt 0) { throw 'The selected game directory is already running; close it before this controlled run.' }
    if ($originalExeHash -eq $builtExeHash) {
        Say "series-x selected executable already matches this build; running buffer-depth ABBA on $runtimeExe"
        Say "series-x selected executable already matches this build; running present-in-flight ABBA on $runtimeExe"
        $null = Run-Leg 'native-before' $builtExeHash 'off' 'default' '0' $NativeSampleSeconds
        $null = Run-Leg 'fg-serial-a' $builtExeHash '2x' 'default' '0' $FgSampleSeconds
        $null = Run-Leg 'fg-overlap-a' $builtExeHash '2x' 'default' '1' $FgSampleSeconds
        $null = Run-Leg 'fg-overlap-b' $builtExeHash '2x' 'default' '1' $FgSampleSeconds
        $null = Run-Leg 'fg-serial-b' $builtExeHash '2x' 'default' '0' $FgSampleSeconds
        $null = Run-Leg 'native-after' $builtExeHash 'off' 'default' '0' $NativeSampleSeconds
    } else {
        # Old deployment reference. LARP_SL_BUFFERS=6 makes the legacy-depth
        # comparison explicit even if the old binary's compiled default differs.
        $null = Run-Leg 'old-native' $originalExeHash 'off' 'default' '0' $NativeSampleSeconds
        $null = Run-Leg 'old-fg-6' $originalExeHash '2x' '6' '0' $FgSampleSeconds

        # Deploy only after the old-version reference legs have been captured.
        Stop-Game
        $tempExe = Join-Path (Split-Path $runtimeExe) "$runtimeExeName.deploy-$stamp"
        Copy-Item -LiteralPath $BuiltExe -Destination $tempExe
        if ((Get-FileHash -LiteralPath $tempExe -Algorithm SHA256).Hash -ne $builtExeHash) { throw 'Staged executable hash mismatch.' }
        $deployTemp = Join-Path (Split-Path $runtimeExe) "$runtimeExeName.new-$stamp"
        Move-Item -LiteralPath $tempExe -Destination $deployTemp
        # Replace the existing executable on the same volume. Move-Item -Force
        # can fail on Windows when the destination already exists.
        $replaceBackup = Join-Path (Split-Path $runtimeExe) "$runtimeExeName.replace-backup-$stamp"
        [IO.File]::Replace($deployTemp, $runtimeExe, $replaceBackup)
        if ((Get-FileHash -LiteralPath $replaceBackup -Algorithm SHA256).Hash -ne $originalExeHash) {
            throw 'Atomic replacement backup does not match the original runtime executable.'
        }
        Remove-Item -LiteralPath $replaceBackup
        if ((Get-FileHash -LiteralPath $runtimeExe -Algorithm SHA256).Hash -ne $builtExeHash) { throw 'Deployed executable hash mismatch.' }
        Say "deployed current source build to series-x target exe_path=$runtimeExe sha256=$builtExeHash"

        # ABBA-style alternation limits warm-up/time drift. Explicit 6-buffer runs
        # separate the queue-depth effect from all other rebuilt-code effects.
        $null = Run-Leg 'new-fg-default-a' $builtExeHash '2x' 'default' '1' $FgSampleSeconds
        $null = Run-Leg 'new-fg-6' $builtExeHash '2x' '6' '1' $FgSampleSeconds
        $null = Run-Leg 'new-fg-default-b' $builtExeHash '2x' 'default' '1' $FgSampleSeconds
        $null = Run-Leg 'new-native' $builtExeHash 'off' 'default' '0' $NativeSampleSeconds
    }

    $results | Export-Csv -LiteralPath (Join-Path $evidence 'summary.csv') -NoTypeInformation -Encoding UTF8
    $results | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $evidence 'summary.json') -Encoding UTF8
    Say 'all comparison legs completed'
} finally {
    try { Stop-Game } catch { Say "cleanup: $($_.Exception.Message)" }
    [IO.File]::WriteAllBytes($settings, $originalSettings)
    $restoredHash = (Get-FileHash -LiteralPath $settings -Algorithm SHA256).Hash
    $originalSettingsHash = (Get-FileHash -LiteralPath (Join-Path $evidence 'settings-original.ini') -Algorithm SHA256).Hash
    if ($restoredHash -ne $originalSettingsHash) { throw 'settings.ini bytes did not restore exactly.' }
    Set-Content -LiteralPath (Join-Path $evidence 'settings-restore.sha256.txt') -Encoding ASCII -Value $restoredHash
    Say "settings.ini restored byte-for-byte sha256=$restoredHash"
}
Write-Host "evidence=$evidence"
