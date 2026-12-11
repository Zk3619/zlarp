# 1K A/B: FG off vs Streamline FG 2x with CardTimes+PresentTimes.
# Goal: quantify between-lists / not_sent / present block when FG turns on
# (native already near-zero idle on this machine). Upscaler stays off; reflex off.
# Title-only adjudication; person may need to be at the machine for Enter.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\fg-cardtimes-pair-status.txt'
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
function Set-FgLeg([string]$Fg) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', 'upscaler = off')
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', 'upscaler_mode = native')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^frame_generation = .*$', "frame_generation = $Fg")
    if ($text -match '(?m)^fg_backend = ') {
        $text = [regex]::Replace($text, '(?m)^fg_backend = .*$', 'fg_backend = streamline')
    } else {
        $text = $text.TrimEnd() + "`r`nfg_backend = streamline`r`n"
    }
    if ($text -match '(?m)^record_priority = ') {
        $text = [regex]::Replace($text, '(?m)^record_priority = .*$', 'record_priority = on')
    }
    [IO.File]::WriteAllText($settings, $text)
}
function Mid($a) {
    if (-not $a -or $a.Count -eq 0) { return $null }
    ($a | Sort-Object)[[int][math]::Floor(($a.Count - 1) / 2)]
}
function Get-CardGaps([string]$OutDir) {
    $files = @(Get-ChildItem $OutDir -Filter '*.err' -File -ErrorAction SilentlyContinue) +
        @(Get-ChildItem $OutDir -Filter 'play.log*' -File -ErrorAction SilentlyContinue)
    $rows = New-Object System.Collections.Generic.List[object]
    foreach ($f in $files) {
        foreach ($raw in Get-Content -LiteralPath $f.FullName -ErrorAction SilentlyContinue) {
            $l = $raw -replace '\x1b\[[0-9;]*m', ''
            if ($l -match "graphics queue (?<gq>[\d.]+) ms.*?between lists (?<bl>[\d.]+).*?submission not yet sent (?<ns>[\d.]+).*?submission sent and not begun (?<nb>[\d.]+)") {
                $rows.Add([pscustomobject]@{
                        gq = [double]$Matches.gq
                        bl = [double]$Matches.bl
                        ns = [double]$Matches.ns
                        nb = [double]$Matches.nb
                    })
            }
        }
    }
    , $rows.ToArray()
}
function Run-Leg([string]$Tag, [string]$Fg) {
    $out = Join-Path $root "performance-evidence\fg-cardtimes-pair-$Tag-$stamp"
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    Stop-Larp
    Set-FgLeg $Fg
    Remove-Item Env:LARP_FG_BACKEND -ErrorAction SilentlyContinue
    $env:LARP_FG_BACKEND = 'streamline'
    Remove-Item Env:LARP_REFLEX_SLEEP -ErrorAction SilentlyContinue
    Say "$Tag frame_generation=$Fg upscaler=off reflex=off CardTimes+PresentTimes"
    $started = Get-Date
    Start-Process -FilePath (Join-Path $root 'series-x.cmd') -WorkingDirectory $root -ArgumentList '-CardTimes','-PresentTimes'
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
        $draws = 0; $ms = 0.0; $fps = 0; $busy = -1
        if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $fps = [int]$Matches[1]; $ms = [double]$Matches[2]; $draws = [int]$Matches[3]
        }
        if ($title -match 'card about (\d+)% busy') { $busy = [int]$Matches[1] }
        Say ("$Tag waiting draws={0} busy={1} title={2}" -f $draws, $busy, $title)
        if ($draws -ge 1 -and $draws -le 30) {
            try { & $enter | Out-Null } catch { }
        }
        if ($draws -ge 4000) {
            $streak++
            $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws; busy = $busy })
        } else { $streak = 0 }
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
            if ($p) { $procId = [int]$p.Id; Say ("$Tag pid moved to {0}" -f $procId) } else { break }
        }
        if ($p.MainWindowTitle -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $d = [int]$Matches[3]
            $b = -1
            if ($p.MainWindowTitle -match 'card about (\d+)% busy') { $b = [int]$Matches[1] }
            if ($d -ge 4000) {
                $samples.Add([pscustomobject]@{
                        fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $d; busy = $b
                    })
            }
        }
    }
    Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
    $samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation
    Save-ReleaseLogs $out $started

    $gaps = Get-CardGaps $out
    $gaps | Export-Csv -LiteralPath (Join-Path $out 'card-gaps.csv') -NoTypeInformation
    $lateGaps = @($gaps | Select-Object -Last 8)
    if ($lateGaps.Count -gt 0) {
        Say ("$Tag cardgaps n={0} late_avg gq={1:N2} between={2:N2} not_sent={3:N2} sent_nb={4:N2}" -f `
            $gaps.Count,
            ($lateGaps.gq | Measure-Object -Average).Average,
            ($lateGaps.bl | Measure-Object -Average).Average,
            ($lateGaps.ns | Measure-Object -Average).Average,
            ($lateGaps.nb | Measure-Object -Average).Average)
    } else {
        Say "$Tag WARNING: no CardTimes between-lists lines parsed"
    }

    $fgHit = Select-String -Path (Join-Path $out '*.log*') -Pattern 'Frame Generation switched|Streamline: our swap chain|Present handoff timing|Reflex: low latency|card about' -ErrorAction SilentlyContinue |
        Select-Object -First 8
    foreach ($x in $fgHit) {
        $line = ($x.Line -replace '\x1b\[[0-9;]*m', '')
        Say ("$Tag log: {0}" -f $line.Substring(0, [Math]::Min(180, $line.Length)))
    }

    $heavy = @($samples | Where-Object { $_.draws -ge 5000 })
    if ($heavy.Count -eq 0) { $heavy = @($samples | Where-Object { $_.draws -ge 4000 }) }
    $result = $null
    if ($heavy.Count -gt 0) {
        $ms = @($heavy.ms | Sort-Object)
        $fps = @($heavy.fps | Sort-Object)
        $draws = @($heavy.draws | Sort-Object)
        $busy = @($heavy | Where-Object { $_.busy -ge 0 } | ForEach-Object { $_.busy } | Sort-Object)
        $ms1k = @($heavy | ForEach-Object { $_.ms * 1000.0 / $_.draws } | Sort-Object)
        Say ("$Tag heavy n={0} median_ms={1} fps_p50={2} draws_p50={3} busy_p50={4} ms1k_p50={5:N3}" -f `
            $heavy.Count, (Mid $ms), (Mid $fps), (Mid $draws), $(if ($busy) { Mid $busy } else { 'na' }), (Mid $ms1k))
        $result = [pscustomobject]@{
            tag     = $Tag
            med     = [double](Mid $ms)
            fps     = [int](Mid $fps)
            draws   = [int](Mid $draws)
            busy    = $(if ($busy) { [int](Mid $busy) } else { -1 })
            ms1k    = [double](Mid $ms1k)
            between = $(if ($lateGaps) { [double](($lateGaps.bl | Measure-Object -Average).Average) } else { -1 })
            notsent = $(if ($lateGaps) { [double](($lateGaps.ns | Measure-Object -Average).Average) } else { -1 })
            gq      = $(if ($lateGaps) { [double](($lateGaps.gq | Measure-Object -Average).Average) } else { -1 })
        }
    } else {
        Say "$Tag WARNING: no heavy samples"
    }
    Say ("saved {0}" -f $out)
    Stop-Larp
    return $result
}

Say 'fg-cardtimes pair start'
$a = Run-Leg 'fgoff' 'off'
$b = Run-Leg 'fg2x' '2x'
if ($a -and $b) {
    Say ("COMPARE ms {0}->{1} (Δ{2:N1}) busy {3}->{4} between {5:N2}->{6:N2} not_sent {7:N2}->{8:N2} gq {9:N2}->{10:N2}" -f `
        $a.med, $b.med, ($b.med - $a.med), $a.busy, $b.busy, $a.between, $b.between, $a.notsent, $b.notsent, $a.gq, $b.gq)
    if ($b.between - $a.between -ge 2.0 -or ($a.busy -ge 0 -and $b.busy -ge 0 -and ($a.busy - $b.busy) -ge 5)) {
        Say 'SIGNAL: FG increased between-lists idle and/or dropped card busy — H1/H2 candidates'
    } else {
        Say 'SIGNAL: no large between/busy delta on this scene — recheck PresentTimes / scene weight'
    }
}
Set-FgLeg 'off'
Remove-Item Env:LARP_FG_BACKEND -ErrorAction SilentlyContinue
Say 'fg-cardtimes pair done; FG restored off'
