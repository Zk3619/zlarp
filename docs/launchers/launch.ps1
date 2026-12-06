# Starts the game with the program in this folder, in its window, and waits for it to end. Started by
# series-x.cmd (the game sees an Xbox Series X) and series-s.cmd (which passes -SeriesS); both hand on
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
    [ValidateRange(0, 1000)][int]$PipelineWaitMs = 0,
    [ValidateRange(0, 3600)][int]$StallSeconds,
    [switch]$ValidateOnly
)
$ErrorActionPreference = 'Stop'
$bin = $PSScriptRoot
$here = Split-Path -Parent $bin

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content $gameFile -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path $title)) { throw "no game at ${title}: run configure.cmd again" }

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ frame_rate = '60'; stream_budget = 'default' }
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
if ($opt['frame_rate'] -notin '30', '40', '60') {
    throw "${ini}: frame_rate is 30, 40 or 60, not $($opt['frame_rate'])"
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}

# Only these switches: none taken over from the shell this is started in.
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:LARP_CACHE_DIR = Join-Path $here 'cache'
$env:LARP_DATA_DIR = Join-Path $here 'data'
$env:LARP_FRAME_RATE = $opt['frame_rate']
$env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
$env:LARP_FSR_PATH = Join-Path $bin 'fsr'
$env:LARP_DS_TRIGGERS = '1'
$env:LARP_PROMPTS = 'auto'
$env:LARP_TRAINER = '1'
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
Set-Location $here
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
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
