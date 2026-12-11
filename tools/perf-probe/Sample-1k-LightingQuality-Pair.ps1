# 1K ordinary A/B under uncap: lighting/volumetrics default vs medium.
# Goal: see if title quality knobs move heavy-scene wall-clock (≥2 ms / ms/1k).
# Fixed: 1920x1080, frame_rate=unlimited, reflex=off, experimentals off.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\lightingq-pair-status.txt'
New-Item -ItemType Directory -Force -Path (Split-Path $status) | Out-Null
Set-Content -LiteralPath $status -Encoding utf8 -Value ''

function Say([string]$Message) {
    $line = '{0} {1}' -f (Get-Date -Format 'HH:mm:ss'), $Message
    Add-Content -LiteralPath $status -Encoding utf8 -Value $line
    Write-Host $line
}
function Stop-Larp {
    foreach ($p in @(Get-Process -Name larp -ErrorAction SilentlyContinue)) { [void]$p.CloseMainWindow() }
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-Process -Name larp -ErrorAction SilentlyContinue) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 1 }
    Get-Process -Name larp -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 2
}
function Save-ReleaseLogs([string]$OutDir, [datetime]$NotBefore) {
    $logDir = Join-Path $root 'logs'
    foreach ($f in @(Get-ChildItem $logDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue |
            Where-Object { $_.LastWriteTime -ge $NotBefore.AddSeconds(-5) })) {
        Copy-Item -LiteralPath $f.FullName -Destination (Join-Path $OutDir $f.Name) -Force
    }
    foreach ($name in @('play.log', 'play.log.err', 'play.log.settings.txt')) {
        $p = Join-Path $logDir $name
        if ((Test-Path -LiteralPath $p) -and ((Get-Item -LiteralPath $p).LastWriteTime -ge $NotBefore.AddSeconds(-5))) {
            Copy-Item -LiteralPath $p -Destination (Join-Path $OutDir $name) -Force
        }
    }
}
function Set-QualityLeg([string]$Lighting, [string]$Volumetrics) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^lighting_quality = .*$', "lighting_quality = $Lighting")
    $text = [regex]::Replace($text, '(?m)^volumetrics_quality = .*$', "volumetrics_quality = $Volumetrics")
    foreach ($k in @('steady_uav','cbv_reuse','feed_spin','prepare_io','stable_desc','exact_prior_carry','table_snapshot_reuse','copy_memo')) {
        $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = off")
    }
    [IO.File]::WriteAllText($settings, $text)
}
function Mid($a) {
    ($a | Sort-Object)[[int][math]::Floor(($a.Count - 1) / 2)]
}
function Run-Leg([string]$Tag, [string]$Lighting, [string]$Volumetrics) {
    $out = Join-Path $root "performance-evidence\lightingq-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-QualityLeg $Lighting $Volumetrics
    Say "$Tag settings lighting=$Lighting volumetrics=$Volumetrics unlimited reflex=off"
    $started = Get-Date
    Start-Process -FilePath (Join-Path $root 'series-x.cmd') -WorkingDirectory $root -ArgumentList '-PresentTimes'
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

    $readyDeadline = (Get-Date).AddMinutes(8)
    $streak = 0
    $samples = New-Object System.Collections.Generic.List[object]
    while ((Get-Date) -lt $readyDeadline) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if (-not $p) { throw "larp exited ($Tag)" }
        $title = $p.MainWindowTitle
        $draws = 0; $ms = 0.0; $fps = 0
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $fps = [int]$Matches[1]; $ms = [double]$Matches[2]; $draws = [int]$Matches[3]
        }
        Say ("$Tag waiting draws={0} title={1}" -f $draws, $title)
        if ($draws -ge 4000) {
            $streak++
            $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws })
        } else { $streak = 0 }
        if ($streak -ge 5) { break }
    }
    if ($streak -lt 5) { throw "gameplay never ready ($Tag)" }

    Say "$Tag sampling 40s"
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalSeconds -lt 40) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if (-not $p) {
            $p = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
            if ($p) { $procId = [int]$p.Id; Say ("$Tag pid moved to {0}" -f $procId) } else { break }
        }
        $title = $p.MainWindowTitle
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $d = [int]$Matches[3]
            if ($d -ge 4000) {
                $samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $d })
            }
        }
    }
    $live = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if (-not $live) {
        $live = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
    }
    if ($live) {
        try { & $probe -ProcessId ([int]$live.Id) -OutDir $out -Seconds 5 -Tag $Tag }
        catch { Say ("$Tag resources probe skipped: {0}" -f $_.Exception.Message) }
    } else {
        Say "$Tag resources probe skipped (no live larp)"
    }
    Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
    Save-ReleaseLogs $out $started
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation

    $heavy = @($samples | Where-Object { $_.draws -ge 5000 })
    if ($heavy.Count -eq 0) { $heavy = @($samples | Where-Object { $_.draws -ge 4000 }) }
    if ($heavy.Count -gt 0) {
        $ms = @($heavy.ms | Sort-Object)
        $fps = @($heavy.fps | Sort-Object)
        $draws = @($heavy.draws | Sort-Object)
        $ms1k = @($heavy | ForEach-Object { if ($_.draws -gt 0) { $_.ms * 1000.0 / $_.draws } else { 0 } } | Sort-Object)
        Say ("$Tag heavy n={0} median_ms={1} p90_ms={2} fps_p50={3} fps_max={4} draws_p50={5} ms1k_p50={6:N3}" -f `
            $heavy.Count, (Mid $ms), $ms[[int][math]::Floor(($ms.Count - 1) * 0.9)],
            (Mid $fps), $fps[-1], (Mid $draws), (Mid $ms1k))
    } else {
        Say "$Tag WARNING: no samples with draws>=4000"
    }
    Say ("saved {0}" -f $out)
    Stop-Larp
}

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
Say ("installed {0}" -f (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash)
Copy-Item -LiteralPath 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1' -Destination (Join-Path $root 'scripts\runtime\launch.ps1') -Force

Say 'lightingq pair start'
Run-Leg 'default' 'default' 'default'
Run-Leg 'medium' 'medium' 'medium'
# restore default quality after pair
Set-QualityLeg 'default' 'default'
Say 'lightingq pair done'
