# Careful FG 2x retry without changing OS pagefile.
# 1) Warm caches: FG off, enter world, sample briefly, exit.
# 2) FG 2x + CardTimes+PresentTimes: wait for menu settle, Enter once, avoid spam.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\fg-retry-careful-status.txt'
New-Item -ItemType Directory -Force -Path (Split-Path $status) | Out-Null
Set-Content -LiteralPath $status -Encoding utf8 -Value ''

function Say([string]$Message) {
    $line = '{0} {1}' -f (Get-Date -Format 'HH:mm:ss'), $Message
    Add-Content -LiteralPath $status -Encoding utf8 -Value $line
    Write-Host $line
}
function Stop-Larp {
    foreach ($p in @(Get-Process -Name larp -ErrorAction SilentlyContinue)) { [void]$p.CloseMainWindow() }
    $deadline = (Get-Date).AddSeconds(25)
    while ((Get-Process -Name larp -ErrorAction SilentlyContinue) -and (Get-Date) -lt $deadline) { Start-Sleep -Seconds 1 }
    Get-Process -Name larp -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 3
}
function Set-Settings([string]$Fg) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^upscaler = .*$', 'upscaler = off')
    $text = [regex]::Replace($text, '(?m)^upscaler_mode = .*$', 'upscaler_mode = native')
    $text = [regex]::Replace($text, '(?m)^scaling_mode = .*$', 'scaling_mode = 1/1')
    $text = [regex]::Replace($text, '(?m)^frame_generation = .*$', "frame_generation = $Fg")
    $text = [regex]::Replace($text, '(?m)^fg_backend = .*\r?\n', '')
    if ($text -match '(?m)^record_priority = ') {
        $text = [regex]::Replace($text, '(?m)^record_priority = .*$', 'record_priority = on')
    }
    [IO.File]::WriteAllText($settings, $text)
}
function Save-Logs([string]$OutDir, [datetime]$NotBefore) {
    $logDir = Join-Path $root 'logs'
    foreach ($f in @(Get-ChildItem $logDir -Filter 'release-*.log*' -File -ErrorAction SilentlyContinue |
            Where-Object { $_.LastWriteTime -ge $NotBefore.AddSeconds(-5) })) {
        Copy-Item -LiteralPath $f.FullName -Destination (Join-Path $OutDir $f.Name) -Force
    }
}
function Wait-Gameplay([int]$ProcId, [int]$Minutes, [switch]$EnterOnce) {
    $samples = New-Object System.Collections.Generic.List[object]
    $streak = 0
    $blank = 0
    $entered = $false
    $menuStable = 0
    $deadline = (Get-Date).AddMinutes($Minutes)
    $id = $ProcId
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if (-not $p) {
            $p = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
            if ($p) { $id = [int]$p.Id; Say ("pid moved {0}" -f $id) }
            else {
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
        if ($EnterOnce -and -not $entered) {
            if ($draws -ge 1 -and $draws -le 40) { $menuStable++ } else { $menuStable = 0 }
            # wait ~8s on menu/title before one Enter
            if ($menuStable -ge 8) {
                try { & $enter | Out-Null } catch { }
                $entered = $true
                Say 'Enter sent once'
            }
        }
        if ($draws -ge 4000) {
            $streak++
            $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws })
        } else { $streak = 0 }
        if ($streak -ge 5) { return @{ id = $id; samples = $samples } }
    }
    throw 'gameplay never ready'
}
function Sample-Window([int]$ProcId, [int]$Seconds, $Samples) {
    $id = $ProcId
    $t0 = Get-Date
    while (((Get-Date) - $t0).TotalSeconds -lt $Seconds) {
        Start-Sleep -Seconds 1
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if (-not $p) {
            $p = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
            if ($p) { $id = [int]$p.Id } else { break }
        }
        if ($p.MainWindowTitle -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
            $d = [int]$Matches[3]
            if ($d -ge 4000) {
                $Samples.Add([pscustomobject]@{ fps = [int]$Matches[1]; ms = [double]$Matches[2]; draws = $d })
            }
        }
    }
    return $id
}
function Write-Summary([string]$Tag, $Samples, [string]$OutDir) {
    $heavy = @($Samples | Where-Object { $_.draws -ge 5000 })
    if ($heavy.Count -eq 0) { $heavy = @($Samples | Where-Object { $_.draws -ge 4000 }) }
    if ($heavy.Count -eq 0) { Say "$Tag WARNING: no heavy samples"; return $null }
    $ms = @($heavy.ms | Sort-Object)
    $fps = @($heavy.fps | Sort-Object)
    $draws = @($heavy.draws | Sort-Object)
    $mid = { param($a) $a[[int][math]::Floor(($a.Count - 1) / 2)] }
    Say ("$Tag heavy n={0} median_ms={1} fps_p50={2} draws_p50={3}" -f $heavy.Count, (& $mid $ms), (& $mid $fps), (& $mid $draws))
    # card gaps if err present
    $rows = New-Object System.Collections.Generic.List[object]
    foreach ($f in @(Get-ChildItem $OutDir -Filter '*.err' -File -ErrorAction SilentlyContinue)) {
        foreach ($raw in Get-Content -LiteralPath $f.FullName) {
            $l = $raw -replace '\x1b\[[0-9;]*m', ''
            if ($l -match "graphics queue (?<gq>[\d.]+) ms.*?between lists (?<bl>[\d.]+).*?submission not yet sent (?<ns>[\d.]+).*?submission sent and not begun (?<nb>[\d.]+)") {
                $rows.Add([pscustomobject]@{
                        gq = [double]$Matches.gq; bl = [double]$Matches.bl
                        ns = [double]$Matches.ns; nb = [double]$Matches.nb
                    })
            }
        }
    }
    $arr = $rows.ToArray()
    if ($arr.Count -gt 0) {
        $arr | Export-Csv -LiteralPath (Join-Path $OutDir 'card-gaps.csv') -NoTypeInformation
        $late = @($arr | Select-Object -Last 8)
        Say ("$Tag cardgaps late_avg gq={0:N2} between={1:N2} not_sent={2:N2} sent_nb={3:N2}" -f `
            (($late.gq | Measure-Object -Average).Average),
            (($late.bl | Measure-Object -Average).Average),
            (($late.ns | Measure-Object -Average).Average),
            (($late.nb | Measure-Object -Average).Average))
    }
    return [pscustomobject]@{
        tag = $Tag; med = [double](& $mid $ms); fps = [int](& $mid $fps); draws = [int](& $mid $draws)
    }
}

Say 'careful FG retry start'

# --- warm leg: FG off, no CardTimes ---
$warmOut = Join-Path $root "performance-evidence\fg-retry-warm-$stamp"
New-Item -ItemType Directory -Force -Path $warmOut | Out-Null
Stop-Larp
Set-Settings 'off'
Remove-Item Env:LARP_FG_BACKEND -ErrorAction SilentlyContinue
Say 'warm: FG off ordinary'
$started = Get-Date
Start-Process -FilePath (Join-Path $root 'series-x.cmd') -WorkingDirectory $root
$deadline = (Get-Date).AddSeconds(120)
$proc = $null
while ((Get-Date) -lt $deadline) {
    Start-Sleep -Seconds 2
    $proc = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
    if ($proc) { break }
}
if (-not $proc) { throw 'warm: larp did not start' }
Say ("warm pid {0}" -f $proc.Id)
$ready = Wait-Gameplay -ProcId ([int]$proc.Id) -Minutes 10 -EnterOnce
Say 'warm sampling 20s'
[void](Sample-Window -ProcId ([int]$ready.id) -Seconds 20 -Samples $ready.samples)
$ready.samples | Export-Csv -LiteralPath (Join-Path $warmOut 'window-title.csv') -NoTypeInformation
Save-Logs $warmOut $started
Copy-Item $settings (Join-Path $warmOut 'settings.ini') -Force
[void](Write-Summary 'warm' $ready.samples $warmOut)
Stop-Larp
Start-Sleep -Seconds 5
Say 'warm done; pause before FG'

# --- FG 2x + CardTimes ---
$fgOut = Join-Path $root "performance-evidence\fg-retry-fg2x-cardtimes-$stamp"
New-Item -ItemType Directory -Force -Path $fgOut | Out-Null
Set-Settings '2x'
$env:LARP_FG_BACKEND = 'streamline'
Say 'fg2x: CardTimes+PresentTimes'
$started = Get-Date
Start-Process -FilePath (Join-Path $root 'series-x.cmd') -WorkingDirectory $root -ArgumentList '-CardTimes','-PresentTimes'
$deadline = (Get-Date).AddSeconds(120)
$proc = $null
while ((Get-Date) -lt $deadline) {
    Start-Sleep -Seconds 2
    $proc = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
    if ($proc) { break }
}
if (-not $proc) { throw 'fg2x: larp did not start' }
Say ("fg2x pid {0}" -f $proc.Id)
# extra settle on title before Enter
Start-Sleep -Seconds 15
$ready = Wait-Gameplay -ProcId ([int]$proc.Id) -Minutes 12 -EnterOnce
Say 'fg2x sampling 45s'
[void](Sample-Window -ProcId ([int]$ready.id) -Seconds 45 -Samples $ready.samples)
$ready.samples | Export-Csv -LiteralPath (Join-Path $fgOut 'window-title.csv') -NoTypeInformation
Save-Logs $fgOut $started
Copy-Item $settings (Join-Path $fgOut 'settings.ini') -Force
$fg = Write-Summary 'fg2x' $ready.samples $fgOut
Select-String -Path (Join-Path $fgOut '*.log*') -Pattern 'Frame Generation switched|DEVICE_REMOVED|os error 1455|Present handoff' -ErrorAction SilentlyContinue |
    Select-Object -First 10 | ForEach-Object {
        $line = $_.Line -replace '\x1b\[[0-9;]*m', ''
        Say ('fg2x log: ' + $line.Substring(0, [Math]::Min(180, $line.Length)))
    }
Stop-Larp
Set-Settings 'off'
Remove-Item Env:LARP_FG_BACKEND -ErrorAction SilentlyContinue
Say ("saved warm={0}" -f $warmOut)
Say ("saved fg2x={0}" -f $fgOut)
Say 'careful FG retry done'
