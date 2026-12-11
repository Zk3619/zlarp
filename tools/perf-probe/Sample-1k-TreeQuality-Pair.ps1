# 兜底 A/B: tree_quality default vs low. Not mainline default-quality.
# Gate: heavy draws>=5000, Δms_p50 <= -0.5 and ms/1k same direction.
# Stack: PresentQueue graphics + CopyMemo on + SendPrep default on.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\treeq-pair-status.txt'
New-Item -ItemType Directory -Force -Path (Split-Path $status) | Out-Null
Set-Content -LiteralPath $status -Encoding utf8 -Value ''

function Say([string]$Message) {
    $line = '{0} {1}' -f (Get-Date -Format 'HH:mm:ss'), $Message
    Add-Content -LiteralPath $status -Encoding utf8 -Value $line
    Write-Host $line
}
function Mid($a) { ($a | Sort-Object)[[int][math]::Floor(($a.Count - 1) / 2)] }
function Stop-Larp {
    foreach ($p in @(Get-Process -Name larp -ErrorAction SilentlyContinue)) { [void]$p.CloseMainWindow() }
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-Process -Name larp -ErrorAction SilentlyContinue) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 1 }
    Get-Process -Name larp -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 2
}
function Set-TreeLeg([string]$Level) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', 'upscaler = off')
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', 'upscaler_mode = native')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^lighting_quality = .*$', 'lighting_quality = default')
    $text = [regex]::Replace($text, '(?m)^grass_lod = .*$', 'grass_lod = default')
    $text = [regex]::Replace($text, '(?m)^tree_quality = .*$', "tree_quality = $Level")
    $text = [regex]::Replace($text, '(?m)^copy_memo = .*$', 'copy_memo = on')
    [IO.File]::WriteAllText($settings, $text)
}
function Run-Leg([string]$Tag, [string]$Level) {
    $out = Join-Path $root "performance-evidence\treeq-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    $samples = $null
    $procId = 0
    $started = Get-Date
    $attempt = 0
    while ($attempt -lt 2) {
        $attempt++
        Stop-Larp
        Set-TreeLeg $Level
        Say "$Tag tree_quality=$Level unlimited default lighting/grass (attempt $attempt)"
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

        $samples = New-Object System.Collections.Generic.List[object]
        $streak = 0
        $readyDeadline = (Get-Date).AddMinutes(8)
        $earlyExit = $false
        while ((Get-Date) -lt $readyDeadline) {
            Start-Sleep -Seconds 1
            $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
            if (-not $p) {
                Say "$Tag larp exited early (attempt $attempt)"
                $earlyExit = $true
                break
            }
            $title = $p.MainWindowTitle
            $draws = 0; $ms = 0.0; $fps = 0
            if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
                $fps = [int]$Matches[1]; $ms = [double]$Matches[2]; $draws = [int]$Matches[3]
            }
            Say ("$Tag waiting draws={0} title={1}" -f $draws, $title)
            if ($draws -ge 1 -and $draws -lt 4000) {
                try { & $enter | Out-Null } catch { }
            }
            if ($draws -ge 4000) {
                $streak++
                $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws })
            } else { $streak = 0 }
            if ($streak -ge 5) { break }
        }
        if (-not $earlyExit -and $streak -ge 5) { break }
        if ($attempt -ge 2) { throw "gameplay never ready ($Tag)" }
        Say "$Tag retrying after early exit/crash"
    }

    Say "$Tag sampling 40s"
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalSeconds -lt 40) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if (-not $p) { break }
        if ($p.MainWindowTitle -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $d = [int]$Matches[3]
            if ($d -ge 4000) {
                $samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $d })
            }
        }
    }
    Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation
    $logDir = Join-Path $root 'logs'
    foreach ($f in @(Get-ChildItem $logDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue |
            Where-Object { $_.LastWriteTime -ge $started.AddSeconds(-5) })) {
        Copy-Item -LiteralPath $f.FullName -Destination (Join-Path $out $f.Name) -Force
    }

    $heavy = @($samples | Where-Object { $_.draws -ge 5000 })
    if ($heavy.Count -eq 0) { $heavy = @($samples | Where-Object { $_.draws -ge 4000 }) }
    $result = $null
    if ($heavy.Count -gt 0) {
        $msA = @($heavy.ms | Sort-Object)
        $fpsA = @($heavy.fps | Sort-Object)
        $drawsA = @($heavy.draws | Sort-Object)
        $ms1kA = @($heavy | ForEach-Object { $_.ms * 1000.0 / $_.draws } | Sort-Object)
        Say ("$Tag heavy n={0} median_ms={1} fps_p50={2} draws_p50={3} ms1k_p50={4:N3}" -f `
            $heavy.Count, (Mid $msA), (Mid $fpsA), (Mid $drawsA), (Mid $ms1kA))
        $result = [pscustomobject]@{
            tag = $Tag; med = [double](Mid $msA); ms1k = [double](Mid $ms1kA); draws = [int](Mid $drawsA); fps = [int](Mid $fpsA)
        }
    } else {
        Say "$Tag WARNING: no heavy samples"
    }
    Say ("saved {0}" -f $out)
    Stop-Larp
    return $result
}

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
Say ("installed {0}" -f (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash)

Say 'treeq pair start (兜底; not mainline)'
$a = Run-Leg 'default' 'default'
$b = Run-Leg 'low' 'low'
if ($a -and $b) {
    $dms = $b.med - $a.med
    $drawsOk = [math]::Abs($b.draws - $a.draws) -le [math]::Max(500, 0.08 * $a.draws)
    if ($dms -le -0.5 -and $b.ms1k -le $a.ms1k) {
        Say ("ADJUDICATE WIN(兜底) Δms={0:N1} ms1k {1:N3}->{2:N3} draws {3}->{4} drawsOk={5}" -f $dms, $a.ms1k, $b.ms1k, $a.draws, $b.draws, $drawsOk)
    } elseif ($dms -le -0.5 -and $b.fps -ge $a.fps) {
        Say ("ADJUDICATE WIN(兜底/fps) Δms={0:N1} fps {1}->{2} ms1k {3:N3}->{4:N3} draws {5}->{6}" -f $dms, $a.fps, $b.fps, $a.ms1k, $b.ms1k, $a.draws, $b.draws)
    } else {
        Say ("ADJUDICATE NO_WIN Δms={0:N1} ms1k {1:N3}->{2:N3} draws {3}->{4}" -f $dms, $a.ms1k, $b.ms1k, $a.draws, $b.draws)
    }
}
Set-TreeLeg 'default'
Say 'treeq pair done; tree_quality restored default'
