# Passive occupancy probe: CPU, system/process memory, GPU engines, VRAM.
# Writes phase-sample.csv, phase-summary.txt, <tag>.resources.json under -OutDir.
# Does not suspend threads. Safe beside ordinary FPS windows.
# Ledgers stay separate: working set, private commit, dedicated VRAM, shared GPU.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][int]$ProcessId,
    [Parameter(Mandatory = $true)][string]$OutDir,
    [ValidateRange(1, 3600)][int]$Seconds = 30,
    [ValidateRange(100, 10000)][int]$IntervalMs = 500,
    [string]$Tag = 'resources'
)

$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$proc = Get-Process -Id $ProcessId -ErrorAction Stop
$logical = [Math]::Max([int]$env:NUMBER_OF_PROCESSORS, [Environment]::ProcessorCount)
if ($logical -lt 1) { $logical = 1 }

$csvPath = Join-Path $OutDir 'phase-sample.csv'
$summaryPath = Join-Path $OutDir 'phase-summary.txt'
$metaPath = Join-Path $OutDir ("{0}.resources.json" -f $Tag)

function Get-CounterPaths([string]$SetName, [scriptblock]$Filter) {
    try {
        $set = Get-Counter -ListSet $SetName -ErrorAction Stop
        return @($set.PathsWithInstances | Where-Object { & $Filter $_ })
    } catch {
        return @()
    }
}

# Per-process GPU engine utilization, keyed by engtype_*.
$gpuEnginePaths = Get-CounterPaths 'GPU Engine' {
    param($p) $p -match "pid_${ProcessId}_" -and $p -match 'Utilization Percentage'
}
# Process VRAM / GPU memory.
$gpuMemPaths = Get-CounterPaths 'GPU Process Memory' {
    param($p) $p -match "pid_${ProcessId}_" -and $p -match '\\(Dedicated Usage|Shared Usage|Local Usage|Total Committed)$'
}
# Adapter-wide VRAM (context; not process-private).
$adapterMemPaths = Get-CounterPaths 'GPU Adapter Memory' {
    param($p) $p -match '\\(Dedicated Usage|Shared Usage|Total Committed)$'
}
# System memory pressure.
$systemMemPaths = @(
    '\Memory\Available Bytes',
    '\Memory\Committed Bytes',
    '\Memory\Commit Limit'
)

$allCounters = @($gpuEnginePaths + $gpuMemPaths + $adapterMemPaths + $systemMemPaths | Select-Object -Unique)

$header = @(
    'utc', 'elapsed_s',
    'cpu_cores_equiv', 'cpu_pct_of_logical', 'logical_processors',
    'ws_mb', 'private_mb', 'virtual_mb',
    'sys_available_mb', 'sys_commit_mb', 'sys_commit_limit_mb', 'sys_commit_pct',
    'gpu_3d_util', 'gpu_copy_util', 'gpu_compute_util', 'gpu_video_util', 'gpu_other_util', 'gpu_engine_samples',
    'vram_dedicated_mb', 'vram_shared_mb', 'vram_local_mb', 'vram_total_committed_mb',
    'adapter_dedicated_mb', 'adapter_shared_mb', 'adapter_total_committed_mb',
    'threads', 'handles'
) -join ','
Set-Content -LiteralPath $csvPath -Value $header -Encoding utf8

function Clamp-Util([double]$v) {
    if ($v -lt 0) { return $null }
    # WDDM samples can exceed 100; keep raw for diagnostics but bound the reported util.
    if ($v -gt 100) { return 100.0 }
    return $v
}

function Max-OrNull([object[]]$values) {
    $ok = @($values | Where-Object { $null -ne $_ })
    if ($ok.Count -eq 0) { return $null }
    return [Math]::Round((($ok | Measure-Object -Maximum).Maximum), 3)
}

function Sum-OrNull([object[]]$values) {
    $ok = @($values | Where-Object { $null -ne $_ })
    if ($ok.Count -eq 0) { return $null }
    return [Math]::Round((($ok | Measure-Object -Sum).Sum), 3)
}

function Cell($v) {
    if ($null -eq $v) { return '' }
    return [string]$v
}

function Read-OccupancyCounters {
    $result = [ordered]@{
        gpu_3d_util = $null
        gpu_copy_util = $null
        gpu_compute_util = $null
        gpu_video_util = $null
        gpu_other_util = $null
        gpu_engine_samples = 0
        vram_dedicated_mb = $null
        vram_shared_mb = $null
        vram_local_mb = $null
        vram_total_committed_mb = $null
        adapter_dedicated_mb = $null
        adapter_shared_mb = $null
        adapter_total_committed_mb = $null
        sys_available_mb = $null
        sys_commit_mb = $null
        sys_commit_limit_mb = $null
        sys_commit_pct = $null
    }
    if ($allCounters.Count -eq 0) { return $result }

    try {
        $samples = @(Get-Counter -Counter $allCounters -ErrorAction Stop | Select-Object -ExpandProperty CounterSamples)
    } catch {
        return $result
    }

    $eng3d = New-Object System.Collections.Generic.List[double]
    $engCopy = New-Object System.Collections.Generic.List[double]
    $engCompute = New-Object System.Collections.Generic.List[double]
    $engVideo = New-Object System.Collections.Generic.List[double]
    $engOther = New-Object System.Collections.Generic.List[double]
    $ded = New-Object System.Collections.Generic.List[double]
    $shared = New-Object System.Collections.Generic.List[double]
    $local = New-Object System.Collections.Generic.List[double]
    $committed = New-Object System.Collections.Generic.List[double]
    $adDed = New-Object System.Collections.Generic.List[double]
    $adShared = New-Object System.Collections.Generic.List[double]
    $adCommit = New-Object System.Collections.Generic.List[double]

    foreach ($s in $samples) {
        $path = $s.Path
        $val = [double]$s.CookedValue
        if ($path -match '\\GPU Engine\(pid_' -and $path -match 'Utilization Percentage') {
            $bounded = Clamp-Util $val
            if ($null -eq $bounded) { continue }
            $result.gpu_engine_samples++
            if ($path -match 'engtype_3D') { $eng3d.Add($bounded) | Out-Null }
            elseif ($path -match 'engtype_Copy') { $engCopy.Add($bounded) | Out-Null }
            elseif ($path -match 'engtype_Compute') { $engCompute.Add($bounded) | Out-Null }
            elseif ($path -match 'engtype_Video') { $engVideo.Add($bounded) | Out-Null }
            else { $engOther.Add($bounded) | Out-Null }
        }
        elseif ($path -match '\\GPU Process Memory\(pid_') {
            $mb = $val / 1MB
            if ($path -match '\\Dedicated Usage$') { $ded.Add($mb) | Out-Null }
            elseif ($path -match '\\Shared Usage$') { $shared.Add($mb) | Out-Null }
            elseif ($path -match '\\Local Usage$') { $local.Add($mb) | Out-Null }
            elseif ($path -match '\\Total Committed$') { $committed.Add($mb) | Out-Null }
        }
        elseif ($path -match '\\GPU Adapter Memory\(') {
            $mb = $val / 1MB
            if ($path -match '\\Dedicated Usage$') { $adDed.Add($mb) | Out-Null }
            elseif ($path -match '\\Shared Usage$') { $adShared.Add($mb) | Out-Null }
            elseif ($path -match '\\Total Committed$') { $adCommit.Add($mb) | Out-Null }
        }
        elseif ($path -match '\\Memory\\Available Bytes$') {
            $result.sys_available_mb = [Math]::Round($val / 1MB, 3)
        }
        elseif ($path -match '\\Memory\\Committed Bytes$') {
            $result.sys_commit_mb = [Math]::Round($val / 1MB, 3)
        }
        elseif ($path -match '\\Memory\\Commit Limit$') {
            $result.sys_commit_limit_mb = [Math]::Round($val / 1MB, 3)
        }
    }

    # Multi-engine: report the busiest instance of each type (not the mean of idle copies).
    $result.gpu_3d_util = Max-OrNull $eng3d
    $result.gpu_copy_util = Max-OrNull $engCopy
    $result.gpu_compute_util = Max-OrNull $engCompute
    $result.gpu_video_util = Max-OrNull $engVideo
    $result.gpu_other_util = Max-OrNull $engOther
    # Multi-adapter process rows: sum dedicated/shared for this pid.
    $result.vram_dedicated_mb = Sum-OrNull $ded
    $result.vram_shared_mb = Sum-OrNull $shared
    $result.vram_local_mb = Sum-OrNull $local
    $result.vram_total_committed_mb = Sum-OrNull $committed
    $result.adapter_dedicated_mb = Sum-OrNull $adDed
    $result.adapter_shared_mb = Sum-OrNull $adShared
    $result.adapter_total_committed_mb = Sum-OrNull $adCommit
    if ($null -ne $result.sys_commit_mb -and $null -ne $result.sys_commit_limit_mb -and $result.sys_commit_limit_mb -gt 0) {
        $result.sys_commit_pct = [Math]::Round(100.0 * $result.sys_commit_mb / $result.sys_commit_limit_mb, 2)
    }
    return $result
}

$started = Get-Date
$prevCpu = $proc.TotalProcessorTime.TotalSeconds
$prevStamp = $started
$samples = New-Object System.Collections.Generic.List[object]
$endAt = $started.AddSeconds($Seconds)
$counterWarnings = New-Object System.Collections.Generic.List[string]
if ($gpuEnginePaths.Count -eq 0) { $counterWarnings.Add('GPU Engine counters missing for pid') | Out-Null }
if ($gpuMemPaths.Count -eq 0) { $counterWarnings.Add('GPU Process Memory counters missing for pid') | Out-Null }

while ((Get-Date) -lt $endAt) {
    Start-Sleep -Milliseconds $IntervalMs
    try {
        $proc.Refresh()
    } catch {
        break
    }
    $now = Get-Date
    $cpu = $proc.TotalProcessorTime.TotalSeconds
    $dt = [Math]::Max(($now - $prevStamp).TotalSeconds, 0.001)
    $cpuDelta = [Math]::Max($cpu - $prevCpu, 0)
    $cores = $cpuDelta / $dt
    $cpuPct = [Math]::Round(100.0 * $cores / $logical, 3)
    $occ = Read-OccupancyCounters

    $row = [pscustomobject]@{
        utc = $now.ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ss.fffZ')
        elapsed_s = [Math]::Round(($now - $started).TotalSeconds, 3)
        cpu_cores_equiv = [Math]::Round($cores, 3)
        cpu_pct_of_logical = $cpuPct
        logical_processors = $logical
        ws_mb = [Math]::Round($proc.WorkingSet64 / 1MB, 3)
        private_mb = [Math]::Round($proc.PrivateMemorySize64 / 1MB, 3)
        virtual_mb = [Math]::Round($proc.VirtualMemorySize64 / 1MB, 3)
        sys_available_mb = $occ.sys_available_mb
        sys_commit_mb = $occ.sys_commit_mb
        sys_commit_limit_mb = $occ.sys_commit_limit_mb
        sys_commit_pct = $occ.sys_commit_pct
        gpu_3d_util = $occ.gpu_3d_util
        gpu_copy_util = $occ.gpu_copy_util
        gpu_compute_util = $occ.gpu_compute_util
        gpu_video_util = $occ.gpu_video_util
        gpu_other_util = $occ.gpu_other_util
        gpu_engine_samples = $occ.gpu_engine_samples
        vram_dedicated_mb = $occ.vram_dedicated_mb
        vram_shared_mb = $occ.vram_shared_mb
        vram_local_mb = $occ.vram_local_mb
        vram_total_committed_mb = $occ.vram_total_committed_mb
        adapter_dedicated_mb = $occ.adapter_dedicated_mb
        adapter_shared_mb = $occ.adapter_shared_mb
        adapter_total_committed_mb = $occ.adapter_total_committed_mb
        threads = $proc.Threads.Count
        handles = $proc.HandleCount
    }
    $samples.Add($row) | Out-Null

    $line = @(
        $row.utc, $row.elapsed_s,
        $row.cpu_cores_equiv, $row.cpu_pct_of_logical, $row.logical_processors,
        $row.ws_mb, $row.private_mb, $row.virtual_mb,
        (Cell $row.sys_available_mb), (Cell $row.sys_commit_mb), (Cell $row.sys_commit_limit_mb), (Cell $row.sys_commit_pct),
        (Cell $row.gpu_3d_util), (Cell $row.gpu_copy_util), (Cell $row.gpu_compute_util),
        (Cell $row.gpu_video_util), (Cell $row.gpu_other_util), $row.gpu_engine_samples,
        (Cell $row.vram_dedicated_mb), (Cell $row.vram_shared_mb), (Cell $row.vram_local_mb), (Cell $row.vram_total_committed_mb),
        (Cell $row.adapter_dedicated_mb), (Cell $row.adapter_shared_mb), (Cell $row.adapter_total_committed_mb),
        $row.threads, $row.handles
    ) -join ','
    Add-Content -LiteralPath $csvPath -Value $line -Encoding utf8
    $prevCpu = $cpu
    $prevStamp = $now
}

function Median($values) {
    # Do not cast to [double[]] first: PowerShell coerces $null → 0.0.
    $ok = @($values | Where-Object { $null -ne $_ } | ForEach-Object { [double]$_ })
    if ($ok.Count -eq 0) { return $null }
    $sorted = $ok | Sort-Object
    $mid = [int][Math]::Floor(($sorted.Count - 1) / 2)
    if ($sorted.Count % 2 -eq 1) { return [Math]::Round([double]$sorted[$mid], 3) }
    return [Math]::Round((([double]$sorted[$mid] + [double]$sorted[$mid + 1]) / 2.0), 3)
}
function Avg($values) {
    $ok = @($values | Where-Object { $null -ne $_ } | ForEach-Object { [double]$_ })
    if ($ok.Count -eq 0) { return $null }
    return [Math]::Round((($ok | Measure-Object -Average).Average), 3)
}
function PeakOf($values) {
    $ok = @($values | Where-Object { $null -ne $_ } | ForEach-Object { [double]$_ })
    if ($ok.Count -eq 0) { return $null }
    return [Math]::Round((($ok | Measure-Object -Maximum).Maximum), 3)
}

$elapsed = [Math]::Max(((Get-Date) - $started).TotalSeconds, 0.001)
$cpuSpan = 0.0
if ($samples.Count -gt 0) {
    # Reconstruct from first/last cores via total CPU seconds approximation using series.
    $first = $samples[0]
    $last = $samples[-1]
    # Prefer integrating cores_equiv * dt from consecutive samples.
    $acc = 0.0
    for ($i = 1; $i -lt $samples.Count; $i++) {
        $dt = [Math]::Max([double]$samples[$i].elapsed_s - [double]$samples[$i - 1].elapsed_s, 0.001)
        $acc += [double]$samples[$i].cpu_cores_equiv * $dt
    }
    $cpuSpan = $acc
}
$coresAvg = if ($samples.Count) { Avg @($samples | ForEach-Object { $_.cpu_cores_equiv }) } else { $null }
$cpuPctAvg = if ($samples.Count) { Avg @($samples | ForEach-Object { $_.cpu_pct_of_logical }) } else { $null }

$summaryObj = [ordered]@{
    schema = 'larp-perf-resources@2'
    tag = $Tag
    pid = $ProcessId
    process = $proc.ProcessName
    seconds = [Math]::Round($elapsed, 3)
    samples = $samples.Count
    logical_processors = $logical
    cpu = [ordered]@{
        core_seconds = [Math]::Round($cpuSpan, 3)
        cores_equiv_avg = $coresAvg
        cores_equiv_median = Median @($samples | ForEach-Object { $_.cpu_cores_equiv })
        cores_equiv_peak = PeakOf @($samples | ForEach-Object { $_.cpu_cores_equiv })
        pct_of_logical_avg = $cpuPctAvg
        pct_of_logical_median = Median @($samples | ForEach-Object { $_.cpu_pct_of_logical })
        pct_of_logical_peak = PeakOf @($samples | ForEach-Object { $_.cpu_pct_of_logical })
    }
    memory = [ordered]@{
        ws_mb_avg = Avg @($samples | ForEach-Object { $_.ws_mb })
        ws_mb_median = Median @($samples | ForEach-Object { $_.ws_mb })
        ws_mb_peak = PeakOf @($samples | ForEach-Object { $_.ws_mb })
        private_mb_avg = Avg @($samples | ForEach-Object { $_.private_mb })
        private_mb_median = Median @($samples | ForEach-Object { $_.private_mb })
        private_mb_peak = PeakOf @($samples | ForEach-Object { $_.private_mb })
        virtual_mb_peak = PeakOf @($samples | ForEach-Object { $_.virtual_mb })
        sys_available_mb_median = Median @($samples | ForEach-Object { $_.sys_available_mb })
        sys_commit_pct_peak = PeakOf @($samples | ForEach-Object { $_.sys_commit_pct })
    }
    gpu = [ordered]@{
        util_3d_median = Median @($samples | ForEach-Object { $_.gpu_3d_util })
        util_3d_peak = PeakOf @($samples | ForEach-Object { $_.gpu_3d_util })
        util_copy_median = Median @($samples | ForEach-Object { $_.gpu_copy_util })
        util_copy_peak = PeakOf @($samples | ForEach-Object { $_.gpu_copy_util })
        util_compute_median = Median @($samples | ForEach-Object { $_.gpu_compute_util })
        util_compute_peak = PeakOf @($samples | ForEach-Object { $_.gpu_compute_util })
        util_video_median = Median @($samples | ForEach-Object { $_.gpu_video_util })
        util_other_median = Median @($samples | ForEach-Object { $_.gpu_other_util })
        engine_paths = $gpuEnginePaths.Count
    }
    vram = [ordered]@{
        dedicated_mb_avg = Avg @($samples | ForEach-Object { $_.vram_dedicated_mb })
        dedicated_mb_median = Median @($samples | ForEach-Object { $_.vram_dedicated_mb })
        dedicated_mb_peak = PeakOf @($samples | ForEach-Object { $_.vram_dedicated_mb })
        shared_mb_avg = Avg @($samples | ForEach-Object { $_.vram_shared_mb })
        shared_mb_median = Median @($samples | ForEach-Object { $_.vram_shared_mb })
        shared_mb_peak = PeakOf @($samples | ForEach-Object { $_.vram_shared_mb })
        local_mb_peak = PeakOf @($samples | ForEach-Object { $_.vram_local_mb })
        total_committed_mb_peak = PeakOf @($samples | ForEach-Object { $_.vram_total_committed_mb })
        adapter_dedicated_mb_peak = PeakOf @($samples | ForEach-Object { $_.adapter_dedicated_mb })
        adapter_shared_mb_peak = PeakOf @($samples | ForEach-Object { $_.adapter_shared_mb })
        process_memory_paths = $gpuMemPaths.Count
    }
    csv = $csvPath
    summary = $summaryPath
    warnings = @($counterWarnings)
    limits = @(
        'working-set / private-commit / dedicated-VRAM / shared-GPU are separate ledgers; do not add them',
        'GPU util is the busiest engtype_* instance; values above 100 were clamped to 100',
        'passive sampler does not suspend threads; exclude stack-sampling intervals from FPS windows'
    )
}

$summaryLines = @(
    "tag=$Tag"
    "pid=$ProcessId"
    "process=$($proc.ProcessName)"
    "schema=larp-perf-resources@2"
    "seconds=$($summaryObj.seconds)"
    "samples=$($summaryObj.samples)"
    "logical_processors=$logical"
    "cpu_cores_equiv_avg=$($summaryObj.cpu.cores_equiv_avg)"
    "cpu_cores_equiv_median=$($summaryObj.cpu.cores_equiv_median)"
    "cpu_cores_equiv_peak=$($summaryObj.cpu.cores_equiv_peak)"
    "cpu_pct_of_logical_avg=$($summaryObj.cpu.pct_of_logical_avg)"
    "cpu_pct_of_logical_peak=$($summaryObj.cpu.pct_of_logical_peak)"
    "ws_mb_avg=$($summaryObj.memory.ws_mb_avg)"
    "ws_mb_peak=$($summaryObj.memory.ws_mb_peak)"
    "private_mb_avg=$($summaryObj.memory.private_mb_avg)"
    "private_mb_peak=$($summaryObj.memory.private_mb_peak)"
    "sys_available_mb_median=$($summaryObj.memory.sys_available_mb_median)"
    "sys_commit_pct_peak=$($summaryObj.memory.sys_commit_pct_peak)"
    "gpu_3d_util_median=$($summaryObj.gpu.util_3d_median)"
    "gpu_3d_util_peak=$($summaryObj.gpu.util_3d_peak)"
    "gpu_copy_util_median=$($summaryObj.gpu.util_copy_median)"
    "gpu_compute_util_median=$($summaryObj.gpu.util_compute_median)"
    "vram_dedicated_mb_avg=$($summaryObj.vram.dedicated_mb_avg)"
    "vram_dedicated_mb_peak=$($summaryObj.vram.dedicated_mb_peak)"
    "vram_shared_mb_avg=$($summaryObj.vram.shared_mb_avg)"
    "vram_shared_mb_peak=$($summaryObj.vram.shared_mb_peak)"
    "adapter_dedicated_mb_peak=$($summaryObj.vram.adapter_dedicated_mb_peak)"
    "warnings=$($counterWarnings -join ';')"
    "notes=working-set private-commit dedicated-VRAM shared-GPU are separate ledgers; do not add them"
    "notes=gpu util reports busiest engtype instance; >100 clamped to 100"
)
Set-Content -LiteralPath $summaryPath -Value $summaryLines -Encoding utf8
($summaryObj | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath $metaPath -Encoding utf8

Write-Output $csvPath
Write-Output $summaryPath
Write-Output $metaPath
