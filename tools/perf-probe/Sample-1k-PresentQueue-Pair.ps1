# Picture-safe host A/B: LARP_PRESENT_QUEUE=1 (own queue) vs unset/0 (graphics). Gate: Δms ≤ −0.5 + ms/1k same direction.
# Default quality, unlimited, no DLSS / quality cuts. Title-only adjudication.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\presentq-pair-status.txt'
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
function Set-DefaultQuality {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', 'upscaler = off')
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', 'upscaler_mode = native')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^lighting_quality = .*$', 'lighting_quality = default')
    $text = [regex]::Replace($text, '(?m)^volumetrics_quality = .*$', 'volumetrics_quality = default')
    foreach ($k in @('directional_shadow_quality','local_shadow_quality','directional_screen_space_shadow_quality')) {
        $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = default")
    }
    foreach ($k in @('steady_uav','cbv_reuse','feed_spin','prepare_io','stable_desc','exact_prior_carry','table_snapshot_reuse','copy_memo')) {
        $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = off")
    }
    [IO.File]::WriteAllText($settings, $text)
}
function New-LegLaunch([string]$OutDir, [string]$PresentQueue) {
    $srcPath = 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1'
    $dst = Join-Path $OutDir 'launch-leg.ps1'
    $src = [IO.File]::ReadAllText($srcPath)
    $marker = 'Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }'
    if ($src -notlike "*$marker*") { throw 'launch.ps1 clear marker not found' }
    if ([string]::IsNullOrEmpty($PresentQueue)) {
        $inject = @"

# Sample-1k-PresentQueue-Pair: leave PRESENT_QUEUE unset (graphics default)
Remove-Item Env:LARP_PRESENT_QUEUE -ErrorAction SilentlyContinue
"@
    } else {
        $inject = @"

# Sample-1k-PresentQueue-Pair: force PRESENT_QUEUE=$PresentQueue
`$env:LARP_PRESENT_QUEUE = '$PresentQueue'
if (-not `$Diagnostics) { `$env:LARP_LOG = 'info' }
"@
    }
    [IO.File]::WriteAllText($dst, $src.Replace($marker, $marker + "`r`n" + $inject))
    return $dst
}
function Run-Leg([string]$Tag, [string]$PresentQueue) {
    $out = Join-Path $root "performance-evidence\presentq-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-DefaultQuality
    $launch = New-LegLaunch $out $PresentQueue
    $label = if ([string]::IsNullOrEmpty($PresentQueue)) { 'unset(graphics)' } else { $PresentQueue }
    Say "$Tag LARP_PRESENT_QUEUE=$label default quality unlimited"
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

    $samples = New-Object System.Collections.Generic.List[object]
    $streak = 0
    $readyDeadline = (Get-Date).AddMinutes(8)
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
        # Account/menu pages sit around ~1–80 draws; keep Enter until gameplay.
        if ($draws -ge 1 -and $draws -lt 4000) {
            try { & $enter | Out-Null } catch { }
        }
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
    $hit = Select-String -Path (Join-Path $out 'release-*.log*') -Pattern 'presents: on the|PRESENT_QUEUE|present_queue' -ErrorAction SilentlyContinue |
        Select-Object -First 6
    foreach ($x in $hit) {
        $line = $x.Line
        if ($line.Length -gt 180) { $line = $line.Substring(0, 180) }
        Say ("$Tag log: {0}" -f $line)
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
            tag = $Tag
            med = [double](Mid $msA)
            ms1k = [double](Mid $ms1kA)
            draws = [int](Mid $drawsA)
            fps = [int](Mid $fpsA)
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
Copy-Item -LiteralPath 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1' -Destination (Join-Path $root 'scripts\runtime\launch.ps1') -Force

Say 'presentq pair start (own queue=1 → graphics unset; expect WIN for graphics)'
$a = Run-Leg 'own1' '1'
$b = Run-Leg 'gfx' ''
if ($a -and $b) {
    $dms = $b.med - $a.med
    $drawsOk = [math]::Abs($b.draws - $a.draws) -le [math]::Max(500, 0.08 * $a.draws)
    if ($dms -le -0.5 -and $b.ms1k -le $a.ms1k -and $drawsOk) {
        Say ("ADJUDICATE WIN Δms={0:N1} ms1k {1:N3}->{2:N3}" -f $dms, $a.ms1k, $b.ms1k)
    } else {
        Say ("ADJUDICATE NO_WIN Δms={0:N1} ms1k {1:N3}->{2:N3} draws {3}->{4}" -f $dms, $a.ms1k, $b.ms1k, $a.draws, $b.draws)
    }
}
Say 'presentq pair done'
