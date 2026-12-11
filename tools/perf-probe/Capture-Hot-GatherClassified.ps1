# Dump title+translated DXIL for heavy Gather_Classified variants that lack replaces.
# Picture-safe; default quality; short gameplay; LARP_SHADER_SAVE only.
# Target hashes: Classified_16 / _17 (LeaveOut tops, no shaders/replace yet).
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$enter = Join-Path $PSScriptRoot 'Send-LarpEnter.ps1'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$save = Join-Path $root "performance-evidence\shader-save-gather-$stamp"
$status = Join-Path $root 'performance-evidence\shader-save-gather-status.txt'
New-Item -ItemType Directory -Force -Path $save | Out-Null
New-Item -ItemType Directory -Force -Path (Split-Path $status) | Out-Null
Set-Content -LiteralPath $status -Encoding utf8 -Value ''

$Want = @(
    '84eafa50504bc9ef', # Gather_Classified_16
    '8a7b68076089f7a8', # Gather_Classified_17
    '6697dff15287e544', # GatherRaymarchedLocalLightsClassified16
    '2dc364df5d3278b8', # FinalGather_0_1_1_0
    '5cf00dc39042edaf',
    '5a51983c7d66607b',
    '34fb51b8a0312e82',
    '2fe078146e7045ff',
    '6f225b641c5b0708', # TV_Tiled_LocalLights (notes)
    '19acd330dacc8f32', # vehicle deferred pixel aggregate
    'd9fcb8a4425fc59b', # top CardTimes pixel (~0.84 ms w/ mesh df4b)
    'df4b2c7798c14c90'  # top CardTimes mesh paired with d9fc
)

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
    [IO.File]::WriteAllText($settings, $text)
}
function New-LegLaunch {
    $srcPath = 'E:\Sources\gta6\larp\zlarp\scripts\runtime\launch.ps1'
    $dst = Join-Path $save 'launch-save.ps1'
    $src = [IO.File]::ReadAllText($srcPath)
    $marker = 'Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }'
    if ($src -notlike "*$marker*") { throw 'launch.ps1 clear marker not found' }
    $inject = @"

# Capture-Hot-GatherClassified
`$env:LARP_SHADER_SAVE = '$save'
if (-not `$Diagnostics) { `$env:LARP_LOG = 'info' }
"@
    [IO.File]::WriteAllText($dst, $src.Replace($marker, $marker + "`r`n" + $inject))
    return $dst
}

$exe = 'F:\tmp\larp-target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "missing $exe" }
Stop-Larp
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
Set-DefaultQuality
$launch = New-LegLaunch
Say ("save dir {0}" -f $save)
Start-Process -FilePath 'powershell.exe' -WorkingDirectory $root -ArgumentList @(
    '-NoProfile', '-ExecutionPolicy', 'Bypass', '-STA', '-File', $launch
)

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

$streak = 0
$readyDeadline = (Get-Date).AddMinutes(8)
while ((Get-Date) -lt $readyDeadline) {
    Start-Sleep -Seconds 1
    $p = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if (-not $p) { throw 'larp exited' }
    $draws = 0
    if ($p.MainWindowTitle -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
        $draws = [int]$Matches[3]
    }
    Say ("waiting draws={0} title={1}" -f $draws, $p.MainWindowTitle)
    if ($draws -ge 1 -and $draws -lt 4000) {
        try { & $enter | Out-Null } catch { }
    }
    if ($draws -ge 4000) { $streak++ } else { $streak = 0 }
    if ($streak -ge 5) { break }
}
if ($streak -lt 5) { throw 'gameplay never ready' }

Say 'hold gameplay 25s so hot shaders bind'
Start-Sleep -Seconds 25
Stop-Larp

$found = @()
foreach ($h in $Want) {
    $hits = @(Get-ChildItem $save -File -ErrorAction SilentlyContinue | Where-Object { $_.Name -like "$h.*" })
    if ($hits.Count -gt 0) {
        Say ("GOT {0}: {1}" -f $h, (($hits | ForEach-Object Name) -join ', '))
        $found += $h
    } else {
        Say ("MISS {0}" -f $h)
    }
}
Say ("done found={0}/{1} dir={2}" -f $found.Count, $Want.Count, $save)
