# Isolate frame_rate=60 with reflex=off (Reflex made present tails worse).
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\cap60-pair-status.txt'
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
function Set-Pacing([string]$FrameRate) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', "frame_rate = $FrameRate")
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    foreach ($k in @('steady_uav','cbv_reuse','feed_spin','prepare_io','stable_desc','exact_prior_carry','table_snapshot_reuse','copy_memo')) {
        $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = off")
    }
    [IO.File]::WriteAllText($settings, $text)
}
function Parse-PresentStats([string]$OutDir, [string]$Tag) {
    $errs = @(Get-ChildItem $OutDir -Filter '*.log.err' -File -ErrorAction SilentlyContinue)
    $lines = @()
    foreach ($e in $errs) {
        $lines += @(Select-String -LiteralPath $e.FullName -Pattern 'times between presents over' | ForEach-Object { $_.Line })
    }
    if ($lines.Count -eq 0) { Say "$Tag no present-interval lines"; return }
    $med = @(); $p95 = @(); $p99 = @(); $longest = @(); $d95 = @(); $dmax = @()
    foreach ($line in $lines) {
        if ($line -match 'median ([\d.]+), 95th percentile ([\d.]+), 99th\s+([\d.]+), longest ([\d.]+); change from one to the next: median ([\d.]+) ms, 95th percentile ([\d.]+), largest ([\d.]+)') {
            $med += [double]$Matches[1]; $p95 += [double]$Matches[2]; $p99 += [double]$Matches[3]
            $longest += [double]$Matches[4]; $d95 += [double]$Matches[6]; $dmax += [double]$Matches[7]
        }
    }
    if ($med.Count -eq 0) { Say "$Tag present lines unmatched"; return }
    function Mid($a) { ($a | Sort-Object)[[int][math]::Floor(($a.Count - 1) / 2)] }
    Say ("$Tag present_windows n={0} med_of_med={1} med_p95={2} med_p99={3} med_longest={4} med_delta95={5} med_deltamax={6}" -f `
        $med.Count, (Mid $med), (Mid $p95), (Mid $p99), (Mid $longest), (Mid $d95), (Mid $dmax))
}
function Run-Leg([string]$Tag, [string]$FrameRate) {
    $out = Join-Path $root "performance-evidence\cap60-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-Pacing $FrameRate
    Say ("$Tag frame_rate={0} reflex=off" -f $FrameRate)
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
        $draws = 0
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $draws = [int]$Matches[3]
            if ($draws -ge 4000) {
                $streak++
                $samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $draws })
            } else { $streak = 0 }
        } else { $streak = 0 }
        Say ("$Tag waiting draws={0}" -f $draws)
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
    Parse-PresentStats $out $Tag
    Say ("saved {0}" -f $out)
    Stop-Larp
}

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
Say ("installed {0}" -f (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash)
Say 'cap60 pair start'
Run-Leg 'unlimited' 'unlimited'
Run-Leg 'cap60' '60'
Set-Pacing 'unlimited'
Say 'restored unlimited'
Say 'cap60 pair done'
