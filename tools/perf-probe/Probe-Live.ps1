# Orchestrate a subdivided performance probe evidence pack.
# Matches the historical target/diagnostic-tools layout and hotspot-mining §6 checklist.
#
# Typical flow (game already running with the matching probe switches):
#   .\tools\perf-probe\Probe-Live.ps1 -ProcessId 11188 -LogPath D:\Larp\logs\release-....log `
#     -ResourcesSeconds 30 -StackRounds 64 -TopThreads 3
#
# Offline only:
#   .\tools\perf-probe\Probe-Live.ps1 -AnalyzeOnly -LogPath .\play.log -StacksPath .\stacks.txt
[CmdletBinding()]
param(
    [int]$ProcessId = 0,
    [string]$ProcessName = 'larp',
    [string]$LogPath,
    [string]$StacksPath,
    [string]$ResourcesPath,
    [string]$OutRoot,
    [string]$Tag,
    [ValidateRange(0, 3600)][int]$ResourcesSeconds = 30,
    [ValidateRange(0, 500)][int]$StackRounds = 32,
    [ValidateRange(1, 32)][int]$TopThreads = 3,
    [string]$Start,
    [string]$End,
    [switch]$AnalyzeOnly,
    [switch]$SkipResources,
    [switch]$SkipStacks,
    [switch]$SkipAnalyze
)

$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$repo = [IO.Path]::GetFullPath((Join-Path $here '..\..'))

if (-not $OutRoot) {
    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
    if (-not $Tag) { $Tag = 'ordinary' }
    $OutRoot = Join-Path $repo ("target\diagnostic-tools\fps-{0}-{1}" -f $stamp, $Tag)
}
New-Item -ItemType Directory -Force -Path $OutRoot | Out-Null
if (-not $Tag) { $Tag = Split-Path -Leaf $OutRoot }

$receipt = [ordered]@{
    schema = 'larp-perf-probe-receipt@1'
    tag = $Tag
    utc = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    out_dir = $OutRoot
    limits = @(
        'Timing-on and stack-sampling intervals are excluded from FPS comparisons.',
        'Inclusive sampled CPU scopes and overlapping GPU marks must not be summed into frame latency.',
        'Stack hit counts are not CPU percentages.'
    )
    checklist_doc = 'docs/performance-hotspot-mining-2026-12-08.zh-CN.md §6'
    workflow_doc = 'docs/performance-and-stutter.zh.md'
    artifacts = @{}
}

function Resolve-Pid {
    if ($ProcessId -gt 0) { return $ProcessId }
    $found = @(Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Sort-Object StartTime -Descending)
    if ($found.Count -eq 0) { return 0 }
    return [int]$found[0].Id
}

if (-not $AnalyzeOnly) {
    $pidResolved = Resolve-Pid
    $receipt.pid = $pidResolved
    if ($pidResolved -le 0 -and (-not $SkipResources -or -not $SkipStacks)) {
        throw "No process. Pass -ProcessId or start $ProcessName, or use -AnalyzeOnly."
    }

    if (-not $SkipResources -and $ResourcesSeconds -gt 0 -and $pidResolved -gt 0) {
        Write-Host "Sampling occupancy (CPU/mem/GPU/VRAM) pid=$pidResolved for ${ResourcesSeconds}s ..."
        & (Join-Path $here 'Sample-Resources.ps1') -ProcessId $pidResolved -OutDir $OutRoot `
            -Seconds $ResourcesSeconds -Tag $Tag | ForEach-Object { Write-Host $_ }
        $receipt.artifacts.resources_csv = Join-Path $OutRoot 'phase-sample.csv'
        $receipt.artifacts.resources_summary = Join-Path $OutRoot 'phase-summary.txt'
        $ResourcesPath = Join-Path $OutRoot ("{0}.resources.json" -f $Tag)
        $receipt.artifacts.resources_json = $ResourcesPath
    }

    if (-not $SkipStacks -and $StackRounds -gt 0 -and $pidResolved -gt 0) {
        $stacksOut = Join-Path $OutRoot ("{0}-stacks.txt" -f $Tag)
        Write-Host "Sampling stacks pid=$pidResolved rounds=$StackRounds top=$TopThreads (exclude from FPS) ..."
        & (Join-Path $here 'Sample-Stacks.ps1') -ProcessId $pidResolved -OutPath $stacksOut `
            -Rounds $StackRounds -TopThreads $TopThreads -Tag $Tag | ForEach-Object { Write-Host $_ }
        $StacksPath = $stacksOut
        $receipt.artifacts.stacks = $stacksOut
    }
}

if ($LogPath) {
    if (-not (Test-Path -LiteralPath $LogPath)) { throw "log not found: $LogPath" }
    $srcLog = [IO.Path]::GetFullPath($LogPath)
    $destLog = Join-Path $OutRoot ([IO.Path]::GetFileName($srcLog))
    if ($srcLog -ne [IO.Path]::GetFullPath($destLog)) {
        Copy-Item -LiteralPath $srcLog -Destination $destLog -Force
    }
    $receipt.artifacts.log = $destLog
    $LogPath = $destLog

    # Copy matching settings sidecar when present.
    $srcSidecar = [IO.Path]::ChangeExtension($srcLog, '.settings.txt')
    if ($srcSidecar -and (Test-Path -LiteralPath $srcSidecar)) {
        $destSidecar = Join-Path $OutRoot ([IO.Path]::GetFileName($srcSidecar))
        Copy-Item -LiteralPath $srcSidecar -Destination $destSidecar -Force
        $receipt.artifacts.settings = $destSidecar
    }
}

if (-not $SkipAnalyze) {
    if (-not $LogPath) {
        Write-Warning 'No -LogPath; skipping analyze.py. Pass a play/release log for frame/CPU/GPU subdivision.'
    } else {
        $py = Get-Command python -ErrorAction SilentlyContinue
        if (-not $py) { throw 'python not on PATH (need 3.10+ for analyze.py)' }
        $stem = Join-Path $OutRoot ("cpu-gpu-attribution-{0}" -f $(if ($receipt.pid) { $receipt.pid } else { $Tag }))
        $analyzeArgs = @(
            '-X', 'utf8', (Join-Path $here 'analyze.py'),
            $LogPath, $stem
        )
        if ($Start) { $analyzeArgs += @('--start', $Start) }
        if ($End) { $analyzeArgs += @('--end', $End) }
        if ($StacksPath -and (Test-Path -LiteralPath $StacksPath)) {
            $analyzeArgs += @('--stacks', $StacksPath)
            $receipt.artifacts.stacks = $StacksPath
        }
        if (-not $ResourcesPath) {
            $guessJson = Join-Path $OutRoot ("{0}.resources.json" -f $Tag)
            $guessCsv = Join-Path $OutRoot 'phase-sample.csv'
            if (Test-Path -LiteralPath $guessJson) { $ResourcesPath = $guessJson }
            elseif (Test-Path -LiteralPath $guessCsv) { $ResourcesPath = $guessCsv }
        }
        if ($ResourcesPath -and (Test-Path -LiteralPath $ResourcesPath)) {
            $analyzeArgs += @('--resources', $ResourcesPath)
            $receipt.artifacts.resources = $ResourcesPath
        }
        $analyzeArgs += @('--tag', $Tag)
        Write-Host "Analyzing log → $stem.*"
        & python @analyzeArgs
        if ($LASTEXITCODE -ne 0) { throw "analyze.py failed with exit $LASTEXITCODE" }
        $receipt.artifacts.attribution = "$stem.attribution.json"
        $receipt.artifacts.summary_md = "$stem.summary.md"
        $receipt.artifacts.frames_csv = "$stem.frames.csv"
        $receipt.artifacts.cpu_phases_csv = "$stem.cpu-phases.csv"
        $receipt.artifacts.gpu_kinds_csv = "$stem.gpu-kinds.csv"
    }
}

$receiptPath = Join-Path $OutRoot 'probe-receipt.json'
($receipt | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath $receiptPath -Encoding utf8
Write-Output $OutRoot
Write-Output $receiptPath
