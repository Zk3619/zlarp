# Single leg: Streamline FG 2x ordinary (PresentTimes only; no CardTimes — lower mem).
# Compare native FPS vs ordinary-baseline-*; FG CardTimes blocked by DEVICE_REMOVED+pagefile.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$out = Join-Path $root "performance-evidence\fg-ordinary-fg2x-$stamp"
$status = Join-Path $root 'performance-evidence\fg-ordinary-status.txt'
New-Item -ItemType Directory -Force -Path $out | Out-Null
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
function Set-FgOn {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', 'upscaler = off')
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', 'upscaler_mode = native')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^frame_generation = .*$', 'frame_generation = 2x')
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

Stop-Larp
Set-FgOn
$env:LARP_FG_BACKEND = 'streamline'
Remove-Item Env:LARP_REFLEX_SLEEP -ErrorAction SilentlyContinue
Say 'fg2x ordinary leg start PresentTimes only'
$started = Get-Date
Start-Process -FilePath (Join-Path $root 'series-x.cmd') -WorkingDirectory $root -ArgumentList '-PresentTimes'
$deadline = (Get-Date).AddSeconds(120)
$proc = $null
while ((Get-Date) -lt $deadline) {
    Start-Sleep -Seconds 2
    $proc = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
    if ($proc) { break }
}
if (-not $proc) { throw 'larp did not start' }
$procId = [int]$proc.Id
Say ("pid {0}" -f $procId)

$samples = New-Object System.Collections.Generic.List[object]
$streak = 0
$blank = 0
$readyDeadline = (Get-Date).AddMinutes(10)
while ((Get-Date) -lt $readyDeadline) {
    Start-Sleep -Seconds 1
    $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if (-not $p) {
        $p = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
        if ($p) { $procId = [int]$p.Id; Say ("pid moved {0}" -f $procId) } else {
            $blank++
            Say ("missing process blank={0}" -f $blank)
            if ($blank -ge 5) { throw 'larp exited' }
            continue
        }
    }
    $blank = 0
    $title = $p.MainWindowTitle
    $draws = 0; $ms = 0.0; $fps = 0
    if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
        $fps = [int]$Matches[1]; $ms = [double]$Matches[2]; $draws = [int]$Matches[3]
    }
    Say ("waiting draws={0} title={1}" -f $draws, $title)
    if ($draws -ge 1 -and $draws -le 40) {
        try { & $enter | Out-Null } catch { }
    }
    if ($draws -ge 4000) {
        $streak++
        $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws })
    } else { $streak = 0 }
    if ($streak -ge 5) { break }
}
if ($streak -lt 5) { throw 'gameplay never ready' }

Say 'sampling 45s'
$t0 = Get-Date
while (((Get-Date) - $t0).TotalSeconds -lt 45) {
    Start-Sleep -Seconds 1
    $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if (-not $p) {
        $p = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
        if ($p) { $procId = [int]$p.Id } else { break }
    }
    if ($p.MainWindowTitle -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
        $d = [int]$Matches[3]
        if ($d -ge 4000) {
            $samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $d })
        }
    }
}

# save logs
$logDir = Join-Path $root 'logs'
foreach ($f in @(Get-ChildItem $logDir -Filter 'release-*.log*' -File |
        Where-Object { $_.LastWriteTime -ge $started.AddSeconds(-5) })) {
    Copy-Item $f.FullName (Join-Path $out $f.Name) -Force
}
Copy-Item $settings (Join-Path $out 'settings.ini') -Force
$samples | Export-Csv (Join-Path $out 'window-title.csv') -NoTypeInformation

# parse gaps
$rows = New-Object System.Collections.Generic.List[object]
foreach ($f in @(Get-ChildItem $out -Filter '*.err' -File)) {
    foreach ($raw in Get-Content $f.FullName) {
        $l = $raw -replace '\x1b\[[0-9;]*m', ''
        if ($l -match "graphics queue (?<gq>[\d.]+) ms.*?between lists (?<bl>[\d.]+).*?submission not yet sent (?<ns>[\d.]+).*?submission sent and not begun (?<nb>[\d.]+)") {
            $rows.Add([pscustomobject]@{
                    gq = [double]$Matches.gq; bl = [double]$Matches.bl
                    ns = [double]$Matches.ns; nb = [double]$Matches.nb
                })
        }
    }
}
$gapArr = $rows.ToArray()
$gapArr | Export-Csv (Join-Path $out 'card-gaps.csv') -NoTypeInformation
$late = @($gapArr | Select-Object -Last 8)
if ($late.Count -gt 0) {
    Say ('cardgaps late_avg gq={0:N2} between={1:N2} not_sent={2:N2} sent_nb={3:N2}' -f `
        (($late.gq | Measure-Object -Average).Average),
        (($late.bl | Measure-Object -Average).Average),
        (($late.ns | Measure-Object -Average).Average),
        (($late.nb | Measure-Object -Average).Average))
}
$heavy = @($samples | Where-Object { $_.draws -ge 5000 })
if ($heavy.Count -gt 0) {
    $ms = @($heavy.ms | Sort-Object)
    $fps = @($heavy.fps | Sort-Object)
    $draws = @($heavy.draws | Sort-Object)
    $mid = { param($a) $a[[int][math]::Floor(($a.Count - 1) / 2)] }
    Say ('heavy n={0} median_ms={1} fps_p50={2} draws_p50={3}' -f $heavy.Count, (& $mid $ms), (& $mid $fps), (& $mid $draws))
}
Select-String -Path (Join-Path $out '*.log*') -Pattern 'Frame Generation switched|swap chain is Streamline|Present handoff' |
    Select-Object -First 6 | ForEach-Object {
        $line = $_.Line -replace '\x1b\[[0-9;]*m', ''
        Say ('log: ' + $line.Substring(0, [Math]::Min(160, $line.Length)))
    }
Say ("saved $out")
Stop-Larp
# restore FG off
$text = [IO.File]::ReadAllText($settings)
$text = [regex]::Replace($text, '(?m)^frame_generation = .*$', 'frame_generation = off')
[IO.File]::WriteAllText($settings, $text)
Remove-Item Env:LARP_FG_BACKEND -ErrorAction SilentlyContinue
Say 'fg2x leg done; FG restored off'
