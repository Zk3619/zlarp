# Picture-safe A/B: SendPrep held-path off vs on (submit_cut SendPrep stays on).
# Gate: heavy draws>=5000, Δms_p50 <= -0.5 and ms/1k same direction. Default quality.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\sendprep-held-pair-status.txt'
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
    # series-x.cmd `pause`s on non-zero exit and blocks relaunch; reap those cmds.
    Get-CimInstance Win32_Process -Filter "Name='cmd.exe'" -ErrorAction SilentlyContinue |
        Where-Object { $_.CommandLine -match 'series-x\.cmd' } |
        ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    # NVIDIA flaky AV / DXGI_ERROR_INVALID_CALL on max-latency after rapid kill.
    Start-Sleep -Seconds 30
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
function Run-LegOnce([string]$Tag, [string]$Held) {
    $out = Join-Path $root "performance-evidence\sendprep-held-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-BaselineSettings
    # launch.ps1 clears inherited LARP_* — pass via -SendPrepHeld.
    Say "$Tag SendPrepHeld=$Held (SendPrep on; default quality; via launch.ps1)"
    $started = Get-Date
    # Prefer launch.ps1 over series-x.cmd: the .cmd `pause`s on crash and strands retries.
    $launch = Join-Path $root 'scripts\runtime\launch.ps1'
    Start-Process -FilePath 'powershell.exe' -WorkingDirectory $root `
        -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-STA', '-File', $launch, '-PresentTimes', '-SendPrepHeld', $Held)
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
        if (-not $p) { throw "larp exited early ($Tag)" }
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
    $legLogs = @(Get-ChildItem -LiteralPath $out -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -ge $started.AddSeconds(-2) } |
        Sort-Object LastWriteTime -Descending)
    $hit = @()
    if ($legLogs.Count -gt 0) {
        $hit = @(Select-String -Path $legLogs[0].FullName -Pattern 'sendprep split held|sendprep split late' -ErrorAction SilentlyContinue |
            Select-Object -First 6)
    }
    $heldWant = if ($Held -eq '0' -or $Held -eq 'off') { 'on=false' } else { 'on=true' }
    $heldOk = $false
    foreach ($x in $hit) {
        $line = $x.Line
        if ($line.Length -gt 180) { $line = $line.Substring(0, 180) }
        Say ("$Tag log: {0}" -f $line)
        if ($line -match 'sendprep split held' -and $line -match [regex]::Escape($heldWant)) { $heldOk = $true }
    }
    if (-not $heldOk) {
        throw "$Tag log missing held $heldWant ( -SendPrepHeld not applied)"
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

function Run-Leg([string]$Tag, [string]$Held) {
    # NVIDIA/DXGI flaky AV on rapid relaunch (menu, ~1 draw). Retry once after settle.
    $attempt = 0
    while ($true) {
        $attempt++
        try {
            return Run-LegOnce $Tag $Held
        } catch {
            if ($attempt -ge 2) { throw }
            Say ("$Tag attempt {0} failed: {1}; settle and retry" -f $attempt, $_.Exception.Message)
            Stop-Larp
        }
    }
}

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
$dest = Join-Path $bin 'larp.exe'
$srcHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
$dstHash = if (Test-Path -LiteralPath $dest) { (Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash } else { '' }
if ($srcHash -ne $dstHash) {
    $copied = $false
    foreach ($n in 1..6) {
        try {
            Copy-Item -LiteralPath $exe -Destination $dest -Force
            $copied = $true
            break
        } catch {
            Say ("install retry {0}: {1}" -f $n, $_.Exception.Message)
            Stop-Larp
        }
    }
    if (-not $copied) { throw "could not install larp.exe (file locked)" }
}
Say ("installed {0}" -f (Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash)

Say 'sendprep-held pair start (picture-safe; default quality; held-on first)'
# Default-on path first (more exercised); off leg still needed for Δ.
$b = Run-Leg 'held-on' '1'
$a = Run-Leg 'held-off' '0'
Remove-Item Env:LARP_OPT_SENDPREP_HELD -ErrorAction SilentlyContinue
if ($a -and $b) {
    $dms = $b.med - $a.med
    $drawsOk = [math]::Abs($b.draws - $a.draws) -le [math]::Max(500, 0.08 * $a.draws)
    if ($dms -le -0.5 -and $b.ms1k -le $a.ms1k -and $drawsOk) {
        Say ("ADJUDICATE WIN Δms={0:N1} ms1k {1:N3}->{2:N3} draws {3}->{4}" -f $dms, $a.ms1k, $b.ms1k, $a.draws, $b.draws)
    } else {
        Say ("ADJUDICATE NO_WIN Δms={0:N1} ms1k {1:N3}->{2:N3} draws {3}->{4} drawsOk={5}" -f $dms, $a.ms1k, $b.ms1k, $a.draws, $b.draws, $drawsOk)
    }
}
Say 'sendprep-held pair done'
