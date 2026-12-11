# A/B: LARP_PRESENT_IN_FLIGHT=0 (serial Present wait) vs unset/1 (Darner overlap).
# Careful FG 2x + PresentTimes; optional ordinary FG-off legs for native check.
# Gate: FG2x title Δms ≤ −0.5 and PresentTimes block_ms same direction.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root "performance-evidence\present-inflight-ab-status-$stamp.txt"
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
function Stop-Larp {
    foreach ($p in @(Get-Process -Name larp -ErrorAction SilentlyContinue)) { [void]$p.CloseMainWindow() }
    $deadline = (Get-Date).AddSeconds(25)
    while ((Get-Process -Name larp -ErrorAction SilentlyContinue) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 1 }
    Get-Process -Name larp -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 3
}
function Set-Settings([string]$Fg) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', 'upscaler = off')
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', 'upscaler_mode = native')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^frame_generation = .*$', "frame_generation = $Fg")
    $text = [regex]::Replace($text, '(?m)^fg_backend = .*\r?\n', '')
    if ($text -match '(?m)^record_priority = ') {
        $text = [regex]::Replace($text, '(?m)^record_priority = .*$', 'record_priority = on')
    }
    [IO.File]::WriteAllText($settings, $text)
}
function New-LegLaunch([string]$OutDir, [string]$InFlight) {
    $srcPath = 'F:\\tmp\\larp-present-inflight\\scripts\\runtime\\launch.ps1'
    $dst = Join-Path $OutDir 'launch-leg.ps1'
    $src = [IO.File]::ReadAllText($srcPath)
    $marker = 'Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }'
    if ($src -notlike "*$marker*") { throw 'launch.ps1 clear marker not found' }
    if ($InFlight -eq '1' -or [string]::IsNullOrEmpty($InFlight)) {
        $inject = @"

# PresentInFlight-Ab: default overlap (unset / 1)
Remove-Item Env:LARP_PRESENT_IN_FLIGHT -ErrorAction SilentlyContinue
`$env:LARP_PRESENT_IN_FLIGHT = '1'
if (-not `$Diagnostics) { `$env:LARP_LOG = 'info' }
"@
    } else {
        $inject = @"

# PresentInFlight-Ab: serial baseline
`$env:LARP_PRESENT_IN_FLIGHT = '0'
if (-not `$Diagnostics) { `$env:LARP_LOG = 'info' }
"@
    }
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
function Wait-Gameplay([int]$ProcId, [int]$Minutes, [switch]$EnterOnce) {
    $samples = New-Object System.Collections.Generic.List[object]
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
                Say ("missing process blank={0}" -f $blank)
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
        if ($EnterOnce -and -not $entered) {
            if ($draws -ge 1 -and $draws -le 40) { $menuStable++ } else { $menuStable = 0 }
            if ($menuStable -ge 8) {
                try { & $enter | Out-Null } catch { }
                $entered = $true
                Say 'Enter sent once'
            }
        }
        if ($draws -ge 4000) {
            $streak++
            $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws })
        } else { $streak = 0 }
        if ($streak -ge 5) { break }
    }
    if ($streak -lt 5) { throw 'gameplay never ready' }
    return [pscustomobject]@{ ProcId = $id; WarmSamples = $samples }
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
    function Strip($s) { $s -replace '\x1b\[[0-9;]*m', '' }
    foreach ($err in @(Get-ChildItem $OutDir -Filter 'release-*.log.err' -File -ErrorAction SilentlyContinue)) {
        foreach ($line in @(Get-Content -LiteralPath $err.FullName | ForEach-Object { Strip $_ })) {
            if ($line -match 'present handoff:.*block_ms=(?<b>[\d.]+).*call_ms=(?<c>[\d.]+)') {
                # present_times line order varies; also try reverse
            }
            if ($line -match 'block_ms=(?<b>[\d.]+)') { [void]$blocks.Add([double]$Matches.b) }
            if ($line -match 'call_ms=(?<c>[\d.]+)') { [void]$calls.Add([double]$Matches.c) }
        }
    }
    # Prefer late samples
    $lateBlocks = if ($blocks.Count -gt 8) { $blocks | Select-Object -Last 8 } else { $blocks }
    $lateCalls = if ($calls.Count -gt 8) { $calls | Select-Object -Last 8 } else { $calls }
    return [pscustomobject]@{
        block_avg = if ($lateBlocks.Count) { ($lateBlocks | Measure-Object -Average).Average } else { $null }
        call_avg  = if ($lateCalls.Count) { ($lateCalls | Measure-Object -Average).Average } else { $null }
        n         = $lateBlocks.Count
    }
}
function Run-Leg([string]$Tag, [string]$Fg, [string]$InFlight, [int]$SampleSec) {
    $out = Join-Path $root "performance-evidence\present-inflight-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-Settings $Fg
    $launch = New-LegLaunch $out $InFlight
    Say "$Tag FG=$Fg PRESENT_IN_FLIGHT=$InFlight"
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
    $ready = Wait-Gameplay -ProcId $procId -Minutes 8 -EnterOnce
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
    $present = Read-PresentBlocks $out
    if ($null -ne $present.block_avg) {
        Say ("$Tag present late block_avg={0:n2} call_avg={1:n2} n={2}" -f $present.block_avg, $present.call_avg, $present.n)
    }
    return [pscustomobject]@{
        Tag = $Tag; Fg = $Fg; InFlight = $InFlight; Out = $out
        ms = $ms; fps = $fps; draws = $draws; n = $heavy.Count
        block_avg = $present.block_avg; call_avg = $present.call_avg
    }
}

Say "present-inflight A/B start"
# Warm caches FG off
$warm = Run-Leg -Tag 'warm-fgoff' -Fg 'off' -InFlight '0' -SampleSec 15
# A: serial, B: overlap — FG2x is the H1 target
$a = Run-Leg -Tag 'a-serial-fg2x' -Fg '2x' -InFlight '0' -SampleSec 40
$b = Run-Leg -Tag 'b-overlap-fg2x' -Fg '2x' -InFlight '1' -SampleSec 40
# Native fgoff legs skipped this run (time / disk); FG2x is the H1 target.

$fgDelta = $null
if ($null -ne $a.ms -and $null -ne $b.ms) { $fgDelta = [double]$b.ms - [double]$a.ms }
$blockDelta = $null
if ($null -ne $a.block_avg -and $null -ne $b.block_avg) { $blockDelta = [double]$b.block_avg - [double]$a.block_avg }

$verdict = 'INCONCLUSIVE'
if ($null -ne $fgDelta -and $fgDelta -le -0.5) {
    if ($null -eq $blockDelta -or $blockDelta -lt 0) { $verdict = 'WIN' } else { $verdict = 'WIN_MS_BLOCK_UP' }
} elseif ($null -ne $fgDelta -and $fgDelta -ge 0.5) {
    $verdict = 'LOSE'
} elseif ($null -ne $fgDelta) {
    $verdict = 'FLAT'
}

Say ("SUMMARY warm_ms={0} A_serial_fg2x_ms={1} block={2:n2} B_overlap_fg2x_ms={3} block={4:n2} dms={5:n2} dblock={6:n2} verdict={7}" -f `
    $warm.ms, $a.ms, $a.block_avg, $b.ms, $b.block_avg, $fgDelta, $blockDelta, $verdict)
Say "present-inflight A/B done"
Write-Host "status=$status"
