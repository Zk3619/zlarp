# Stability A/B: unlimited+reflex-off vs frame_rate=60+reflex=on.
# Metrics: ms p50/p90/p99, fps min, frame-to-frame |dms|, % samples <60.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\pacing-pair-status.txt'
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

function Save-Logs([string]$OutDir, [datetime]$NotBefore) {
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

function Set-Pacing([string]$FrameRate, [string]$Reflex) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', "frame_rate = $FrameRate")
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', "reflex = $Reflex")
    foreach ($k in @('steady_uav','cbv_reuse','feed_spin','prepare_io','stable_desc','exact_prior_carry','table_snapshot_reuse','copy_memo')) {
        $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = off")
    }
    [IO.File]::WriteAllText($settings, $text)
}

function Summarize([System.Collections.Generic.List[object]]$Samples, [string]$Tag) {
    $heavy = @($Samples | Where-Object { $_.draws -ge 5000 })
    if ($heavy.Count -lt 5) {
        Say "$Tag WARNING: heavy n=$($heavy.Count)"
        return
    }
    $ms = @($heavy.ms | Sort-Object)
    $fps = @($heavy.fps | Sort-Object)
    $d = @(); for ($i = 1; $i -lt $heavy.Count; $i++) { $d += [math]::Abs($heavy[$i].ms - $heavy[$i - 1].ms) }
    $d = @($d | Sort-Object)
    function P($a, $q) { $a[[int][math]::Floor(($a.Count - 1) * $q)] }
    $lt60 = @($heavy | Where-Object { $_.fps -lt 60 }).Count
    $ge25 = @($heavy | Where-Object { $_.ms -ge 25 }).Count
    Say ("$Tag heavy n={0} ms_p50={1} p90={2} p99={3} max={4} fps_min={5} dms_p50={6} dms_p90={7} pct_lt60={8} spikes>=25ms={9}" -f `
        $heavy.Count, (P $ms 0.5), (P $ms 0.9), (P $ms 0.99), $ms[-1], $fps[0], (P $d 0.5), (P $d 0.9), `
        [math]::Round(100.0 * $lt60 / $heavy.Count, 1), $ge25)
}

function Run-Leg([string]$Tag, [string]$FrameRate, [string]$Reflex, [string[]]$LaunchArgs) {
    $out = Join-Path $root "performance-evidence\pacing-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-Pacing $FrameRate $Reflex
    Say ("$Tag settings frame_rate={0} reflex={1}" -f $FrameRate, $Reflex)
    $cmd = Join-Path $root 'series-x.cmd'
    $started = Get-Date
    if ($LaunchArgs -and $LaunchArgs.Count -gt 0) {
        Start-Process -FilePath $cmd -WorkingDirectory $root -ArgumentList $LaunchArgs
    } else {
        Start-Process -FilePath $cmd -WorkingDirectory $root
    }
    $deadline = (Get-Date).AddSeconds(120)
    $proc = $null
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 2
        $proc = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
        if ($proc) { break }
    }
    if (-not $proc) { throw "larp did not start ($Tag)" }
    $procId = [int]$proc.Id
    Say ("$Tag pid {0} args={1}" -f $procId, ($(if ($LaunchArgs) { $LaunchArgs -join ' ' } else { '(none)' })))

    $readyDeadline = (Get-Date).AddMinutes(8)
    $streak = 0
    $samples = New-Object System.Collections.Generic.List[object]
    while ((Get-Date) -lt $readyDeadline) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if (-not $p) { throw "larp exited ($Tag)" }
        $title = $p.MainWindowTitle
        $draws = 0; $ms = ''; $fps = ''
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $fps = $Matches[1]; $ms = $Matches[2]; $draws = [int]$Matches[3]
        }
        Say ("$Tag waiting draws={0} title={1}" -f $draws, $title)
        if ($draws -ge 4000) {
            $streak++
            $samples.Add([pscustomobject]@{ fps = [int]$fps; ms = [double]$ms; draws = $draws })
        } else { $streak = 0 }
        if ($streak -ge 5) { break }
    }
    if ($streak -lt 5) { throw "gameplay never ready ($Tag)" }

    Say "$Tag sampling 50s"
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalSeconds -lt 50) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if (-not $p) { break }
        $title = $p.MainWindowTitle
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $d = [int]$Matches[3]
            if ($d -ge 4000) {
                $samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $d })
            }
        }
    }
    & $probe -ProcessId $procId -OutDir $out -Seconds 5 -Tag $Tag
    Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
    Save-Logs $out $started
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation
    Summarize $samples $Tag
    # Pull present-interval / pipeline wait hints from logs
    foreach ($log in @(Get-ChildItem $out -Filter '*.log*' -File -ErrorAction SilentlyContinue)) {
        $hits = @(Select-String -LiteralPath $log.FullName -Pattern 'times between presents|waited for its pipeline|present handoff|Reflex' | Select-Object -First 6)
        foreach ($h in $hits) { Say ("$Tag log: {0}" -f $h.Line.Substring(0, [Math]::Min(160, $h.Line.Length))) }
    }
    Say ("saved {0}" -f $out)
    Stop-Larp
}

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
$hash = (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash
Say ("installed {0}" -f $hash)
Copy-Item -LiteralPath 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1' -Destination (Join-Path $root 'scripts\runtime\launch.ps1') -Force

Say 'pacing pair start'
Run-Leg 'uncapped' 'unlimited' 'off' @('-PresentTimes')
Run-Leg 'paced60' '60' 'on' @('-PresentTimes')
# restore measurement baseline
Set-Pacing 'unlimited' 'off'
Say 'settings restored unlimited / reflex off'
Say 'pacing pair done'
