# A/B: FG2x + upscaler off vs FG2x + DLSS Performance.
# Measures title ms/fps and Streamline present_ms (Present ceiling).
# Gate: DLSS leg Δms ≤ −1.0 OR present_ms Δ ≤ −3.0 (same direction preferred).
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
if (-not (Test-Path $enter)) {
    $enter = 'E:\Sources\gta6\larp\zlarp\tools\perf-probe\Send-LarpEnter.ps1'
}
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root "performance-evidence\fg2x-dlss-present-ab-status-$stamp.txt"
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
    Start-Sleep -Seconds 3
}
function Set-Settings([string]$Fg, [string]$Upscaler, [string]$Mode) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', "upscaler = $Upscaler")
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', "upscaler_mode = $Mode")
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^frame_generation = .*$', "frame_generation = $Fg")
    $text = [regex]::Replace($text, '(?m)^fg_backend = .*\r?\n', '')
    if ($text -match '(?m)^record_priority = ') {
        $text = [regex]::Replace($text, '(?m)^record_priority = .*$', 'record_priority = on')
    }
    [IO.File]::WriteAllText($settings, $text)
}
function New-LegLaunch([string]$OutDir) {
    $srcPath = 'F:\tmp\larp-present-inflight\scripts\runtime\launch.ps1'
    if (-not (Test-Path $srcPath)) { $srcPath = 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1' }
    $dst = Join-Path $OutDir 'launch-leg.ps1'
    $src = [IO.File]::ReadAllText($srcPath)
    $marker = 'Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }'
    if ($src -notlike "*$marker*") { throw 'launch.ps1 clear marker not found' }
    $inject = @"

# Fg2x-Dlss-Present-Ab: serial Present (stable); measure upscaler vs Present ceiling
`$env:LARP_PRESENT_IN_FLIGHT = '0'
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
        if ($draws -ge 4000) { $streak++ } else { $streak = 0 }
        if ($streak -ge 5) { break }
    }
    if ($streak -lt 5) { throw 'gameplay never ready' }
    return $id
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
function Read-PresentMs([string]$OutDir) {
    $pms = New-Object System.Collections.Generic.List[double]
    $blocks = New-Object System.Collections.Generic.List[double]
    foreach ($f in @(Get-ChildItem $OutDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue)) {
        foreach ($line in @(Get-Content -LiteralPath $f.FullName | ForEach-Object { Strip $_ })) {
            if ($line -match 'present_ms=(?<p>[\d.]+)') { [void]$pms.Add([double]$Matches.p) }
            if ($line -match 'block_ms=(?<b>[\d.]+)') { [void]$blocks.Add([double]$Matches.b) }
            if ($line -match 'mvec_depth') { } # presence ok
        }
    }
    $lateP = if ($pms.Count -gt 20) { $pms | Select-Object -Last 40 } else { $pms }
    $lateB = if ($blocks.Count -gt 8) { $blocks | Select-Object -Last 8 } else { $blocks }
    return [pscustomobject]@{
        present_p50 = Mid $lateP
        present_avg = if ($lateP.Count) { ($lateP | Measure-Object -Average).Average } else { $null }
        block_avg   = if ($lateB.Count) { ($lateB | Measure-Object -Average).Average } else { $null }
        n           = $lateP.Count
    }
}
function Run-Leg([string]$Tag, [string]$Fg, [string]$Upscaler, [string]$Mode, [int]$SampleSec) {
    $out = Join-Path $root "performance-evidence\fg2x-dlss-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-Settings $Fg $Upscaler $Mode
    $launch = New-LegLaunch $out
    Say "$Tag FG=$Fg upscaler=$Upscaler mode=$Mode"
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
    $procId = Wait-Gameplay -ProcId $procId -Minutes 8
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
    $present = Read-PresentMs $out
    if ($null -ne $present.present_avg) {
        Say ("$Tag present_ms p50={0:n2} avg={1:n2} block_avg={2:n2} n={3}" -f $present.present_p50, $present.present_avg, $present.block_avg, $present.n)
    }
    return [pscustomobject]@{
        Tag = $Tag; ms = $ms; fps = $fps; draws = $draws; n = $heavy.Count
        present_p50 = $present.present_p50; present_avg = $present.present_avg; block_avg = $present.block_avg
        Out = $out
    }
}

Say 'fg2x-dlss present A/B start'
$a = Run-Leg -Tag 'a-fgoff-upoff' -Fg 'off' -Upscaler 'off' -Mode 'native' -SampleSec 15
$b = Run-Leg -Tag 'b-fg2x-upoff' -Fg '2x' -Upscaler 'off' -Mode 'native' -SampleSec 35
$c = Run-Leg -Tag 'c-fg2x-dlssperf' -Fg '2x' -Upscaler 'dlss' -Mode 'performance' -SampleSec 35

$dms = $null
if ($null -ne $b.ms -and $null -ne $c.ms) { $dms = [double]$c.ms - [double]$b.ms }
$dpresent = $null
if ($null -ne $b.present_avg -and $null -ne $c.present_avg) { $dpresent = [double]$c.present_avg - [double]$b.present_avg }

$verdict = 'INCONCLUSIVE'
if (($null -ne $dms -and $dms -le -1.0) -or ($null -ne $dpresent -and $dpresent -le -3.0)) {
    if (($null -eq $dms -or $dms -lt 0) -and ($null -eq $dpresent -or $dpresent -lt 0)) { $verdict = 'WIN' }
    else { $verdict = 'MIXED' }
} elseif (($null -ne $dms -and $dms -ge 1.0) -or ($null -ne $dpresent -and $dpresent -ge 3.0)) {
    $verdict = 'LOSE'
} elseif ($null -ne $dms -or $null -ne $dpresent) {
    $verdict = 'FLAT'
}

Say ("SUMMARY warm_ms={0} B_fg2x_upoff_ms={1} present={2:n2} C_fg2x_dlss_ms={3} present={4:n2} dms={5:n2} dpresent={6:n2} verdict={7}" -f `
    $a.ms, $b.ms, $b.present_avg, $c.ms, $c.present_avg, $dms, $dpresent, $verdict)
Say 'fg2x-dlss present A/B done'
Write-Host "status=$status"
