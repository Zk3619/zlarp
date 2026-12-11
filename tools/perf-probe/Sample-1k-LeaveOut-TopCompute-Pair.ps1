# Ceiling: leave out the heaviest CardTimes compute hashes under uncap.
# PICTURE INVALID by design (missing lighting/volumetrics CS → full-screen dirt/ghosting).
# Do NOT run while the user is looking at the game for visual QA.
# If Δms << 2, single-shader / small-cluster replaces cannot move the heavy floor.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\leaveout-pair-status.txt'
New-Item -ItemType Directory -Force -Path (Split-Path $status) | Out-Null
Set-Content -LiteralPath $status -Encoding utf8 -Value ''

# Top CardTimes computes from 1k-cardtimes-prio-on-20261210-034807 (max ms/frame).
$LeaveHashes = @(
    '8a7b68076089f7a8', '6697dff15287e544', '5cf00dc39042edaf', 'f8425d3c03df62a0',
    '84eafa50504bc9ef', '2dc364df5d3278b8', 'a53a7977fe762268', '5a51983c7d66607b',
    '2fe078146e7045ff', '764ca63daec9c616', '6f225b641c5b0708', '34fb51b8a0312e82'
) -join ','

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
function Set-BaseSettings {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^lighting_quality = .*$', 'lighting_quality = default')
    $text = [regex]::Replace($text, '(?m)^volumetrics_quality = .*$', 'volumetrics_quality = default')
    foreach ($k in @('steady_uav','cbv_reuse','feed_spin','prepare_io','stable_desc','exact_prior_carry','table_snapshot_reuse','copy_memo')) {
        $text = [regex]::Replace($text, "(?m)^$k = .*$", "$k = off")
    }
    [IO.File]::WriteAllText($settings, $text)
}
function Mid($a) { ($a | Sort-Object)[[int][math]::Floor(($a.Count - 1) / 2)] }
function Run-Leg([string]$Tag, [string]$LeaveOut) {
    $out = Join-Path $root "performance-evidence\leaveout-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-BaseSettings
    Remove-Item Env:LARP_LEAVE_OUT -ErrorAction SilentlyContinue
    if ($LeaveOut) {
        $env:LARP_LEAVE_OUT = $LeaveOut
        Say "$Tag LARP_LEAVE_OUT=$LeaveOut"
    } else {
        Say "$Tag LARP_LEAVE_OUT unset"
    }
    $started = Get-Date
    $args = @('-PresentTimes')
    if ($LeaveOut) { $args += @("-LeaveOut", $LeaveOut) }
    Start-Process -FilePath (Join-Path $root 'series-x.cmd') -WorkingDirectory $root -ArgumentList $args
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
        if ($draws -ge 1 -and $draws -le 30) {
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
    try { & $probe -ProcessId $procId -OutDir $out -Seconds 5 -Tag $Tag } catch { Say ("probe skipped: {0}" -f $_.Exception.Message) }
    Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
    if ($LeaveOut) { Set-Content -LiteralPath (Join-Path $out 'leave-out.txt') -Value $LeaveOut -Encoding utf8 }
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation
    $heavy = @($samples | Where-Object { $_.draws -ge 5000 })
    if ($heavy.Count -eq 0) { $heavy = @($samples | Where-Object { $_.draws -ge 4000 }) }
    if ($heavy.Count -gt 0) {
        $ms = @($heavy.ms | Sort-Object)
        $fps = @($heavy.fps | Sort-Object)
        $draws = @($heavy.draws | Sort-Object)
        $ms1k = @($heavy | ForEach-Object { $_.ms * 1000.0 / $_.draws } | Sort-Object)
        Say ("$Tag heavy n={0} median_ms={1} fps_p50={2} draws_p50={3} ms1k_p50={4:N3}" -f `
            $heavy.Count, (Mid $ms), (Mid $fps), (Mid $draws), (Mid $ms1k))
    }
    # Confirm leave-out took effect
    $hit = Select-String -Path (Join-Path $out '*.log*') -Pattern 'LARP_LEAVE_OUT|named in LARP_LEAVE_OUT|leave_out' -ErrorAction SilentlyContinue |
        Select-Object -First 6
    foreach ($x in $hit) { Say ("$Tag log: {0}" -f $x.Line.Substring(0, [Math]::Min(180, $x.Line.Length))) }
    Say ("saved {0}" -f $out)
    Stop-Larp
    Remove-Item Env:LARP_LEAVE_OUT -ErrorAction SilentlyContinue
}

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
Say ("installed {0}" -f (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash)
Copy-Item -LiteralPath 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1' -Destination (Join-Path $root 'scripts\runtime\launch.ps1') -Force

Say 'leaveout pair start'
Run-Leg 'base' ''
Run-Leg 'leave12' $LeaveHashes
Say 'leaveout pair done'
