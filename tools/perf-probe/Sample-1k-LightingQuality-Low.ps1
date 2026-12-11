# Single-leg heavy sample: lighting/volumetrics=low under uncap (compare to lightingq-pair-default).
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$probe = Join-Path $PSScriptRoot 'Sample-Resources.ps1'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$status = Join-Path $root 'performance-evidence\lightingq-low-status.txt'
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
function Set-Quality([string]$Lighting, [string]$Volumetrics) {
    $text = [IO.File]::ReadAllText($settings)
    $text = [regex]::Replace($text, '(?m)^resolution = .*$', 'resolution = 1920x1080')
    $text = [regex]::Replace($text, '(?m)^frame_rate = .*$', 'frame_rate = unlimited')
    $text = [regex]::Replace($text, '(?m)^reflex = .*$', 'reflex = off')
    $text = [regex]::Replace($text, '(?m)^lighting_quality = .*$', "lighting_quality = $Lighting")
    $text = [regex]::Replace($text, '(?m)^volumetrics_quality = .*$', "volumetrics_quality = $Volumetrics")
    [IO.File]::WriteAllText($settings, $text)
}
function Mid($a) { ($a | Sort-Object)[[int][math]::Floor(($a.Count - 1) / 2)] }

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
Say ("installed {0}" -f (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash)

$out = Join-Path $root "performance-evidence\lightingq-pair-low-$stamp"
New-Item -ItemType Directory -Force -Path $out | Out-Null
Set-Quality 'low' 'low'
Say 'low settings lighting=low volumetrics=low unlimited reflex=off'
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
Say ("low pid {0}" -f $procId)

$samples = New-Object System.Collections.Generic.List[object]
$streak = 0
$readyDeadline = (Get-Date).AddMinutes(8)
while ((Get-Date) -lt $readyDeadline) {
    Start-Sleep -Seconds 1
    $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if (-not $p) { throw 'larp exited' }
    $title = $p.MainWindowTitle
    $draws = 0; $ms = 0.0; $fps = 0
    if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
        $fps = [int]$Matches[1]; $ms = [double]$Matches[2]; $draws = [int]$Matches[3]
    }
    Say ("low waiting draws={0} title={1}" -f $draws, $title)
    if ($draws -ge 1 -and $draws -le 30) {
        try { & $enter | Out-Null } catch { }
    }
    if ($draws -ge 4000) {
        $streak++
        $samples.Add([pscustomobject]@{ fps = $fps; ms = $ms; draws = $draws })
    } else { $streak = 0 }
    if ($streak -ge 5) { break }
}
if ($streak -lt 5) { throw 'gameplay never ready' }

Say 'low sampling 40s'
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
try { & $probe -ProcessId $procId -OutDir $out -Seconds 5 -Tag 'low' } catch { Say ("probe skipped: {0}" -f $_.Exception.Message) }
Copy-Item -LiteralPath $settings -Destination (Join-Path $out 'settings.ini') -Force
$samples | Export-Csv -LiteralPath (Join-Path $out 'window-title.csv') -NoTypeInformation
$heavy = @($samples | Where-Object { $_.draws -ge 5000 })
if ($heavy.Count -eq 0) { $heavy = @($samples | Where-Object { $_.draws -ge 4000 }) }
if ($heavy.Count -gt 0) {
    $ms = @($heavy.ms | Sort-Object)
    $fps = @($heavy.fps | Sort-Object)
    $draws = @($heavy.draws | Sort-Object)
    $ms1k = @($heavy | ForEach-Object { $_.ms * 1000.0 / $_.draws } | Sort-Object)
    Say ("low heavy n={0} median_ms={1} fps_p50={2} draws_p50={3} ms1k_p50={4:N3}" -f `
        $heavy.Count, (Mid $ms), (Mid $fps), (Mid $draws), (Mid $ms1k))
    $baseMs = 22.5
    $delta = (Mid $ms) - $baseMs
    if ($delta -le -0.5) { Say ("low ADJUDICATE WIN vs default baseline Δms={0:N1}" -f $delta) }
    else { Say ("low ADJUDICATE NO_WIN vs default baseline Δms={0:N1}" -f $delta) }
}
Say ("saved {0}" -f $out)
Stop-Larp
Set-Quality 'default' 'default'
Say 'low sample done; settings restored default'
