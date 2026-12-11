# 1K ordinary A/B: RecordPriority default-on baseline vs -ThreadPriority.
# Person enters character scene; each leg waits for draws then samples ~40s (title FPS).
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\threadprio-pair-status.txt'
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
    $latest = Get-ChildItem $logDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -ge $NotBefore.AddSeconds(-5) } |
        Sort-Object LastWriteTime -Descending
    foreach ($f in $latest) {
        Copy-Item -LiteralPath $f.FullName -Destination (Join-Path $OutDir $f.Name) -Force
    }
    # series-x may write play.log when release-* rotation is skipped
    foreach ($name in @('play.log', 'play.log.err', 'play.log.settings.txt')) {
        $p = Join-Path $logDir $name
        if (Test-Path -LiteralPath $p) {
            $item = Get-Item -LiteralPath $p
            if ($item.LastWriteTime -ge $NotBefore.AddSeconds(-5)) {
                Copy-Item -LiteralPath $p -Destination (Join-Path $OutDir $name) -Force
            }
        }
    }
}

function Run-Leg([string]$Tag, [string[]]$LaunchArgs) {
    $out = Join-Path $root "performance-evidence\threadprio-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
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

    Say "$Tag sampling 40s"
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalSeconds -lt 40) {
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
    Save-ReleaseLogs $out $started
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation
    $heavy = @($samples | Where-Object { $_.draws -ge 5000 })
    if ($heavy.Count -gt 0) {
        $ms = @($heavy.ms | Sort-Object)
        $mid = $ms[[int][math]::Floor(($ms.Count - 1) / 2)]
        $p90 = $ms[[int][math]::Floor(($ms.Count - 1) * 0.9)]
        Say ("$Tag heavy n={0} median_ms={1} p90_ms={2}" -f $heavy.Count, $mid, $p90)
    } else {
        Say "$Tag WARNING: no samples with draws>=5000 — scene too light for ThreadPriority A/B"
    }
    $hit = $false
    foreach ($log in @(Get-ChildItem $out -Filter '*.log*' -File -ErrorAction SilentlyContinue)) {
        if (Select-String -LiteralPath $log.FullName -Pattern 'host thread priority tiers' -Quiet) {
            $hit = $true
            $line = (Select-String -LiteralPath $log.FullName -Pattern 'host thread priority tiers' | Select-Object -First 1).Line
            Say ("$Tag flag: {0}" -f $line.Substring([Math]::Max(0, $line.Length - 80)))
            break
        }
    }
    if (-not $hit) { Say "$Tag WARNING: no 'host thread priority tiers' log line in saved logs" }
    Say ("saved {0}" -f $out)
    Stop-Larp
}

# Install fresh release
$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
$hash = (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash
Say ("installed {0}" -f $hash)

# Sync launch.ps1 ThreadPriority support
Copy-Item -LiteralPath 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1' -Destination (Join-Path $root 'scripts\runtime\launch.ps1') -Force

$text = [IO.File]::ReadAllText($settings)
$text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
$text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
foreach ($k in @('steady_uav','cbv_reuse','feed_spin','prepare_io','stable_desc','exact_prior_carry','table_snapshot_reuse','copy_memo')) {
    $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = off")
}
[IO.File]::WriteAllText($settings, $text)
Say 'settings: 1920x1080 unlimited; experimentals off'

Say 'ThreadPriority pair start'
Run-Leg 'off' @()
Run-Leg 'on' @('-ThreadPriority')
Say 'ThreadPriority pair done'

