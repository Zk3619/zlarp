# Starts the game with bin/larp.exe under the package root and waits for it to end. Started by
# series-x.cmd (the game sees an Xbox Series X) and series-s.cmd (which passes -SeriesS); both accept
# -Intro, which keeps the game's intro video.
#
# The game's folder is read from game-dir.txt (configure.cmd writes it), and the stream budget from
# options.ini, both in the package's folder, at each launch. F10 controls the frame-rate cap. The shader cache, the
# game's saves and settings, and the log stay there too: cache\, data\, logs\play.log (written anew at
# each launch). Explicit wait/watchdog experiments get separate logs. A pipeline timeout may skip
# a draw; it is opt-in and is not a bound on every pipeline or the whole frame.
param(
    [switch]$Intro,
    [switch]$SeriesS,
    [switch]$Diagnostics,
    [switch]$DescriptorEager,
    [switch]$CardTimes,
    [switch]$CardStages,
    [switch]$CardScopes,
    [switch]$CardComputeScopes,
    [switch]$CpuTimes,
    [switch]$PresentTimes,
    # Picture-safe frame waits (Sleep / kernel waits; no GPU timestamps).
    [switch]$FrameWaits,
    # Opt-in short poll before title WaitForSingleObject (µs, capped 200).
    [ValidateRange(0, 200)][int]$WaitSpinUs = 0,
    # §10.6 diagnostic ceiling: skip host bind/prepare (picture invalid).
    [switch]$CeilingSkipBind,
    # §10.6 bind tax: declare buffer UAV writes once per list refresh epoch.
    [switch]$SteadyUav,
    # §10.6 bind tax: reuse close-filled CBV dynamic slots within a list part.
    [switch]$CbvReuse,
    # §10.6: bind-memo skip withdrawn (picture bugs). Count-only hit-rate probe.
    [switch]$BindMemoCount,
    # §10.6: force recording threads to HIGHEST (now default-on via unset env).
    [switch]$RecordPriority,
    # §10.6: spin ~50µs on heapfeed FEED before blocking.
    [switch]$FeedSpin,
    # §10.6 bind tax: per-list find_in_list copy memo (now default-on via unset env).
    [switch]$CopyMemo,
    # §10.6 bind tax: per-stand table snapshot reuse across build and TableRead.
    [switch]$TableSnapshotReuse,
    # §10.6 bind tax: transient plain slot read + exact prior View/Refused carry.
    [switch]$ExactPriorCarry,
    # §10.6 bind tax: list-part stable descriptor translation reuse.
    [switch]$StableDesc,
    # §10.6: skip repeat input used_by while VB/IB stand and bufobj::opened is still.
    [switch]$PrepareIo,
    # Split large late submit_cut batches (sendprep; now default-on via unset env).
    [switch]$SendPrep,
    # A/B: sendprep closed-prefix group count (2..4). 0 = leave unset (default 2 in code).
    # Needed because this script clears inherited LARP_* before start.
    [ValidateSet(0, 2, 3, 4)][int]$SendPrepParts = 0,
    # A/B: sendprep held Run split. '' = code default (on); '0'/'off' or '1'/'on'.
    [ValidateSet('', '0', '1', 'off', 'on')][string]$SendPrepHeld = '',
    # A/B: identity AS on mesh PSOs (LARP_OPT_MESH_AMP_EMPTY). '' = code default (off).
    [ValidateSet('', '0', '1', 'off', 'on')][string]$MeshAmpEmpty = '',
    # Upstream #2733 host thread priority tiers; default off (A/B first).
    [switch]$ThreadPriority,
    # Skip pipelines for these 16-hex shader hashes (LARP_LEAVE_OUT). Diagnostic; picture invalid.
    [string]$LeaveOut = '',
    # Descriptor slot lock stripes: 0=64, 1=≤1024 hashed, 2=≤16384 hashed.
    [ValidateSet(0, 1, 2)][int]$DescriptorStripes = 0,
    # Explicit pacing experiment; ordinary launches keep the driver default.
    [ValidateSet(0, 1)][int]$ReflexSleep,
    # Device-local driver experiment; Windows Developer Mode is required.
    [switch]$DisableDriverBackgroundWork,
    # Recording workers only. F10 -> Untested controls async compute separately;
    # its startup capacity check rejects unsafe extended-context combinations.
    [ValidateRange(5, 8)][int]$RecordingThreads,
    [ValidateSet('auto', 'mnk', 'xbox', 'playstation')][string]$InputProfile = 'auto',
    [ValidateRange(0, 1000)][int]$PipelineWaitMs = 0,
    [ValidateRange(0, 3600)][int]$StallSeconds,
    # Explicitly inherit all LARP_* values from the launching shell; command-line
    # switches below take precedence, while package-owned paths remain fixed.
    [switch]$InheritLarpEnvironment,
    [switch]$ValidateOnly
)
$ErrorActionPreference = 'Stop'
function file_hash([string]$path) {
    $get = Get-Command Get-FileHash -ErrorAction SilentlyContinue
    if ($null -ne $get) {
        return (& $get -LiteralPath $path -Algorithm SHA256).Hash
    }
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        return ([System.BitConverter]::ToString($sha.ComputeHash([System.IO.File]::ReadAllBytes($path)))).Replace('-', '')
    }
    finally { $sha.Dispose() }
}
$here = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$bin = Join-Path $here 'bin'

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path -LiteralPath $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content -LiteralPath $gameFile -Encoding UTF8 -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $title)) { throw "no game at ${title}: run configure.cmd again" }

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ stream_budget = 'default' }
if (Test-Path -LiteralPath $ini) {
    foreach ($line in Get-Content -LiteralPath $ini -Encoding UTF8) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        # UPDATE preserves old options.ini files, including the former default of 60.
        # Accept this retired key without turning it into an environment override.
        if ($k -eq 'frame_rate' -and $null -ne $v) { continue }
        # Shipped by FULL packages; the F10 settings loader owns this preference.
        # Accept it without forcing an environment override or rewriting the INI.
        if ($k -in @('window_topmost', 'block_ime') -and $v -in @('default', 'off', 'on')) { continue }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}

# Keep the default isolated so stale experiment variables cannot affect ordinary
# runs. Opt-in inheritance supports the full LARP_* surface without adding one
# launcher parameter for every runtime variable.
$inheritedLarp = @{}
if ($InheritLarpEnvironment) {
    Get-ChildItem env:LARP_* | Where-Object Name -ne 'LARP_FRAME_RATE' |
        ForEach-Object { $inheritedLarp[$_.Name] = $_.Value }
}
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
$inheritedLarp.GetEnumerator() | ForEach-Object { Set-Item "env:$($_.Key)" $_.Value }
$env:LARP_CACHE_DIR = Join-Path $here 'cache'
$env:LARP_DATA_DIR = Join-Path $here 'data'
# F10/settings.ini owns the frame-rate cap, including in inheritance mode.
$env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
$env:LARP_FSR_PATH = Join-Path $bin 'fsr'
$env:LARP_SHADER_REPLACE = Join-Path $bin 'shader-replace'
if (-not $env:LARP_DS_TRIGGERS) { $env:LARP_DS_TRIGGERS = '1' }
if (-not $env:LARP_PROMPTS) { $env:LARP_PROMPTS = 'auto' }
if (-not $env:LARP_TRAINER) { $env:LARP_TRAINER = '1' }
if ($DescriptorEager) { $env:LARP_DESCRIPTOR_EAGER = '1' }
if ($CeilingSkipBind) {
    # After clearing inherited LARP_*: picture-invalid ceiling for bind-tax bound (§10.6).
    $env:LARP_CEILING_SKIP_BIND = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($SteadyUav) {
    $env:LARP_OPT_STEADY_UAV = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($CbvReuse) {
    $env:LARP_OPT_CBV_REUSE = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($BindMemoCount) {
    $env:LARP_OPT_BIND_MEMO = 'count'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($RecordPriority) {
    $env:LARP_OPT_RECORD_PRIORITY = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($FeedSpin) {
    $env:LARP_OPT_FEED_SPIN = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($CopyMemo) {
    $env:LARP_OPT_COPY_MEMO = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($TableSnapshotReuse) {
    $env:LARP_OPT_TABLE_SNAPSHOT_REUSE = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($ExactPriorCarry) {
    $env:LARP_OPT_EXACT_PRIOR_CARRY = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($StableDesc) {
    $env:LARP_OPT_STABLE_DESC = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($PrepareIo) {
    $env:LARP_OPT_PREPARE_IO = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($SendPrep) {
    $env:LARP_OPT_SENDPREP = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($SendPrepParts -ge 2) {
    $env:LARP_OPT_SENDPREP_PARTS = [string]$SendPrepParts
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($SendPrepHeld -ne '') {
    $env:LARP_OPT_SENDPREP_HELD = $SendPrepHeld
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($MeshAmpEmpty -ne '') {
    $env:LARP_OPT_MESH_AMP_EMPTY = $MeshAmpEmpty
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($ThreadPriority) {
    $env:LARP_OPT_THREAD_PRIORITY = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($LeaveOut) {
    $env:LARP_LEAVE_OUT = $LeaveOut.Trim()
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($PSBoundParameters.ContainsKey('DescriptorStripes') -and $DescriptorStripes -gt 0) {
    $env:LARP_DESCRIPTOR_STRIPES = [string]$DescriptorStripes
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($PSBoundParameters.ContainsKey('ReflexSleep')) { $env:LARP_REFLEX_SLEEP = [string]$ReflexSleep }
if ($DisableDriverBackgroundWork) { $env:LARP_D3D12_BACKGROUND_WORK = 'off' }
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
if ($CardTimes -or $CardStages -or $CardScopes -or $CardComputeScopes) {
    $env:LARP_CARD_TIMES = $(if ($CardComputeScopes) { 'scopes-compute' } elseif ($CardScopes) { 'scopes' } elseif ($CardStages) { 'stages' } else { '1' })
    # An inherited RUST_LOG=warn would suppress both frame and GPU reports.
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($CpuTimes) {
    $env:LARP_CPU_TIMES = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($PresentTimes) {
    $env:LARP_PRESENT_TIMES = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($FrameWaits) {
    $env:LARP_FRAME_WAITS = '1'
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($WaitSpinUs -gt 0) {
    $env:LARP_WAIT_SPIN_US = [string]$WaitSpinUs
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if ($PipelineWaitMs -gt 0) { $env:LARP_PIPELINE_WAIT_MS = [string]$PipelineWaitMs }
if ($PSBoundParameters.ContainsKey('StallSeconds')) { $env:LARP_STALL_S = [string]$StallSeconds }
if ($PSBoundParameters.ContainsKey('RecordingThreads')) {
    $env:LARP_SUBRENDER_WORKERS = [string]$RecordingThreads
    # Keep frame reports visible without enabling GPU timestamps or diagnostics.
    if (-not $Diagnostics) { $env:LARP_LOG = 'info' }
}
if (-not $Diagnostics -and ($CardTimes -or $CardStages -or $CardScopes -or $CardComputeScopes -or $CpuTimes -or $PresentTimes -or $FrameWaits -or ($WaitSpinUs -gt 0) -or $CeilingSkipBind -or $SteadyUav -or $CbvReuse -or $BindMemoCount -or $RecordPriority -or $FeedSpin -or $CopyMemo -or $TableSnapshotReuse -or $ExactPriorCarry -or $StableDesc -or $PrepareIo -or $SendPrep -or ($SendPrepParts -ge 2) -or ($SendPrepHeld -ne '') -or ($MeshAmpEmpty -ne '') -or $ThreadPriority -or $LeaveOut -or ($DescriptorStripes -gt 0) -or $PSBoundParameters.ContainsKey('PipelineWaitMs') -or
        $PSBoundParameters.ContainsKey('StallSeconds') -or $PSBoundParameters.ContainsKey('RecordingThreads') -or $PSBoundParameters.ContainsKey('ReflexSleep') -or $DisableDriverBackgroundWork)) {
    $log = Join-Path $logs ("release-{0}-{1}.log" -f (Get-Date -Format 'yyyyMMdd-HHmmss-fff'), $PID)
}
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "missing executable: $exe" }
if ($ValidateOnly) {
    [pscustomobject]@{
        Executable = $exe; SHA256 = (file_hash $exe)
        Game = $title; Diagnostics = [bool]$Diagnostics; Log = $log
        Console = $(if ($SeriesS) { 'series-s' } else { 'series-x' })
        InputProfile = $InputProfile; Controls = $env:LARP_CONTROLS; Prompts = $env:LARP_PROMPTS
        FrameRate = $env:LARP_FRAME_RATE; StreamBudget = $opt['stream_budget']
        Cache = $env:LARP_CACHE_DIR; Data = $env:LARP_DATA_DIR
        Filter = $env:LARP_LOG; CardTimes = $env:LARP_CARD_TIMES; StallSeconds = $env:LARP_STALL_S
        CpuTimes = $env:LARP_CPU_TIMES
        PresentTimes = $env:LARP_PRESENT_TIMES
        FrameWaits = $env:LARP_FRAME_WAITS
        WaitSpinUs = $env:LARP_WAIT_SPIN_US
        PipelineWaitMs = $env:LARP_PIPELINE_WAIT_MS
        RecordingThreads = $env:LARP_SUBRENDER_WORKERS
        DescriptorEager = [bool]$DescriptorEager
        ReflexSleep = $env:LARP_REFLEX_SLEEP
        DriverBackgroundWork = $env:LARP_D3D12_BACKGROUND_WORK
        DispatchProfile = $env:LARP_DISPATCH_PROFILE
        InheritLarpEnvironment = [bool]$InheritLarpEnvironment
    }
    return
}
@("Executable: $exe", "SHA256: $(file_hash $exe)",
      "Game: $title", "Console: $(if ($SeriesS) { 'series-s' } else { 'series-x' })",
      'FrameRate: F10 saved settings (default: unlimited)', "LARP_FRAME_RATE: $env:LARP_FRAME_RATE",
      "StreamBudget: $($opt['stream_budget'])",
      "LARP_LOG: $env:LARP_LOG", "LARP_CARD_TIMES: $env:LARP_CARD_TIMES",
      "LARP_CPU_TIMES: $env:LARP_CPU_TIMES",
      "LARP_PRESENT_TIMES: $env:LARP_PRESENT_TIMES",
      "LARP_FRAME_WAITS: $env:LARP_FRAME_WAITS",
      "LARP_WAIT_SPIN_US: $env:LARP_WAIT_SPIN_US",
      "LARP_STALL_S: $env:LARP_STALL_S", "LARP_PIPELINE_WAIT_MS: $env:LARP_PIPELINE_WAIT_MS",
      "LARP_SUBRENDER_WORKERS: $env:LARP_SUBRENDER_WORKERS",
      "LARP_DESCRIPTOR_EAGER: $env:LARP_DESCRIPTOR_EAGER",
      "LARP_REFLEX_SLEEP: $env:LARP_REFLEX_SLEEP",
      "LARP_D3D12_BACKGROUND_WORK: $env:LARP_D3D12_BACKGROUND_WORK",
      "LARP_DISPATCH_PROFILE: $env:LARP_DISPATCH_PROFILE",
      "LARP_ENVIRONMENT_INHERITED: $([bool]$InheritLarpEnvironment)",
      "PipelineWait: $(if ($PipelineWaitMs -gt 0) { "$PipelineWaitMs ms (experimental; may skip draws)" } else { 'default (no experimental budget)' })"
    ) | Set-Content -LiteralPath "$log.settings.txt" -Encoding UTF8
Set-Location -LiteralPath $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host 'frame rate: F10 saved settings (default: unlimited)'
Write-Host "options.ini: stream budget $($opt['stream_budget'])"
Write-Host "log:  $log"
if ($PipelineWaitMs -gt 0) { Write-Host "pipeline wait: $PipelineWaitMs ms (experimental; may skip draws)" }
if ($RecordingThreads -eq 5) {
    Write-Host 'recording threads: original five; async compute follows the saved F10 startup choice'
}
$p = Start-Process -FilePath $exe -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.WaitForExit()
$code = $p.ExitCode
# RedirectStandardOutput keeps play.log open until the Process object is
# disposed; Add-Content then fails with "正由另一进程使用".
$p.Dispose()
$p = $null
[GC]::Collect()
[GC]::WaitForPendingFinalizers()
$errPath = "$log.err"
if (Test-Path -LiteralPath $errPath) {
    $merged = $false
    foreach ($delayMs in 0, 50, 100, 250, 500) {
        if ($delayMs -gt 0) { Start-Sleep -Milliseconds $delayMs }
        try {
            Get-Content -LiteralPath $errPath -Encoding UTF8 -ErrorAction Stop |
                Add-Content -LiteralPath $log -Encoding UTF8 -ErrorAction Stop
            $merged = $true
            break
        } catch {
            # play.log still locked; retry
        }
    }
    if (-not $merged) {
        Write-Host "warning: could not append stderr to $log (file still locked); left at $errPath"
    } else {
        Remove-Item -LiteralPath $errPath -Force -ErrorAction SilentlyContinue
    }
}
Write-Host "exit $code"
exit $code
