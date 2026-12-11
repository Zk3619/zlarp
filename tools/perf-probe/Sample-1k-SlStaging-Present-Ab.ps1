# A/B: Streamline staging Present overlap (LARP_PRESENT_IN_FLIGHT=1) vs serial (=0).
# Fixed config: FG2x + DLSS Performance @ 1080p. Overlap arms after ~45 serial
# Presents on a stable swap chain (compatible with unlimited).
# Gate: overlap Δms ≤ −0.5 and block_ms not worse; LOSE if crash/OOM/DEVICE_REMOVED.
#
# -SerialOnly : warm + a-serial only (IN_FLIGHT=0).
# -InFlightOnly : b-staging only (IN_FLIGHT=1).
# -Unlimited : frame_rate=unlimited (default 120).
param(
    [switch]$SerialOnly,
    [switch]$InFlightOnly,
    [switch]$Unlimited
)
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root "performance-evidence\sl-staging-present-ab-status-$stamp.txt"
New-Item -ItemType Directory -Force -Path (Split-Path $status) | Out-Null
Set-Content -LiteralPath $status -Encoding utf8 -Value ''

function Say([string]$Message) {
    $line = '{0} {1}' -f (Get-Date -Format 'HH:mm:ss'), $Message
    Add-Content -LiteralPath $status -Encoding utf8 -Value $line
    Write-Host $line
}
function Mid($a) {
    if (-not $a -or $a.Count -eq 0) { return $null }
    ($a | Sort-Object)[[int][math]::Floor(($a.Count - 1) / 2)]
}
function Strip($s) { $s -replace '\x1b\[[0-9;]*m', '' }
function Stop-Larp {
    foreach ($p in @(Get-Process -Name larp -ErrorAction SilentlyContinue)) { [void]$p.CloseMainWindow() }
    $deadline = (Get-Date).AddSeconds(25)
    while ((Get-Process -Name larp -ErrorAction SilentlyContinue) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 1 }
    Get-Process -Name larp -ErrorAction SilentlyContinue | Stop-Process -Force
    # Consecutive FG+DLSS legs can OOM on a tight restart.
    Start-Sleep -Seconds 20
}
function Set-Settings {
    $rate = if ($Unlimited) { 'unlimited' } else { '120' }
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', "frame_rate = $rate")
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', 'upscaler = dlss')
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', 'upscaler_mode = performance')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^frame_generation = .*$', 'frame_generation = 2x')
    $text = [regex]::Replace($text, '(?m)^fg_backend = .*\r?\n', '')
    if ($text -match '(?m)^record_priority = ') {
        $text = [regex]::Replace($text, '(?m)^record_priority = .*$', 'record_priority = on')
    }
    [IO.File]::WriteAllText($settings, $text)
}
function New-LegLaunch([string]$OutDir, [string]$InFlight) {
    $srcPath = 'F:\tmp\larp-present-inflight\scripts\runtime\launch.ps1'
    if (-not (Test-Path $srcPath)) { $srcPath = 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1' }
    $dst = Join-Path $OutDir 'launch-leg.ps1'
    $src = [IO.File]::ReadAllText($srcPath)
    $marker = 'Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }'
    if ($src -notlike "*$marker*") { throw 'launch.ps1 clear marker not found' }
    $inject = @"

# SlStaging-Present-Ab: PRESENT_IN_FLIGHT=$InFlight
`$env:LARP_PRESENT_IN_FLIGHT = '$InFlight'
if (-not `$Diagnostics) { `$env:LARP_LOG = 'info' }
"@
    [IO.File]::WriteAllText($dst, $src.Replace($marker, $marker + "`r`n" + $inject))
    return $dst
}
function Save-Logs([string]$OutDir, [datetime]$NotBefore) {
    $logDir = Join-Path $root 'logs'
    foreach ($f in @(Get-ChildItem $logDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue |
            Where-Object { $_.LastWriteTime -ge $NotBefore.AddSeconds(-5) })) {
        Copy-Item -LiteralPath $f.FullName -Destination (Join-Path $OutDir $f.Name) -Force
    }
}
function Test-BadLog([string]$OutDir) {
    foreach ($err in @(Get-ChildItem $OutDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue)) {
        foreach ($line in @(Get-Content -LiteralPath $err.FullName -ErrorAction SilentlyContinue | ForEach-Object { Strip $_ })) {
            if ($line -match 'DEVICE_REMOVED|ACCESS_DENIED|0x887A0005|0x887A002B|LLVM ERROR: out of memory|Memory allocation failure|PFunResizeBuffersBefore failed|ResizeBuffersBefore failed') {
                return $true
            }
        }
    }
    return $false
}
function Test-StagingEngaged([string]$OutDir) {
    foreach ($err in @(Get-ChildItem $OutDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue)) {
        foreach ($line in @(Get-Content -LiteralPath $err.FullName -ErrorAction SilentlyContinue | ForEach-Object { Strip $_ })) {
            if ($line -match 'present staging ready|Present overlap armed|sl_staging.:true') { return $true }
        }
    }
    return $false
}
function Wait-Gameplay([int]$ProcId, [int]$Minutes) {
    $streak = 0
    $blank = 0
    $entered = $false
    $menuStable = 0
    $deadline = (Get-Date).AddMinutes($Minutes)
    $id = $ProcId
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if (-not $p) {
            $p = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
            if ($p) { $id = [int]$p.Id; Say ("pid moved {0}" -f $id) }
            else {
                $blank++
                if ($blank -ge 5) { throw 'larp exited' }
                continue
            }
        }
        $blank = 0
        $title = $p.MainWindowTitle
        $draws = 0; $ms = 0.0; $fps = 0
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $fps = [int]$Matches[1]; $ms = [double]$Matches[2]; $draws = [int]$Matches[3]
        }
        Say ("waiting draws={0} title={1}" -f $draws, $title)
        if (-not $entered) {
            if ($draws -ge 1 -and $draws -le 40) { $menuStable++ } else { $menuStable = 0 }
            if ($menuStable -ge 8) {
                try { & $enter | Out-Null } catch { }
                $entered = $true
                Say 'Enter sent once'
            }
        }
        if ($draws -ge 4000) {
            $streak++
            if ($streak -ge 5) { break }
        } else { $streak = 0 }
    }
    if ($streak -lt 5) { throw 'gameplay never ready' }
    return [pscustomobject]@{ ProcId = $id }
}
function Sample-Heavy([int]$ProcId, [int]$Seconds) {
    $samples = New-Object System.Collections.Generic.List[object]
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalSeconds -lt $Seconds) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $ProcId -ErrorAction SilentlyContinue
        if (-not $p) { break }
        $title = $p.MainWindowTitle
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $fps = [int]$Matches[1]; $ms = [double]$Matches[2]; $draws = [int]$Matches[3]
            if ($draws -ge 4000) {
                $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws })
            }
            Say ("sample fps={0} ms={1} draws={2}" -f $fps, $ms, $draws)
        }
    }
    return $samples
}
function Read-PresentBlocks([string]$OutDir) {
    $blocks = New-Object System.Collections.Generic.List[double]
    $calls = New-Object System.Collections.Generic.List[double]
    $presents = New-Object System.Collections.Generic.List[double]
    foreach ($err in @(Get-ChildItem $OutDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue)) {
        foreach ($line in @(Get-Content -LiteralPath $err.FullName -ErrorAction SilentlyContinue | ForEach-Object { Strip $_ })) {
            if ($line -match 'block_ms=(?<b>[\d.]+)') { [void]$blocks.Add([double]$Matches.b) }
            if ($line -match 'call_ms=(?<c>[\d.]+)') { [void]$calls.Add([double]$Matches.c) }
            if ($line -match 'present_ms=(?<p>[\d.]+)') { [void]$presents.Add([double]$Matches.p) }
            if ($line -match 'present_ms":(?<p>[\d.]+)') { [void]$presents.Add([double]$Matches.p) }
        }
    }
    $lateBlocks = if ($blocks.Count -gt 8) { $blocks | Select-Object -Last 8 } else { $blocks }
    $lateCalls = if ($calls.Count -gt 8) { $calls | Select-Object -Last 8 } else { $calls }
    $latePresent = if ($presents.Count -gt 8) { $presents | Select-Object -Last 8 } else { $presents }
    return [pscustomobject]@{
        block_avg   = if ($lateBlocks.Count) { ($lateBlocks | Measure-Object -Average).Average } else { $null }
        call_avg    = if ($lateCalls.Count) { ($lateCalls | Measure-Object -Average).Average } else { $null }
        present_avg = if ($latePresent.Count) { ($latePresent | Measure-Object -Average).Average } else { $null }
        n           = $lateBlocks.Count
    }
}
function Run-Leg([string]$Tag, [string]$InFlight, [int]$SampleSec) {
    $out = Join-Path $root "performance-evidence\sl-staging-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-Settings
    $launch = New-LegLaunch $out $InFlight
    Say "$Tag FG=2x DLSS=perf PRESENT_IN_FLIGHT=$InFlight"
    $started = Get-Date
    Start-Process -FilePath 'powershell.exe' -WorkingDirectory $root -ArgumentList @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-STA', '-File', $launch, '-PresentTimes'
    )
    $deadline = (Get-Date).AddSeconds(120)
    $proc = $null
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 2
        $proc = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
        if ($proc) { break }
    }
    if (-not $proc) { throw "larp did not start ($Tag)" }
    $procId = [int]$proc.Id
    Say ("$Tag pid {0}" -f $procId)
    $ready = Wait-Gameplay -ProcId $procId -Minutes 8
    $procId = [int]$ready.ProcId
    Say "$Tag sampling ${SampleSec}s"
    $samples = Sample-Heavy -ProcId $procId -Seconds $SampleSec
    $heavy = @($samples | Where-Object { $_.draws -ge 8000 })
    if ($heavy.Count -lt 5) { $heavy = @($samples) }
    $ms = Mid ($heavy.ms)
    $fps = Mid ($heavy.fps)
    $draws = Mid ($heavy.draws)
    Say ("$Tag heavy n={0} median_ms={1} fps_p50={2} draws_p50={3}" -f $heavy.Count, $ms, $fps, $draws)
    Stop-Larp
    Save-Logs $out $started
    $bad = Test-BadLog $out
    if ($bad) { Say "$Tag bad log (OOM/DEVICE_REMOVED/IN_FLIGHT ignored)" }
    $staged = if ($InFlight -eq '1') { Test-StagingEngaged $out } else { $false }
    if ($InFlight -eq '1') { Say "$Tag staging_engaged=$staged" }
    $present = Read-PresentBlocks $out
    if ($null -ne $present.block_avg) {
        Say ("$Tag present late block_avg={0:n2} call_avg={1:n2} present_avg={2:n2} n={3}" -f `
            $present.block_avg, $present.call_avg, $present.present_avg, $present.n)
    }
    return [pscustomobject]@{
        Tag = $Tag; InFlight = $InFlight; Out = $out
        ms = $ms; fps = $fps; draws = $draws; n = $heavy.Count
        block_avg = $present.block_avg; call_avg = $present.call_avg; present_avg = $present.present_avg
        bad = $bad; staging_engaged = $staged
    }
}

if ($SerialOnly -and $InFlightOnly) { throw 'use only one of -SerialOnly / -InFlightOnly' }

$rateLabel = if ($Unlimited) { 'unlimited' } else { '120' }
$mode = if ($SerialOnly) { 'serial-only (IN_FLIGHT=0)' } elseif ($InFlightOnly) { 'in-flight-only (IN_FLIGHT=1)' } else { 'full A/B' }
Say "sl-staging Present A/B start ($mode; frame_rate=$rateLabel FG2x DLSS perf)"

$warm = $null
$a = $null
$b = $null
if (-not $InFlightOnly) {
    $warm = Run-Leg -Tag 'warm' -InFlight '0' -SampleSec 12
    $a = Run-Leg -Tag 'a-serial' -InFlight '0' -SampleSec 40
}
if (-not $SerialOnly) {
    $b = Run-Leg -Tag 'b-staging' -InFlight '1' -SampleSec 40
}

if ($a -and $b) {
    $dms = $null
    if ($null -ne $a.ms -and $null -ne $b.ms) { $dms = [double]$b.ms - [double]$a.ms }
    $dblock = $null
    if ($null -ne $a.block_avg -and $null -ne $b.block_avg) { $dblock = [double]$b.block_avg - [double]$a.block_avg }
    $dpresent = $null
    if ($null -ne $a.present_avg -and $null -ne $b.present_avg) { $dpresent = [double]$b.present_avg - [double]$a.present_avg }

    $verdict = 'INCONCLUSIVE'
    $decision = 'KEEP_DEFAULT_0'
    if ($a.bad -or $b.bad -or -not $b.staging_engaged) {
        $verdict = 'LOSE_UNSAFE'
        $decision = 'DROP'
    } elseif ($null -ne $dms -and $dms -le -0.5 -and ($null -eq $dblock -or $dblock -le 0.5)) {
        $verdict = 'WIN'
        $decision = 'KEEP_OPT_IN_1'
    } elseif ($null -ne $dms -and $dms -ge 0.5) {
        $verdict = 'LOSE'
        $decision = 'DROP'
    } elseif ($null -ne $dms) {
        $verdict = 'FLAT'
        $decision = 'DROP'
    }

    Say ("SUMMARY warm_ms={0} A_serial_ms={1} block={2:n2} present={3:n2} B_staging_ms={4} block={5:n2} present={6:n2}" -f `
        $warm.ms, $a.ms, $a.block_avg, $a.present_avg, $b.ms, $b.block_avg, $b.present_avg)
    Say ("SUMMARY dms={0:n2} dblock={1:n2} dpresent={2:n2} staging_engaged={3} verdict={4} decision={5}" -f `
        $dms, $dblock, $dpresent, $b.staging_engaged, $verdict, $decision)
} elseif ($a) {
    Say ("SUMMARY serial-only warm_ms={0} A_serial_ms={1} block={2:n2} present={3:n2} fps={4} draws={5}" -f `
        $warm.ms, $a.ms, $a.block_avg, $a.present_avg, $a.fps, $a.draws)
} elseif ($b) {
    Say ("SUMMARY in-flight-only B_staging_ms={0} block={1:n2} present={2:n2} staging_engaged={3} bad={4} fps={5}" -f `
        $b.ms, $b.block_avg, $b.present_avg, $b.staging_engaged, $b.bad, $b.fps)
}
Say 'sl-staging Present A/B done'
Write-Host "status=$status"
