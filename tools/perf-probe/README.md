# Performance probes (frame / CPU / GPU / stacks)

Rebuilds the subdivided sampling workflow used in
`docs/performance-and-stutter.zh.md` and the next-round checklist in
`docs/performance-hotspot-mining-2026-12-08.zh-CN.md` §6.

Evidence lands under `target/diagnostic-tools/fps-<stamp>-<tag>/`, matching
the historical packs (`phase-sample.csv`, `*-stacks.txt`,
`cpu-gpu-attribution-*.json`).

## Launch the game for attribution (not FPS)

Use ordinary release with **one** probe family at a time. Final FPS
comparisons must turn probes off.

| Goal | Entry |
| --- | --- |
| CPU phases | `scripts/diagnostics/series-x-cpu-times.cmd` or `series-x.cmd -CpuTimes` |
| GPU stages | `scripts/diagnostics/series-x-gpu-stages.cmd` or `series-x.cmd -CardStages` |
| GPU coarse | `scripts/diagnostics/series-x-gpu-times.cmd` or `series-x.cmd -CardTimes` |
| Stall + stacks | `series-x.cmd -StallSeconds 1` and/or `LARP_STACKS=30,60` |

## Live probe pack

With the title already running:

```powershell
.\tools\perf-probe\Probe-Live.ps1 -ProcessId 11188 `
  -LogPath D:\Larp\logs\release-....log `
  -ResourcesSeconds 30 -StackRounds 64 -TopThreads 3 -Tag ordinary
```

- **Resources / occupancy** → `phase-sample.csv` / `phase-summary.txt` / `<tag>.resources.json`
  （CPU 核等效与逻辑处理器占比、工作集／私有提交、GPU 3D/Copy/Compute 利用率、进程专用／共享显存；不暂停线程）
- **Stacks** → `<tag>-stacks.txt` (selected hot threads; **exclude from FPS**)
- **Analyze** → `cpu-gpu-attribution-<pid>.{attribution.json,summary.md,frames.csv,cpu-phases.csv,gpu-kinds.csv}`

Offline only:

```powershell
.\tools\perf-probe\Probe-Live.ps1 -AnalyzeOnly `
  -LogPath .\play.log -StacksPath .\stacks.txt -Tag replay
```

## Offline analyzer alone

```powershell
python -X utf8 tools\perf-probe\analyze.py play.log out\run `
  --start 2026-12-07T08:07:00+08:00 --end 2026-12-07T08:08:00+08:00 `
  --stacks stacks.txt --tag scene
```

Subdivisions:

1. Present / frame windows (median, p95, draws, optional GPU + VRAM)
2. CPU phases → buckets (`record.table`, `submit.lock_wait`, `queue`, …)
3. GPU heaviest kinds / exclusive work / compute intervals
4. Pipeline waits (`longest_s`), heap index scans, card/PC placement
5. Stack hint hits (`heapfeed.written`, `global_table_bound`, …)
6. Occupancy probe (`--resources`): CPU / memory / GPU util / VRAM ledgers
7. Hotspot-mining §6 checklist with `observed` / `missing` status

```powershell
python -X utf8 tools\perf-probe\analyze.py play.log out\run `
  --resources out\run\ordinary.resources.json
```

## Constraints (do not ignore)

- Timing-on and stack-sampling intervals are **not** FPS baselines.
- Inclusive sampled CPU scopes and overlapping GPU queue marks **must not**
  be summed into one frame latency.
- Working set, private commit, dedicated GPU, and shared GPU are **separate**
  ledgers.
- Stack hit counts favor selected active workers; they are **not** CPU %.

## Tests

```powershell
python -X utf8 -m unittest discover -s tools\perf-probe\tests -v
```
