# Passive process resource sampling for performance probes.
# Writes phase-sample.csv and phase-summary.txt under -OutDir.
# Does not suspend threads. Safe to run beside ordinary FPS windows.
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
$csvPath = Join-Path $OutDir 'phase-sample.csv'
$summaryPath = Join-Path $OutDir 'phase-summary.txt'
$metaPath = Join-Path $OutDir ("{0}.resources.json" -f $Tag)

$gpuCounters = @()
try {
    $gpuCounters = @(Get-Counter -ListSet 'GPU Engine' -ErrorAction Stop |
        ForEach-Object { $_.PathsWithInstances } |
        Where-Object { $_ -match "pid_${ProcessId}_" -and $_ -match 'Utilization Percentage' })
} catch {
    $gpuCounters = @()
}

$header = @(
    'utc', 'elapsed_s', 'ws_mb', 'private_mb', 'cpu_total_s', 'cpu_delta_s',
    'cores_equiv', 'threads', 'handles', 'gpu_3d_util_avg', 'gpu_samples'
) -join ','
Set-Content -LiteralPath $csvPath -Value $header -Encoding utf8

$started = Get-Date
$prevCpu = $proc.TotalProcessorTime.TotalSeconds
$prevStamp = $started
$samples = New-Object System.Collections.Generic.List[object]
$endAt = $started.AddSeconds($Seconds)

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
    $gpuAvg = $null
    $gpuN = 0
    if ($gpuCounters.Count -gt 0) {
        try {
            $vals = @(Get-Counter -Counter $gpuCounters -ErrorAction Stop |
                Select-Object -ExpandProperty CounterSamples |
                ForEach-Object { $_.CookedValue } |
                Where-Object { $_ -ge 0 -and $_ -le 100 })
            if ($vals.Count -gt 0) {
                $gpuAvg = [Math]::Round((($vals | Measure-Object -Average).Average), 3)
                $gpuN = $vals.Count
            }
        } catch {
            $gpuAvg = $null
        }
    }
    $row = [pscustomobject]@{
        utc            = $now.ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ss.fffZ')
        elapsed_s      = [Math]::Round(($now - $started).TotalSeconds, 3)
        ws_mb          = [Math]::Round($proc.WorkingSet64 / 1MB, 3)
        private_mb     = [Math]::Round($proc.PrivateMemorySize64 / 1MB, 3)
        cpu_total_s    = [Math]::Round($cpu, 3)
        cpu_delta_s    = [Math]::Round($cpuDelta, 3)
        cores_equiv    = [Math]::Round($cores, 3)
        threads        = $proc.Threads.Count
        handles        = $proc.HandleCount
        gpu_3d_util_avg = $gpuAvg
        gpu_samples    = $gpuN
    }
    $samples.Add($row) | Out-Null
    $line = @(
        $row.utc, $row.elapsed_s, $row.ws_mb, $row.private_mb, $row.cpu_total_s, $row.cpu_delta_s,
        $row.cores_equiv, $row.threads, $row.handles,
        $(if ($null -eq $row.gpu_3d_util_avg) { '' } else { $row.gpu_3d_util_avg }),
        $row.gpu_samples
    ) -join ','
    Add-Content -LiteralPath $csvPath -Value $line -Encoding utf8
    $prevCpu = $cpu
    $prevStamp = $now
}

$elapsed = [Math]::Max(((Get-Date) - $started).TotalSeconds, 0.001)
$cpuSpan = 0.0
if ($samples.Count -gt 0) {
    $cpuSpan = [Math]::Max(($samples[-1].cpu_total_s - $samples[0].cpu_total_s), 0)
}
$coresAvg = $cpuSpan / $elapsed
$ws = @($samples | ForEach-Object { $_.ws_mb })
$priv = @($samples | ForEach-Object { $_.private_mb })
$gpu = @($samples | Where-Object { $null -ne $_.gpu_3d_util_avg } | ForEach-Object { $_.gpu_3d_util_avg })

function Median([double[]]$values) {
    if (-not $values -or $values.Count -eq 0) { return $null }
    $sorted = $values | Sort-Object
    $mid = [int][Math]::Floor(($sorted.Count - 1) / 2)
    if ($sorted.Count % 2 -eq 1) { return [Math]::Round($sorted[$mid], 3) }
    return [Math]::Round((($sorted[$mid] + $sorted[$mid + 1]) / 2.0), 3)
}

$summary = @(
    "tag=$Tag"
    "pid=$ProcessId"
    "process=$($proc.ProcessName)"
    "seconds=$([Math]::Round($elapsed, 3))"
    "samples=$($samples.Count)"
    "cpu_core_seconds=$([Math]::Round($cpuSpan, 3))"
    "cores_equiv_avg=$([Math]::Round($coresAvg, 3))"
    "ws_mb_avg=$(if ($ws.Count) { [Math]::Round(($ws | Measure-Object -Average).Average, 3) } else { '' })"
    "ws_mb_peak=$(if ($ws.Count) { [Math]::Round(($ws | Measure-Object -Maximum).Maximum, 3) } else { '' })"
    "private_mb_avg=$(if ($priv.Count) { [Math]::Round(($priv | Measure-Object -Average).Average, 3) } else { '' })"
    "private_mb_peak=$(if ($priv.Count) { [Math]::Round(($priv | Measure-Object -Maximum).Maximum, 3) } else { '' })"
    "gpu_util_median=$(Median $gpu)"
    "gpu_util_peak=$(if ($gpu.Count) { [Math]::Round(($gpu | Measure-Object -Maximum).Maximum, 3) } else { '' })"
    "notes=working-set private-commit dedicated-GPU shared-GPU are separate ledgers; do not add them"
    "notes=this passive sampler does not suspend threads; stack sampling must be excluded from FPS windows"
)
Set-Content -LiteralPath $summaryPath -Value $summary -Encoding utf8

$meta = [ordered]@{
    schema = 'larp-perf-resources@1'
    tag = $Tag
    pid = $ProcessId
    process = $proc.ProcessName
    seconds = [Math]::Round($elapsed, 3)
    samples = $samples.Count
    cpu_core_seconds = [Math]::Round($cpuSpan, 3)
    cores_equiv_avg = [Math]::Round($coresAvg, 3)
    ws_mb_avg = if ($ws.Count) { [Math]::Round(($ws | Measure-Object -Average).Average, 3) } else { $null }
    ws_mb_peak = if ($ws.Count) { [Math]::Round(($ws | Measure-Object -Maximum).Maximum, 3) } else { $null }
    private_mb_avg = if ($priv.Count) { [Math]::Round(($priv | Measure-Object -Average).Average, 3) } else { $null }
    private_mb_peak = if ($priv.Count) { [Math]::Round(($priv | Measure-Object -Maximum).Maximum, 3) } else { $null }
    gpu_util_median = Median $gpu
    gpu_util_peak = if ($gpu.Count) { [Math]::Round(($gpu | Measure-Object -Maximum).Maximum, 3) } else { $null }
    csv = $csvPath
    summary = $summaryPath
}
($meta | ConvertTo-Json -Depth 4) | Set-Content -LiteralPath $metaPath -Encoding utf8

Write-Output $csvPath
Write-Output $summaryPath
Write-Output $metaPath
