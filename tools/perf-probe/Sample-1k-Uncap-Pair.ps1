# Prove frame-clock uncap: F10 unlimited must allow Present median < 16.7 in light scenes.
# Both legs use frame_rate=unlimited reflex=off; new build has uncap, we also force env.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\uncap-pair-status.txt'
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
function Set-Unlimited {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    foreach ($k in @('steady_uav','cbv_reuse','feed_spin','prepare_io','stable_desc','exact_prior_carry','table_snapshot_reuse','copy_memo')) {
        $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = off")
    }
    [IO.File]::WriteAllText($settings, $text)
}
function Parse-Present([string]$OutDir, [string]$Tag) {
    $med = @(); $p95 = @(); $shortest = @()
    foreach ($e in @(Get-ChildItem $OutDir -Filter '*.log.err' -File -ErrorAction SilentlyContinue)) {
        foreach ($line in @(Select-String -LiteralPath $e.FullName -Pattern 'times between presents over' | ForEach-Object { $_.Line })) {
            if ($line -match 'shortest ([\d.]+) ms, median ([\d.]+), 95th percentile ([\d.]+)') {
                $shortest += [double]$Matches[1]; $med += [double]$Matches[2]; $p95 += [double]$Matches[3]
            }
        }
    }
    if ($med.Count -eq 0) { Say "$Tag no present lines"; return }
    function Mid($a) { ($a | Sort-Object)[[int][math]::Floor(($a.Count - 1) / 2)] }
    Say ("$Tag present n={0} med_of_shortest={1} med_of_med={2} med_p95={3} windows_med_lt_16.7={4}" -f `
        $med.Count, (Mid $shortest), (Mid $med), (Mid $p95), (@($med | Where-Object { $_ -lt 16.7 }).Count))
}
function Run-Leg([string]$Tag) {
    $out = Join-Path $root "performance-evidence\uncap-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-Unlimited
    Say "$Tag settings unlimited / reflex off"
    $started = Get-Date
    # PresentTimes so release logs capture frame interval lines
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
        $draws = 0
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $draws = [int]$Matches[3]
            if ($draws -ge 1500) {
                $streak++
                $samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $draws })
            } else { $streak = 0 }
        } else { $streak = 0 }
        Say ("$Tag waiting draws={0} title={1}" -f $draws, $title)
        if ($streak -ge 5) { break }
    }
    if ($streak -lt 5) { throw "gameplay never ready ($Tag)" }
    Say "$Tag sampling 45s"
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalSeconds -lt 45) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if (-not $p) {
            $p = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
            if ($p) {
                $procId = [int]$p.Id
                Say ("$Tag pid moved to {0}" -f $procId)
            } else {
                Say "$Tag larp exited during sample window"
                break
            }
        }
        $title = $p.MainWindowTitle
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $d = [int]$Matches[3]
            if ($d -ge 1500) {
                $samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $d })
            }
        }
    }
    $live = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if (-not $live) {
        $live = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
    }
    if ($live) {
        $procId = [int]$live.Id
        try {
            & $probe -ProcessId $procId -OutDir $out -Seconds 5 -Tag $Tag
        } catch {
            Say ("$Tag resources probe skipped: {0}" -f $_.Exception.Message)
        }
    } else {
        Say "$Tag resources probe skipped (no live larp)"
    }
    Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
    Save-Logs $out $started
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation
    $h = @($samples | Where-Object { $_.draws -ge 1500 })
    if ($h.Count -gt 0) {
        $fps = @($h.fps | Sort-Object); $ms = @($h.ms | Sort-Object)
        function P($a, $q) { $a[[int][math]::Floor(($a.Count - 1) * $q)] }
        Say ("$Tag title n={0} fps_p50={1} fps_max={2} ms_p50={3} draws_p50={4}" -f `
            $h.Count, (P $fps 0.5), $fps[-1], (P $ms 0.5),
            ((($h | ForEach-Object { $_.draws }) | Sort-Object)[[int][math]::Floor(($h.Count - 1) / 2)]))
        if ([int]$fps[-1] -gt 60 -or [double](P $ms 0.5) -lt 16.7) {
            Say "$Tag ADJUDICATE WIN (title exceeds old 60Hz ceiling)"
        } else {
            Say "$Tag ADJUDICATE NO_WIN (title still capped near 60)"
        }
    } else {
        Say "$Tag ADJUDICATE INCOMPLETE (no heavy title samples)"
    }
    Parse-Present $out $Tag
    $hit = Select-String -Path (Join-Path $out '*.log*') -Pattern 'frame interval of ours in place|frame interval:' -ErrorAction SilentlyContinue |
        Select-Object -First 4
    foreach ($x in $hit) { Say ("$Tag log: {0}" -f $x.Line.Substring(0, [Math]::Min(180, $x.Line.Length))) }
    Say ("saved {0}" -f $out)
    Stop-Larp
}

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
Say ("installed {0}" -f (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash)
Copy-Item -LiteralPath 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1' -Destination (Join-Path $root 'scripts\runtime\launch.ps1') -Force
Say 'uncap sample start'
Run-Leg 'uncap'
Say 'uncap sample done'
