# Picture-safe A/B: mesh SetMeshOutputCounts(max) vs GS_ALLOC tight counts.
# Gate: heavy draws>=5000, Δms_p50 <= -0.5 and ms/1k same direction.
#
# Crash note (2026-12-10): first cold run after adding LARP_OPT_MESH_TIGHT_COUNTS
# to SWITCHES invalidates the whole shader translation cache. Entering the world
# while ~90k PSOs are still compiling + system commit already ~29/36 GiB led to
# exit -1073740791 (0xC0000409). This script: throttles preload workers, waits
# out account-select compile before Enter, detects process death, longer ready.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\mesh-tight-counts-pair-status.txt'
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
function Set-BaselineSettings {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', 'upscaler = off')
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', 'upscaler_mode = native')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^lighting_quality = .*$', 'lighting_quality = default')
    $text = [regex]::Replace($text, '(?m)^tree_quality = .*$', 'tree_quality = default')
    $text = [regex]::Replace($text, '(?m)^grass_lod = .*$', 'grass_lod = default')
    $text = [regex]::Replace($text, '(?m)^copy_memo = .*$', 'copy_memo = on')
    [IO.File]::WriteAllText($settings, $text)
}
function Copy-RecentLogs([string]$OutDir, [datetime]$Started) {
    $logDir = Join-Path $root 'logs'
    foreach ($f in @(Get-ChildItem $logDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue |
            Where-Object { $_.LastWriteTime -ge $Started.AddSeconds(-5) })) {
        Copy-Item -LiteralPath $f.FullName -Destination (Join-Path $OutDir $f.Name) -Force
    }
}
function Run-Leg([string]$Tag, [string]$On) {
    $out = Join-Path $root "performance-evidence\mesh-tight-counts-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-BaselineSettings
    if ($On -eq '1') {
        $env:LARP_OPT_MESH_TIGHT_COUNTS = '1'
    } else {
        Remove-Item Env:LARP_OPT_MESH_TIGHT_COUNTS -ErrorAction SilentlyContinue
        $env:LARP_OPT_MESH_TIGHT_COUNTS = '0'
    }
    # Throttle cold translate / PSO burst after SWITCHES change (commit headroom).
    $env:LARP_PRELOAD_THREADS = 'low'
    Say "$Tag LARP_OPT_MESH_TIGHT_COUNTS=$On PRELOAD_THREADS=low (default quality)"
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
    $accountSince = $null
    # Cold SWITCHES: allow long account-select compile before Enter.
    $accountWarmSec = 480
    $readyDeadline = (Get-Date).AddMinutes(22)
    while ((Get-Date) -lt $readyDeadline) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if (-not $p) {
            Copy-RecentLogs $out $started
            throw "larp exited/crashed during wait ($Tag) — see $out and logs\release-*.log"
        }
        $title = $p.MainWindowTitle
        $draws = 0; $ms = 0.0; $fps = 0
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $fps = [int]$Matches[1]; $ms = [double]$Matches[2]; $draws = [int]$Matches[3]
        }
        if ($draws -ge 1 -and $draws -lt 200) {
            if (-not $accountSince) { $accountSince = Get-Date }
            $warmed = ((Get-Date) - $accountSince).TotalSeconds
            if ($warmed -ge $accountWarmSec) {
                Say ("$Tag account-select warmed {0:N0}s — Enter" -f $warmed)
                try { & $enter | Out-Null } catch { }
            } else {
                Say ("$Tag waiting compile draws={0} warm={1:N0}/{2}s" -f $draws, $warmed, $accountWarmSec)
            }
        } elseif ($draws -ge 200 -and $draws -lt 4000) {
            Say ("$Tag loading draws={0} title={1}" -f $draws, $title)
            try { & $enter | Out-Null } catch { }
        } else {
            Say ("$Tag waiting draws={0} title={1}" -f $draws, $title)
        }
        if ($draws -ge 5000) {
            $streak++
            $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws })
        } else { $streak = 0 }
        if ($streak -ge 8) { break }
    }
    if ($streak -lt 8) {
        Copy-RecentLogs $out $started
        throw "gameplay never ready ($Tag)"
    }

    Say "$Tag sampling 40s (heavy draws>=5000)"
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalSeconds -lt 40) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
        if (-not $p) {
            Copy-RecentLogs $out $started
            throw "larp exited/crashed during sample ($Tag)"
        }
        if ($p.MainWindowTitle -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $d = [int]$Matches[3]
            if ($d -ge 5000) {
                $samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $d })
            }
        }
    }
    Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation
    Copy-RecentLogs $out $started

    $heavy = @($samples | Where-Object { $_.draws -ge 5000 })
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
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe — build release with mesh tight-counts first" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
Say ("installed {0}" -f (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash)

Say 'mesh-tight-counts pair start (throttled preload; account-select warm 8min)'
$a = Run-Leg 'counts-off' '0'
$b = Run-Leg 'counts-on' '1'
Remove-Item Env:LARP_OPT_MESH_TIGHT_COUNTS -ErrorAction SilentlyContinue
Remove-Item Env:LARP_PRELOAD_THREADS -ErrorAction SilentlyContinue
if ($a -and $b) {
    $dms = $b.med - $a.med
    $drawsOk = [math]::Abs($b.draws - $a.draws) -le [math]::Max(500, 0.08 * $a.draws)
    if ($dms -le -0.5 -and $b.ms1k -le $a.ms1k) {
        Say ("ADJUDICATE WIN Δms={0:N1} ms1k {1:N3}->{2:N3} draws {3}->{4} drawsOk={5}" -f $dms, $a.ms1k, $b.ms1k, $a.draws, $b.draws, $drawsOk)
    } else {
        Say ("ADJUDICATE NO_WIN Δms={0:N1} ms1k {1:N3}->{2:N3} draws {3}->{4}" -f $dms, $a.ms1k, $b.ms1k, $a.draws, $b.draws)
    }
}
Say 'mesh-tight-counts pair done'
