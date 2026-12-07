# Starts the game with bin/larp.exe under the package root and waits for it to end. Started by
# series-x.cmd (the game sees an Xbox Series X) and series-s.cmd (which passes -SeriesS); both accept
# -Intro, which keeps the game's intro video.
#
# The game's folder is read from game-dir.txt (configure.cmd writes it), the frame-rate cap and the
# stream budget from options.ini, both in the package's folder, at each launch. The shader cache, the
# game's saves and settings, and the log stay there too: cache\, data\, logs\play.log (written anew at
# each launch). Explicit wait/watchdog experiments get separate logs. A pipeline timeout may skip
# a draw; it is opt-in and is not a bound on every pipeline or the whole frame.
param(
    [switch]$Intro,
    [switch]$SeriesS,
    [switch]$Diagnostics,
    [switch]$CardTimes,
    [ValidateSet('auto', 'mnk', 'xbox', 'playstation')][string]$InputProfile = 'auto',
    [ValidateRange(0, 1000)][int]$PipelineWaitMs = 0,
    [ValidateRange(0, 3600)][int]$StallSeconds,
    [switch]$ValidateOnly
)
$ErrorActionPreference = 'Stop'
$here = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$bin = Join-Path $here 'bin'

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path -LiteralPath $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content -LiteralPath $gameFile -Encoding UTF8 -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $title)) { throw "no game at ${title}: run configure.cmd again" }

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ frame_rate = 'default'; stream_budget = 'default' }
if (Test-Path -LiteralPath $ini) {
    foreach ($line in Get-Content -LiteralPath $ini -Encoding UTF8) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        # Shipped by FULL packages; the F10 settings loader owns this preference.
        # Accept it without forcing an environment override or rewriting the INI.
        if ($k -eq 'window_topmost' -and $v -in @('default', 'off', 'on')) { continue }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
if ($opt['frame_rate'] -notin 'default', 'unlimited' -and
        ($opt['frame_rate'] -notmatch '^[0-9]{1,4}$' -or [int]$opt['frame_rate'] -gt 1000)) {
    throw "${ini}: frame_rate is default, unlimited, or 0 to 1000, not $($opt['frame_rate'])"
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}

# Only these switches: none taken over from the shell this is started in.
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:LARP_CACHE_DIR = Join-Path $here 'cache'
$env:LARP_DATA_DIR = Join-Path $here 'data'
# Let F10/settings.ini control the cap unless the launcher explicitly overrides it.
if ($opt['frame_rate'] -ne 'default') { $env:LARP_FRAME_RATE = $opt['frame_rate'] }
$env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
$env:LARP_FSR_PATH = Join-Path $bin 'fsr'
$env:LARP_SHADER_REPLACE = Join-Path $bin 'shader-replace'
$env:LARP_DS_TRIGGERS = '1'
$env:LARP_PROMPTS = 'auto'
$env:LARP_TRAINER = '1'
switch ($InputProfile) {
    'mnk' {
        $env:LARP_CONTROLS = 'mnk'
        $env:LARP_CONTROLS_INI = Join-Path $here 'controls.ini'
        $env:LARP_PROMPTS = 'keys'
        $env:LARP_MOUSE_CAMERA = 'direct'
        $env:LARP_KEYBOARD_DRIVING = '1'
        $env:LARP_VEHICLE_AUTO_CENTER = '0'
    }
    'xbox' {
        $env:LARP_CONTROLS = 'pad'
        $env:LARP_PROMPTS = 'xbox'
        $env:LARP_KEYBOARD_DRIVING = '0'
    }
    'playstation' {
        $env:LARP_CONTROLS = 'pad'
        $env:LARP_PROMPTS = 'playstation'
        $env:LARP_KEYBOARD_DRIVING = '0'
    }
}
# Optional: uncomment to enable MFGUnlocker (DLSS FG on RTX 30-series) or HDR10 output:
# $env:LARP_MFG_UNLOCKER = '1'
# $env:LARP_HDR = '1'

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:LARP_CACHE_DIR, $env:LARP_DATA_DIR, $logs | Out-Null
$exe = Join-Path $bin 'larp.exe'
$log = Join-Path $logs 'play.log'
if ($Diagnostics) {
    $exe = Join-Path $bin 'larp-diagnostics.exe'
    # Set AFTER clearing inherited LARP_* switches above.
    $env:LARP_LOG = 'info,larp_gpu=debug,larp_hle::modules::dstorage=debug'
    $env:LARP_CARD_TIMES = '1'
    $env:LARP_STALL_S = '1'
    $log = Join-Path $logs ("stutter-{0}-{1}.log" -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'), $PID)
}
# Apply explicit switches after both the inherited-variable reset and diagnostics defaults.
# Zero disables the experimental budget (or the watchdog when explicitly supplied).
if ($CardTimes) {
    $env:LARP_CARD_TIMES = '1'
    # An inherited RUST_LOG=warn would suppress both frame and GPU reports.
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($PipelineWaitMs -gt 0) { $env:LARP_PIPELINE_WAIT_MS = [string]$PipelineWaitMs }
if ($PSBoundParameters.ContainsKey('StallSeconds')) { $env:LARP_STALL_S = [string]$StallSeconds }
if (-not $Diagnostics -and ($CardTimes -or $PSBoundParameters.ContainsKey('PipelineWaitMs') -or
        $PSBoundParameters.ContainsKey('StallSeconds'))) {
    $log = Join-Path $logs ("release-{0}-{1}.log" -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'), $PID)
}
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "missing executable: $exe" }
if ($ValidateOnly) {
    [pscustomobject]@{
        Executable = $exe; SHA256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
        Game = $title; Diagnostics = [bool]$Diagnostics; Log = $log
        Console = $(if ($SeriesS) { 'series-s' } else { 'series-x' })
        InputProfile = $InputProfile; Controls = $env:LARP_CONTROLS; Prompts = $env:LARP_PROMPTS
        FrameRate = $env:LARP_FRAME_RATE; StreamBudget = $opt['stream_budget']
        Cache = $env:LARP_CACHE_DIR; Data = $env:LARP_DATA_DIR
        Filter = $env:LARP_LOG; CardTimes = $env:LARP_CARD_TIMES; StallSeconds = $env:LARP_STALL_S
        PipelineWaitMs = $env:LARP_PIPELINE_WAIT_MS
    }
    return
}
@("Executable: $exe", "SHA256: $((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash)",
      "Game: $title", "Console: $(if ($SeriesS) { 'series-s' } else { 'series-x' })",
      "FrameRate: $($opt['frame_rate'])", "StreamBudget: $($opt['stream_budget'])",
      "LARP_LOG: $env:LARP_LOG", "LARP_CARD_TIMES: $env:LARP_CARD_TIMES",
      "LARP_STALL_S: $env:LARP_STALL_S", "LARP_PIPELINE_WAIT_MS: $env:LARP_PIPELINE_WAIT_MS",
      "PipelineWait: $(if ($PipelineWaitMs -gt 0) { "$PipelineWaitMs ms (experimental; may skip draws)" } else { 'default (no experimental budget)' })"
    ) | Set-Content -LiteralPath "$log.settings.txt" -Encoding UTF8
Set-Location -LiteralPath $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: $($opt['frame_rate']) frames a second, stream budget $($opt['stream_budget'])"
Write-Host "log:  $log"
if ($PipelineWaitMs -gt 0) { Write-Host "pipeline wait: $PipelineWaitMs ms (experimental; may skip draws)" }
$p = Start-Process -FilePath $exe -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.WaitForExit()
Get-Content -LiteralPath "$log.err" -Encoding UTF8 | Add-Content -LiteralPath $log -Encoding UTF8
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
