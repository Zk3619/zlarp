# Same-config sample of the installed zlarp exe and community v1.3.1-rc.1.
# series-x.cmd forces LARP_OPT_RECORD_PRIORITY=0 for both. No timing probes.
# The person at the machine enters the scene; this script only swaps builds,
# resolution, launch, and a 45s occupancy sample.
$ErrorActionPreference = 'Stop'
$root = 'F:\GTA.6.Recomp-InsaneRamZes\larp'
$bin = Join-Path $root 'bin'
$settings = Join-Path $root 'data\7952987A\settings.ini'
$log = Join-Path $root 'logs\play.log'
$probe = 'E:\Sources\gta6\larp\zlarp\tools\perf-probe\Sample-Resources.ps1'
$ours = Join-Path $bin 'backup-before-community-131-20261210-005130'
$community = 'C:\Users\ZKingZ\AppData\Local\Temp\larp-v1.3.1-rc.1\Larp'
$status = Join-Path $root 'performance-evidence\matched-sample-status.txt'
New-Item -ItemType Directory -Force -Path (Split-Path $status) | Out-Null
Set-Content -LiteralPath $status -Encoding utf8 -Value ''

function Say([string]$Message) {
    $line = '{0} {1}' -f (Get-Date -Format 'HH:mm:ss'), $Message
    Add-Content -LiteralPath $status -Encoding utf8 -Value $line
    Write-Host $line
}

function Set-Resolution([string]$Resolution) {
    $text = [IO.File]::ReadAllText($settings)
    if ($text -notmatch '(?m)^resolution = ') { throw 'resolution line not found' }
    $next = [regex]::Replace($text, '(?m)^resolution = .*$', "resolution = $Resolution")
    if ($next -ne $text) { [IO.File]::WriteAllText($settings, $next) }
    Say "resolution set to $Resolution"
}

function Stop-Larp {
    $procs = @(Get-Process -Name larp -ErrorAction SilentlyContinue)
    if ($procs.Count -eq 0) { return }
    foreach ($p in $procs) { [void]$p.CloseMainWindow() }
    $deadline = (Get-Date).AddSeconds(20)
    while ((Get-Process -Name larp -ErrorAction SilentlyContinue) -and (Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 1
    }
    Get-Process -Name larp -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 2
    Say 'larp stopped'
}

function Start-Larp {
    Start-Process -FilePath (Join-Path $root 'series-x.cmd') -WorkingDirectory $root
    $deadline = (Get-Date).AddSeconds(120)
    $proc = $null
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds 2
        $proc = Get-Process -Name larp -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending | Select-Object -First 1
        if ($proc) { break }
    }
    if (-not $proc) { throw 'larp did not start' }
    Say ("larp pid {0}" -f $proc.Id)
    return [int]$proc.Id
}

function Install-Tree([string]$Source) {
    Stop-Larp
    $exe = Join-Path $Source 'larp.exe'
    if (-not (Test-Path -LiteralPath $exe)) { $exe = Join-Path $Source 'bin\larp.exe' }
    $shaders = Join-Path $Source 'shader-replace'
    if (-not (Test-Path -LiteralPath $shaders)) { $shaders = Join-Path $Source 'bin\shader-replace' }
    Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
    if (Test-Path -LiteralPath (Join-Path $Source 'larp.pdb')) {
        Copy-Item -LiteralPath (Join-Path $Source 'larp.pdb') -Destination (Join-Path $bin 'larp.pdb') -Force
    }
    Remove-Item -LiteralPath (Join-Path $bin 'shader-replace') -Recurse -Force
    Copy-Item -LiteralPath $shaders -Destination (Join-Path $bin 'shader-replace') -Recurse -Force
    $hash = (Get-FileHash (Join-Path $bin 'larp.exe') -Algorithm SHA256).Hash
    Say ("installed {0}" -f $hash)
}

function Get-Frame([int]$ProcessId) {
    $proc = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if (-not $proc) { return $null }
    $title = $proc.MainWindowTitle
    $frame = [ordered]@{ fps = ''; ms = ''; draws = 0; title = $title }
    if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
        $frame.fps = $Matches[1]
        $frame.ms = $Matches[2]
        $frame.draws = [int]$Matches[3]
    }
    return [pscustomobject]$frame
}

function Wait-Gameplay([int]$ProcessId, [int]$Minutes) {
    $deadline = (Get-Date).AddMinutes($Minutes)
    $streak = 0
    $lastDraws = -1
    while ((Get-Date) -lt $deadline) {
        $frame = Get-Frame $ProcessId
        if (-not $frame) { throw 'larp exited before gameplay' }
        if ($frame.draws -ge 1500) {
            $streak++
            Say ("gameplay {0} fps {1} ms draws {2} streak {3}" -f $frame.fps, $frame.ms, $frame.draws, $streak)
            if ($streak -ge 8) { return }
        } else {
            if ($streak -gt 0) { Say 'gameplay streak reset' }
            $streak = 0
            if ($frame.draws -ne $lastDraws) {
                Say ("waiting draws={0} title={1}" -f $frame.draws, $frame.title)
                $lastDraws = $frame.draws
            }
        }
        Start-Sleep -Seconds 1
    }
    throw "timed out waiting for gameplay (pid $ProcessId)"
}

function Sample-Run([string]$Prefix, [string]$Tag, [int]$ProcessId) {
    $out = Join-Path $root ("performance-evidence\{0}-{1}-{2}" -f $Prefix, $Tag, (Get-Date -Format 'yyyyMMdd-HHmmss'))
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    $titles = Join-Path $out 'window-title.csv'
    'utc,fps,ms,draws,title' | Set-Content -LiteralPath $titles -Encoding utf8
    $job = Start-Job -ScriptBlock {
        param($ProcessId, $Titles, $Seconds)
        $end = (Get-Date).AddSeconds($Seconds)
        while ((Get-Date) -lt $end) {
            $proc = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
            $title = if ($proc) { $proc.MainWindowTitle } else { '' }
            $fps = ''; $ms = ''; $draws = ''
            if ($title -match '(\d+) fps ([\d.]+) ms/frame (\d+) draws/frame') {
                $fps = $Matches[1]; $ms = $Matches[2]; $draws = $Matches[3]
            }
            $safe = $title -replace '"', '""'
            Add-Content -LiteralPath $Titles -Encoding utf8 -Value ('{0},{1},{2},{3},"{4}"' -f ([DateTime]::UtcNow.ToString('o')), $fps, $ms, $draws, $safe)
            Start-Sleep -Seconds 1
        }
    } -ArgumentList $ProcessId, $titles, 45
    try {
        & $probe -ProcessId $ProcessId -OutDir $out -Seconds 45 -Tag $Tag | Out-Null
        Say "resources ok $out"
    } catch {
        Say ("resources failed: {0}" -f $_.Exception.Message)
    }
    Wait-Job $job | Out-Null
    Receive-Job $job -ErrorAction SilentlyContinue | Out-Null
    Remove-Job $job -Force
    return $out
}

function Save-Log([string]$Out) {
    if (Test-Path -LiteralPath $log) { Copy-Item -LiteralPath $log -Destination (Join-Path $Out 'play.log') -Force }
    if (Test-Path -LiteralPath "$log.settings.txt") {
        Copy-Item -LiteralPath "$log.settings.txt" -Destination (Join-Path $Out 'play.log.settings.txt') -Force
    }
    Copy-Item -LiteralPath $settings -Destination (Join-Path $Out 'settings.ini') -Force
}

function Sample-Build([string]$Name, [string]$Source) {
    Say "begin build $Name"
    Install-Tree $Source
    foreach ($run in @(
            @{ Tag = '4k'; Resolution = '3840x2160' },
            @{ Tag = '2k'; Resolution = '2560x1440' },
            @{ Tag = '1k'; Resolution = '1920x1080' }
        )) {
        Say ("begin {0} {1}" -f $Name, $run.Tag)
        Set-Resolution $run.Resolution
        $procId = Start-Larp
        Wait-Gameplay $procId 25
        $out = Sample-Run $Name $run.Tag $procId
        Stop-Larp
        Save-Log $out
        Say ("saved {0}" -f $out)
    }
}

Say 'matched sample start'
try {
    Sample-Build 'matched-zlarp' $ours
    Sample-Build 'matched-community' $community
} finally {
    Install-Tree $ours
    Set-Resolution '3840x2160'
    $launch = Join-Path $root 'scripts\runtime\launch.ps1'
    $text = [IO.File]::ReadAllText($launch)
    $text = $text.Replace("# matched-sample-record-priority-off`r`n`$env:LARP_OPT_RECORD_PRIORITY = '0'`r`n", '')
    $text = $text.Replace("# matched-sample-record-priority-off`n`$env:LARP_OPT_RECORD_PRIORITY = '0'`n", '')
    [IO.File]::WriteAllText($launch, $text)
    Say 'restored zlarp exe and removed the priority override'
    $final = Start-Larp
    Say ("left running at 3840x2160 pid {0}" -f $final)
}
Say 'matched sample done'
