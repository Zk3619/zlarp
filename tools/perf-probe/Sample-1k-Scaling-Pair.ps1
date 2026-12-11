# 1K ordinary A/B after RecordPriority: scaling_mode 1/1 vs 2/3.
# Retest of an old NO_WIN under the new GPU-bound regime (not_sent ~0.5 ms).
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\scaling-pair-status.txt'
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

function Set-Scaling([string]$Mode) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', "scaling_mode = $Mode")
    foreach ($k in @('steady_uav','cbv_reuse','feed_spin','prepare_io','stable_desc','exact_prior_carry','table_snapshot_reuse','copy_memo')) {
        $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = off")
    }
    [IO.File]::WriteAllText($settings, $text)
}

function Run-Leg([string]$Tag, [string]$ScalingMode) {
    $out = Join-Path $root "performance-evidence\scaling-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-Scaling $ScalingMode
    Say ("$Tag settings scaling_mode={0}" -f $ScalingMode)
    $cmd = Join-Path $root 'series-x.cmd'
    $started = Get-Date
    Start-Process -FilePath $cmd -WorkingDirectory $root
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
        Say "$Tag WARNING: no samples with draws>=5000"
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

Say 'scaling pair start'
Run-Leg 'scale11' '1/1'
Run-Leg 'scale23' '2/3'
# restore baseline
Set-Scaling '1/1'
Say 'settings restored scaling_mode=1/1'
Say 'scaling pair done'
