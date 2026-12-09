"""Offline performance probe: subdivide a Larp play log for hotspot analysis.

Follows docs/performance-hotspot-mining-2026-12-08.zh-CN.md §6 and the
fixed-route evidence workflow in docs/performance-and-stutter.zh.md.

Produces:
  <stem>.attribution.json   machine-readable subdivided report
  <stem>.summary.md         short human checklist
  <stem>.frames.csv         present windows (optional GPU/VRAM columns)
  <stem>.cpu-phases.csv     per-window CPU phase rows
  <stem>.gpu-kinds.csv      heaviest GPU kind rows when present

Optional --resources merges Sample-Resources.ps1 occupancy
(larp-perf-resources@2): CPU cores/%, WS/private, GPU engtype utils, VRAM.

Inclusive / sampled / overlapping intervals must not be summed into one
frame latency. Timing-on runs are attribution only, not FPS baselines.
"""
from __future__ import annotations

import argparse
import csv
import json
import re
import statistics
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path

SCHEMA = "larp-perf-attribution@1"

# Hotspot mining §6 questions, answered from log evidence when present.
CHECKLIST = (
    ("gpu_work_vs_budget", "平均帧率还剩多少是 GPU 工作（CardStages/CardTimes vs 16.67 ms）"),
    ("descriptor_vs_feed", "描述符表与喂入锁各占多少运行周期（CpuTimes）"),
    ("heap_index_scan", "heap buffer views picked by index 是否仍在路线上"),
    ("card_place_fallback", "卡上副本是否因预算退回系统内存（may_place / PC memory）"),
    ("spike_wait", "尖峰时刻标题线程在等什么（pipelines longest_s / dstorage / stall）"),
    ("vram_budget", "显存是否顶着预算"),
    ("commit_vs_working_set", "commit 与工作集／专用 GPU 是否分开记账"),
)

CPU_BUCKETS = (
    ("record.prepare", ("record.prepare_draw",)),
    ("record.bind", ("record.bind_draw", "record.bind_compute")),
    ("record.table", (
        "record.table_lists",
        "record.table_build",
        "record.table_retake",
        "record.table_invalidate",
        "record.table_read",
        "record.table_overrides",
        "record.descriptor_make",
        "record.byte_srv",
    )),
    ("record.close", ("record.close",)),
    ("driver.indirect", ("driver.indirect_draw", "driver.indirect_compute")),
    ("submit.lock_wait", ("submit.wait_lock", "submit.lock", "submit.blocked")),
    ("submit.work", (
        "submit.total",
        "submit.host_call",
        "submit.wait_landings",
        "submit.plan",
        "submit.sweep",
        "submit.begin",
        "submit.write_watch",
        "submit.steps",
        "submit.preludes",
        "submit.flush",
        "submit.snapshots",
        "submit.pieces_send",
        "submit.texture_send",
        "submit.small_send",
        "submit.card_before",
        "submit.execute",
        "submit.after",
        "submit.sync",
    )),
    ("queue", (
        "queue.execute",
        "queue.join",
        "queue.wait_lists",
        "queue.land",
        "queue.release",
        "queue.signal",
    )),
    ("present_frame", ("present", "frame.wait")),
)

STACK_HINTS = (
    ("heapfeed.written", re.compile(r"heapfeed::written|heapfeed.*written", re.I)),
    ("global_table_bound", re.compile(r"global_table_bound", re.I)),
    ("slotfree.defer", re.compile(r"slotfree::defer", re.I)),
    ("pipeline.wait_make", re.compile(r"CreateGraphicsPipelineState|CreateComputePipelineState|pipeline::make|wait_for", re.I)),
    ("shadow.upload", re.compile(r"shadow::owned_upload|owned_upload", re.I)),
    ("d3d_background", re.compile(r"D3D Background|nvGetCompilerInterface", re.I)),
    ("mutex_wait", re.compile(r"RtlWaitOnAddress|NtWaitForAlertByThreadId|WaitForSingleObject|EnterCriticalSection", re.I)),
)

HOST = {
    "ms": r"fps, ([\d.]+) ms/frame",
    "prep": r"\(([\d.]+) ms preparing",
    "draws": r"(\d+) draws/frame",
    "dropped": r"dropped per frame: ([\d.]+)",
    "fps": r"([\d.]+) fps,",
}
CARD = {
    "gpu": r"graphics queue ([\d.]+) ms",
    "unsent": r"a submission not yet sent ([\d.]+)",
    "queued": r"a submission sent and not begun ([\d.]+)",
    "copy_wait": r"behind a wait for the copy queue ([\d.]+)",
    "bvh": r"ray-tracing structure builds ([\d.]+)",
}
MEMORY = {
    "vram_used_mb": r"the card's own in use ([\d.]+) MB",
    "vram_budget_mb": r"the card's own in use [\d.]+ MB of a budget of ([\d.]+) MB",
    "shared_used_mb": r"the PC's shared with the card in use ([\d.]+) MB",
    "shared_budget_mb": r"the PC's shared with the card in use [\d.]+ MB of ([\d.]+) MB",
}

ANSI = re.compile(r"\x1b\[[0-9;]*m")
TS_PREFIX = re.compile(
    r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d{1,9})?(?:Z|[+-](?:[01]\d|2[0-3]):[0-5]\d))"
)
FIELD = re.compile(r"""(?P<k>[A-Za-z_][\w.]*)=(?P<v>"[^"]*"|'[^']*'|[^\s]+)""")
KIND_ITEM = re.compile(
    r"(?P<name>.+?)\s+(?P<ms>[\d.]+)\s+\((?P<n>[\d.]+),\s*(?P<longest>[\d.]+)\)"
)
WORK_ITEM = re.compile(r"(?P<name>.+?)\s+(?P<ms>[\d.]+)(?=\s*;|$)")


def number(line: str, pattern: str):
    match = re.search(pattern, line)
    return float(match[1]) if match else None


def timestamp(text: str) -> datetime:
    match = re.fullmatch(
        r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.(\d{1,9}))?(Z|[+-](?:[01]\d|2[0-3]):[0-5]\d)",
        text,
    )
    if not match:
        raise ValueError(f"expected ISO timestamp with Z or ±HH:MM, got {text!r}")
    clock, fraction, zone = match.groups()
    if fraction:
        clock += "." + fraction[:6].ljust(6, "0")
    return datetime.fromisoformat(clock + zone.replace("Z", "+00:00")).astimezone(timezone.utc)


def log_encoding(path: Path) -> str:
    with path.open("rb") as src:
        mark = src.read(2)
    return "utf-16" if mark in (b"\xff\xfe", b"\xfe\xff") else "utf-8-sig"


def strip_line(raw: str) -> str:
    return ANSI.sub("", raw).rstrip("\r\n")


def parse_fields(line: str) -> dict:
    out = {}
    for match in FIELD.finditer(line):
        key, value = match.group("k"), match.group("v")
        if value[:1] in "\"'" and value[-1:] == value[:1]:
            value = value[1:-1]
        out[key] = value
    return out


def as_float(value, default=None):
    try:
        return float(value)
    except (TypeError, ValueError):
        return default


def as_int(value, default=None):
    try:
        return int(float(value))
    except (TypeError, ValueError):
        return default


def median(values):
    values = [v for v in values if v is not None]
    if not values:
        return None
    return round(statistics.median(values), 4)


def mean(values):
    values = [v for v in values if v is not None]
    if not values:
        return None
    return round(sum(values) / len(values), 4)


def peak(values):
    values = [v for v in values if v is not None]
    return round(max(values), 4) if values else None


def cpu_bucket(phase: str) -> str:
    for name, prefixes in CPU_BUCKETS:
        if phase in prefixes:
            return name
    if phase.startswith("record."):
        return "record.other"
    if phase.startswith("submit."):
        return "submit.other"
    if phase.startswith("queue.") or phase in ("present", "frame.wait"):
        return "queue_present.other"
    if phase.startswith("driver."):
        return "driver.other"
    if phase.startswith("title.") or not phase.startswith(("record.", "submit.", "queue.", "driver.")):
        return "title.native"
    return "other"


def parse_kind_list(text: str) -> list[dict]:
    items = []
    for chunk in text.split(";"):
        chunk = chunk.strip()
        if not chunk:
            continue
        match = KIND_ITEM.fullmatch(chunk)
        if match:
            items.append({
                "name": match.group("name").strip(),
                "ms_per_frame": float(match.group("ms")),
                "intervals_per_frame": float(match.group("n")),
                "longest_ms": float(match.group("longest")),
            })
            continue
        match = WORK_ITEM.fullmatch(chunk)
        if match:
            items.append({
                "name": match.group("name").strip(),
                "ms_per_frame": float(match.group("ms")),
            })
    return items


EXCLUSIVE_SECTION = re.compile(r"(graphics queue|compute queue):\s*(.*?)(?=(?:graphics queue|compute queue):|$)")
EXCLUSIVE_FIELD = re.compile(
    r"(?P<name>draws \(all stages together\)|dispatch command intervals|"
    r"binding before dispatch|commands after dispatch \(including title barriers\)|"
    r"layer|before first work|other|.+?)\s+(?P<ms>[\d.]+) ms in (?P<kinds>\d+) kinds"
)


def parse_exclusive_work(text: str) -> list[dict]:
    """Parse CardStages exclusive totals: 'graphics queue: draws ... Ms in N kinds, ...'."""
    items = []
    # Prefer queue-section form used by current LARP_CARD_TIMES=stages reports.
    sections = list(EXCLUSIVE_SECTION.finditer(text))
    if sections:
        for sec in sections:
            queue = sec.group(1)
            for field in EXCLUSIVE_FIELD.finditer(sec.group(2)):
                name = field.group("name").strip().lstrip(",").strip()
                items.append({
                    "name": f"{queue}: {name}",
                    "ms_per_frame": float(field.group("ms")),
                    "kinds": int(field.group("kinds")),
                })
        if items:
            return items
    # Legacy semicolon form: 'draw 10.100; compute.bind 0.740'
    return parse_kind_list(text)


def windows(lines, start=None, end=None):
    """Yield present windows with optional host/GPU/VRAM continuation lines."""
    row = None
    for lineno, raw in enumerate(lines, 1):
        line = strip_line(raw)
        if "times between presents over " in line:
            if row and row.get("ms") is not None:
                yield row
            row = None
            try:
                instant = timestamp(line.split(maxsplit=1)[0])
            except ValueError as exc:
                raise ValueError(f"line {lineno}: {exc}") from exc
            if (start is not None and instant < start) or (end is not None and instant >= end):
                continue
            count = number(line, r"presents over (\d+)")
            if not count or any(
                number(line, key + r" ([\d.]+)") is None
                for key in ("median", "95th percentile", "longest")
            ):
                continue
            row = dict(
                utc=instant.isoformat().replace("+00:00", "Z"),
                frames=int(count),
                p50=number(line, r"median ([\d.]+)"),
                p95=number(line, r"95th percentile ([\d.]+)"),
                worst=number(line, r"longest ([\d.]+)"),
            )
        elif row and "dropped per frame:" in line and "ms" not in row:
            row.update({k: number(line, p) for k, p in HOST.items()})
            if row.get("ms"):
                row["fps_from_ms"] = round(1000.0 / row["ms"], 3) if row["ms"] else None
        elif row and "card's time by what ran" in line:
            count = number(line, r"per frame over (\d+) frames")
            if count == row["frames"]:
                row.update({k: number(line, p) for k, p in CARD.items()})
                marker = "the longest stretch in ms):"
                if marker in line:
                    kinds = line.split(marker, 1)[1]
                    kinds = kinds.split("the draws of all pipelines", 1)[0].strip(" ;")
                    row["gpu_kinds"] = parse_kind_list(kinds)
        elif row and "exclusive marked work totals" in line and "gpu_work_totals" not in row:
            marker = "not an FPS benchmark):" if "not an FPS benchmark):" in line else None
            if marker is None and "dispatch boundaries unsplit" in line:
                marker = "dispatch boundaries unsplit:"
            if marker and marker in line:
                row["gpu_work_totals"] = parse_exclusive_work(line.split(marker, 1)[1].strip())
            row["dispatch_boundaries"] = (
                "split" if "dispatch boundaries split" in line else
                "unsplit" if "dispatch boundaries unsplit" in line else None
            )
        elif row and "compute intervals (LARP_CARD_TIMES)" in line and "gpu_compute" not in row:
            marker = "longest ms):"
            if marker in line:
                row["gpu_compute"] = parse_kind_list(line.split(marker, 1)[1].strip())
        elif row and "card memory, the system's count:" in line:
            row.update({k: number(line, p) for k, p in MEMORY.items()})
    if row and row.get("ms") is not None:
        yield row


def parse_log(lines, start=None, end=None) -> dict:
    frames = []
    cpu_windows = []
    cpu_current = None
    pipelines = []
    heap_views = []
    card_place = []
    dstorage = []
    stalls = []
    present_skips = []
    settings = {}

    def in_range(instant: datetime | None) -> bool:
        if instant is None:
            return True
        if start is not None and instant < start:
            return False
        if end is not None and instant >= end:
            return False
        return True

    for lineno, raw in enumerate(lines, 1):
        line = strip_line(raw)
        stamp = None
        ts = TS_PREFIX.match(line)
        if ts:
            try:
                stamp = timestamp(ts.group(1))
            except ValueError:
                stamp = None
        if not in_range(stamp):
            # Still keep present-window state machine only for in-range later via windows().
            pass

        if "cpu phases:" in line and "inclusive" in line:
            if cpu_current and cpu_current["phases"]:
                cpu_windows.append(cpu_current)
            fields = parse_fields(line)
            cpu_current = {
                "utc": stamp.isoformat().replace("+00:00", "Z") if stamp else None,
                "seconds": as_float(fields.get("seconds")),
                "frames": as_int(fields.get("frames")),
                "phases": [],
                "line": lineno,
            }
        elif "cpu phase" in line and cpu_current is not None:
            fields = parse_fields(line)
            phase = fields.get("phase")
            if phase:
                row = {
                    "phase": phase,
                    "bucket": cpu_bucket(phase),
                    "samples": as_int(fields.get("samples"), 0),
                    "cycle_samples": as_int(fields.get("cycle_samples"), 0),
                    "estimated_calls_per_frame": as_float(fields.get("estimated_calls_per_frame")),
                    "wall_us_per_sample": as_float(fields.get("wall_us_per_sample")),
                    "thread_kcycles_per_sample": as_float(fields.get("thread_kcycles_per_sample")),
                    "estimated_aggregate_wall_ms_per_frame": as_float(
                        fields.get("estimated_aggregate_wall_ms_per_frame")
                    ),
                    "estimated_thread_mcycles_per_frame": as_float(
                        fields.get("estimated_thread_mcycles_per_frame")
                    ),
                }
                cpu_current["phases"].append(row)
        elif "pipelines: title threads waited for pipelines being made" in line:
            fields = parse_fields(line)
            pipelines.append({
                "utc": stamp.isoformat().replace("+00:00", "Z") if stamp else None,
                "longest_s": as_float(fields.get("longest_s")),
                "s": as_float(fields.get("s")),
                "waits": as_int(fields.get("waits")),
                "made_by_title_threads": as_int(fields.get("made_by_title_threads")),
                "still_being_made": as_int(fields.get("still_being_made")),
                "compiled_longest_ms": as_float(fields.get("compiled_longest_ms")),
                "from_blob_longest_ms": as_float(fields.get("from_blob_longest_ms")),
                "line": lineno,
            })
        elif "heap buffer views picked by index per frame:" in line:
            heap_views.append({
                "utc": stamp.isoformat().replace("+00:00", "Z") if stamp else None,
                "passes": number(line, r"([\d.]+) passes"),
                "ms": number(line, r"passes, ([\d.]+) ms"),
                "views": number(line, r"ms, ([\d.]+) buffer views"),
                "copies": number(line, r"looked at, ([\d.]+) host copies"),
                "line": lineno,
            })
        elif "asked for in the card's memory" in line and "PC's memory" in line:
            card_place.append({
                "utc": stamp.isoformat().replace("+00:00", "Z") if stamp else None,
                "card_asked": number(line, r"([\d.]+) asked for in the card's memory"),
                "pc_only": number(line, r"([\d.]+) in the PC's memory only"),
                "left_in_pc": number(line, r"([\d.]+) left in the PC's memory for room"),
                "line": lineno,
                "raw": line[-240:],
            })
        elif "dstorage waits" in line.lower() or "dstorage time per request" in line.lower():
            dstorage.append({
                "utc": stamp.isoformat().replace("+00:00", "Z") if stamp else None,
                "kind": "waits" if "dstorage waits" in line.lower() else "time",
                "line": lineno,
                "text": line[-400:],
            })
        elif "stall:" in line.lower() or line.lstrip().startswith("stall "):
            stalls.append({
                "utc": stamp.isoformat().replace("+00:00", "Z") if stamp else None,
                "line": lineno,
                "text": line[-400:],
            })
        elif "presentation skipped" in line.lower() or "poll got None" in line:
            present_skips.append({
                "utc": stamp.isoformat().replace("+00:00", "Z") if stamp else None,
                "line": lineno,
                "text": line[-240:],
            })
        elif "LARP_CARD_TIMES" in line and "Filter" not in line and settings.get("card_times") is None:
            if "stages" in line:
                settings["card_times"] = "stages"
            elif "scopes" in line:
                settings["card_times"] = "scopes"
            elif "CARD_TIMES" in line:
                settings["card_times"] = "1"
        elif "LARP_CPU_TIMES" in line or "CpuTimes" in line:
            settings["cpu_times"] = True

    if cpu_current and cpu_current["phases"]:
        cpu_windows.append(cpu_current)

    # Present windows use the dedicated state machine (may span continuation lines).
    frames = list(windows(lines, start, end))
    if start is not None or end is not None:
        def keep(entry):
            utc = entry.get("utc")
            if not utc:
                return True
            try:
                instant = timestamp(utc.replace("Z", "+00:00") if utc.endswith("Z") else utc)
            except ValueError:
                return True
            return in_range(instant)

        cpu_windows = [w for w in cpu_windows if keep(w)]
        pipelines = [p for p in pipelines if keep(p)]
        heap_views = [h for h in heap_views if keep(h)]
        card_place = [c for c in card_place if keep(c)]
        dstorage = [d for d in dstorage if keep(d)]
        stalls = [s for s in stalls if keep(s)]

    return {
        "frames": frames,
        "cpu_windows": cpu_windows,
        "pipelines": pipelines,
        "heap_views": heap_views,
        "card_place": card_place,
        "dstorage": dstorage,
        "stalls": stalls,
        "present_skips": present_skips,
        "settings": settings,
    }


def summarize_frames(frames: list[dict]) -> dict:
    if not frames:
        return {"windows": 0}
    total_frames = sum(r["frames"] for r in frames)
    weighted_ms = sum(r["ms"] * r["frames"] for r in frames if r.get("ms") is not None)
    ms_frames = sum(r["frames"] for r in frames if r.get("ms") is not None)
    out = {
        "windows": len(frames),
        "total_frames": total_frames,
        "start": frames[0]["utc"],
        "end": frames[-1]["utc"],
        "fps_weighted": round(1000.0 * ms_frames / weighted_ms, 3) if weighted_ms else None,
        "ms_weighted": round(weighted_ms / ms_frames, 3) if ms_frames else None,
        "p50_median_of_windows": median([r.get("p50") for r in frames]),
        "p95_median_of_windows": median([r.get("p95") for r in frames]),
        "worst_peak": peak([r.get("worst") for r in frames]),
        "draws_median": median([r.get("draws") for r in frames]),
        "gpu_ms_median": median([r.get("gpu") for r in frames]),
        "gpu_ms_peak": peak([r.get("gpu") for r in frames]),
        "vram_used_peak_mb": peak([r.get("vram_used_mb") for r in frames]),
        "vram_budget_peak_mb": peak([r.get("vram_budget_mb") for r in frames]),
        "vram_budget_peak_pct": None,
        "notes": [
            "A median of window P95s is not a global percentile.",
            "LARP_CARD_TIMES intervals overlap and disturb scheduling; not an FPS baseline.",
        ],
    }
    ratios = [
        100 * r["vram_used_mb"] / r["vram_budget_mb"]
        for r in frames
        if r.get("vram_used_mb") is not None and r.get("vram_budget_mb") not in (None, 0)
    ]
    out["vram_budget_peak_pct"] = round(max(ratios), 2) if ratios else None
    return out


def summarize_cpu(cpu_windows: list[dict]) -> dict:
    if not cpu_windows:
        return {"windows": 0, "phases": [], "buckets": []}

    # Per-phase median across windows (only windows that reported the phase).
    by_phase: dict[str, list[dict]] = defaultdict(list)
    for window in cpu_windows:
        for phase in window["phases"]:
            by_phase[phase["phase"]].append(phase)

    phases = []
    for name, rows in by_phase.items():
        phases.append({
            "phase": name,
            "bucket": cpu_bucket(name),
            "windows": len(rows),
            "calls_per_frame_median": median([r.get("estimated_calls_per_frame") for r in rows]),
            "wall_ms_per_frame_median": median(
                [r.get("estimated_aggregate_wall_ms_per_frame") for r in rows]
            ),
            "thread_mcycles_per_frame_median": median(
                [r.get("estimated_thread_mcycles_per_frame") for r in rows]
            ),
        })
    phases.sort(
        key=lambda r: (
            -(r["thread_mcycles_per_frame_median"] or 0),
            -(r["wall_ms_per_frame_median"] or 0),
            r["phase"],
        )
    )

    bucket_acc: dict[str, list[float]] = defaultdict(list)
    bucket_cycles: dict[str, list[float]] = defaultdict(list)
    for window in cpu_windows:
        wall = defaultdict(float)
        cycles = defaultdict(float)
        for phase in window["phases"]:
            b = phase["bucket"]
            if phase.get("estimated_aggregate_wall_ms_per_frame") is not None:
                wall[b] += phase["estimated_aggregate_wall_ms_per_frame"]
            if phase.get("estimated_thread_mcycles_per_frame") is not None:
                cycles[b] += phase["estimated_thread_mcycles_per_frame"]
        for b, value in wall.items():
            bucket_acc[b].append(value)
        for b, value in cycles.items():
            bucket_cycles[b].append(value)

    buckets = []
    for name in sorted(set(bucket_acc) | set(bucket_cycles)):
        buckets.append({
            "bucket": name,
            "wall_ms_per_frame_median": median(bucket_acc.get(name, [])),
            "thread_mcycles_per_frame_median": median(bucket_cycles.get(name, [])),
            "note": "Inclusive sampled totals across workers; do not sum into frame latency.",
        })
    buckets.sort(key=lambda r: (-(r["thread_mcycles_per_frame_median"] or 0), r["bucket"]))

    return {
        "windows": len(cpu_windows),
        "seconds_median": median([w.get("seconds") for w in cpu_windows]),
        "frames_median": median([w.get("frames") for w in cpu_windows]),
        "phases": phases,
        "buckets": buckets,
        "top_phases": phases[:15],
        "notes": [
            "Hot recording calls sampled 1/128; native title phases 1/8; submit stages full.",
            "Thread cycles are not nanoseconds and must not use a nominal frequency.",
            "Nested and parallel scopes must not be added to infer critical-path latency.",
        ],
    }


def summarize_gpu(frames: list[dict]) -> dict:
    kinds: dict[str, list[float]] = defaultdict(list)
    work: dict[str, list[float]] = defaultdict(list)
    compute: dict[str, list[float]] = defaultdict(list)
    boundaries = set()
    for row in frames:
        for item in row.get("gpu_kinds") or []:
            kinds[item["name"]].append(item["ms_per_frame"])
        for item in row.get("gpu_work_totals") or []:
            work[item["name"]].append(item["ms_per_frame"])
        for item in row.get("gpu_compute") or []:
            compute[item["name"]].append(item["ms_per_frame"])
        if row.get("dispatch_boundaries"):
            boundaries.add(row["dispatch_boundaries"])
    def top(mapping, n=20):
        rows = [
            {"name": name, "ms_per_frame_median": median(vals), "windows": len(vals)}
            for name, vals in mapping.items()
        ]
        rows.sort(key=lambda r: (-(r["ms_per_frame_median"] or 0), r["name"]))
        return rows[:n]

    return {
        "graphics_queue_ms_median": median([r.get("gpu") for r in frames]),
        "dispatch_boundaries": sorted(boundaries),
        "heaviest_kinds": top(kinds),
        "exclusive_work_totals": top(work),
        "heaviest_compute": top(compute),
        "notes": [
            "Bottom-of-pipe timestamps; overlapping queue totals are not whole-frame time.",
            "Dense marks disturb overlap; compare ordinary FPS with timing off.",
        ],
    }


def load_resources(path: Path | None) -> dict | None:
    """Load Sample-Resources JSON (@2 preferred) or summarize a phase-sample.csv."""
    if path is None or not path.is_file():
        return None
    if path.suffix.lower() == ".json":
        data = json.loads(path.read_text(encoding="utf-8"))
        if isinstance(data, dict) and data.get("schema", "").startswith("larp-perf-resources"):
            return data
        return None
    # CSV fallback: compute the same top-level occupancy fields.
    with path.open("r", encoding="utf-8-sig", newline="") as src:
        rows = list(csv.DictReader(src))
    if not rows:
        return None

    def col(name):
        values = []
        for row in rows:
            raw = row.get(name) or row.get(name.replace("cpu_cores_equiv", "cores_equiv"))
            if raw in (None, ""):
                # legacy column names from resources@1
                legacy = {
                    "cpu_cores_equiv": "cores_equiv",
                    "cpu_pct_of_logical": None,
                    "vram_dedicated_mb": None,
                    "gpu_3d_util": "gpu_3d_util_avg",
                }.get(name)
                if legacy:
                    raw = row.get(legacy)
            if raw in (None, ""):
                continue
            try:
                values.append(float(raw))
            except ValueError:
                continue
        return values

    cores = col("cpu_cores_equiv") or col("cores_equiv")
    return {
        "schema": "larp-perf-resources@2-from-csv",
        "samples": len(rows),
        "logical_processors": as_int(rows[0].get("logical_processors")),
        "cpu": {
            "cores_equiv_avg": mean(cores),
            "cores_equiv_median": median(cores),
            "cores_equiv_peak": peak(cores),
            "pct_of_logical_avg": mean(col("cpu_pct_of_logical")),
            "pct_of_logical_peak": peak(col("cpu_pct_of_logical")),
        },
        "memory": {
            "ws_mb_avg": mean(col("ws_mb")),
            "ws_mb_peak": peak(col("ws_mb")),
            "private_mb_avg": mean(col("private_mb")),
            "private_mb_peak": peak(col("private_mb")),
            "sys_available_mb_median": median(col("sys_available_mb")),
            "sys_commit_pct_peak": peak(col("sys_commit_pct")),
        },
        "gpu": {
            "util_3d_median": median(col("gpu_3d_util") or col("gpu_3d_util_avg")),
            "util_3d_peak": peak(col("gpu_3d_util") or col("gpu_3d_util_avg")),
            "util_copy_median": median(col("gpu_copy_util")),
            "util_compute_median": median(col("gpu_compute_util")),
        },
        "vram": {
            "dedicated_mb_avg": mean(col("vram_dedicated_mb")),
            "dedicated_mb_peak": peak(col("vram_dedicated_mb")),
            "shared_mb_avg": mean(col("vram_shared_mb")),
            "shared_mb_peak": peak(col("vram_shared_mb")),
            "adapter_dedicated_mb_peak": peak(col("adapter_dedicated_mb")),
        },
        "csv": str(path),
    }


def summarize_occupancy(resources: dict | None) -> dict:
    if not resources:
        return {"present": False}
    cpu = resources.get("cpu") or {}
    mem = resources.get("memory") or {}
    gpu = resources.get("gpu") or {}
    vram = resources.get("vram") or {}
    return {
        "present": True,
        "schema": resources.get("schema"),
        "samples": resources.get("samples"),
        "seconds": resources.get("seconds"),
        "logical_processors": resources.get("logical_processors"),
        "cpu_cores_equiv_avg": cpu.get("cores_equiv_avg"),
        "cpu_cores_equiv_peak": cpu.get("cores_equiv_peak"),
        "cpu_pct_of_logical_avg": cpu.get("pct_of_logical_avg"),
        "cpu_pct_of_logical_peak": cpu.get("pct_of_logical_peak"),
        "ws_mb_avg": mem.get("ws_mb_avg"),
        "ws_mb_peak": mem.get("ws_mb_peak"),
        "private_mb_avg": mem.get("private_mb_avg"),
        "private_mb_peak": mem.get("private_mb_peak"),
        "sys_available_mb_median": mem.get("sys_available_mb_median"),
        "sys_commit_pct_peak": mem.get("sys_commit_pct_peak"),
        "gpu_3d_util_median": gpu.get("util_3d_median"),
        "gpu_3d_util_peak": gpu.get("util_3d_peak"),
        "gpu_copy_util_median": gpu.get("util_copy_median"),
        "gpu_compute_util_median": gpu.get("util_compute_median"),
        "vram_dedicated_mb_avg": vram.get("dedicated_mb_avg"),
        "vram_dedicated_mb_peak": vram.get("dedicated_mb_peak"),
        "vram_shared_mb_avg": vram.get("shared_mb_avg"),
        "vram_shared_mb_peak": vram.get("shared_mb_peak"),
        "adapter_dedicated_mb_peak": vram.get("adapter_dedicated_mb_peak"),
        "warnings": resources.get("warnings") or [],
        "notes": resources.get("limits") or [
            "Working set, private commit, dedicated VRAM and shared GPU are separate ledgers.",
        ],
    }


def summarize_stacks(text: str | None) -> dict:
    if not text:
        return {"contexts": 0, "hints": []}
    contexts = 0
    hits = {name: 0 for name, _ in STACK_HINTS}
    # Each "  thread N" starts a context in LARP_STACKS dumps and Sample-Stacks output.
    for block in re.split(r"\n(?=  thread |\n# round )", text):
        if "thread " not in block and "tid=" not in block:
            continue
        contexts += 1
        for name, pattern in STACK_HINTS:
            if pattern.search(block):
                hits[name] += 1
    hints = [
        {"hint": name, "hits": count, "note": "Selected-thread snapshot counts, not CPU %."}
        for name, count in hits.items()
        if count
    ]
    hints.sort(key=lambda r: (-r["hits"], r["hint"]))
    return {
        "contexts": contexts,
        "hints": hints,
        "notes": [
            "Stack sampling briefly suspends threads; exclude that interval from FPS comparisons.",
            "Hit counts favor selected active workers and are not process-wide CPU share.",
        ],
    }


def build_checklist(parsed: dict, frames_sum: dict, cpu_sum: dict, gpu_sum: dict,
                    stacks_sum: dict, occupancy: dict | None = None) -> list[dict]:
    occupancy = occupancy or {"present": False}
    answers = []

    gpu_ms = frames_sum.get("gpu_ms_median") or gpu_sum.get("graphics_queue_ms_median")
    if gpu_ms is not None:
        gap = round(gpu_ms - 16.67, 3)
        answers.append({
            "id": "gpu_work_vs_budget",
            "question": CHECKLIST[0][1],
            "status": "observed",
            "evidence": {
                "graphics_queue_ms_median": gpu_ms,
                "budget_ms": 16.67,
                "above_budget_ms": gap,
                "dispatch_boundaries": gpu_sum.get("dispatch_boundaries"),
            },
            "reading": (
                "图形队列标记工作已超过 16.67 ms；只消掉某把 CPU 锁不能单独证明稳定原生 60 FPS。"
                if gpu_ms > 16.67 else
                "本窗图形队列标记工作低于 16.67 ms；仍须用关闭计时的普通启动核对帧时间。"
            ),
        })
    else:
        answers.append({
            "id": "gpu_work_vs_budget",
            "question": CHECKLIST[0][1],
            "status": "missing",
            "evidence": {},
            "reading": "窗口内没有 LARP_CARD_TIMES 图形队列数字。先用 -CardStages/-CardTimes，再用普通启动关计时记 FPS。",
        })

    table = next((b for b in cpu_sum.get("buckets", []) if b["bucket"] == "record.table"), None)
    submit_lock = next((b for b in cpu_sum.get("buckets", []) if b["bucket"] == "submit.lock_wait"), None)
    if table or submit_lock:
        answers.append({
            "id": "descriptor_vs_feed",
            "question": CHECKLIST[1][1],
            "status": "observed",
            "evidence": {
                "record.table": table,
                "submit.lock_wait": submit_lock,
                "top_phases": cpu_sum.get("top_phases", [])[:8],
            },
            "reading": "对照表构建周期与提交锁等待；含子调用的抽样累计不能当成一帧延迟。",
        })
    else:
        answers.append({
            "id": "descriptor_vs_feed",
            "question": CHECKLIST[1][1],
            "status": "missing",
            "evidence": {},
            "reading": "没有 cpu phase 行。用 series-x.cmd -CpuTimes（或 series-x-cpu-times.cmd）启动。",
        })

    if parsed["heap_views"]:
        ms = median([h.get("ms") for h in parsed["heap_views"]])
        answers.append({
            "id": "heap_index_scan",
            "question": CHECKLIST[2][1],
            "status": "observed",
            "evidence": {
                "reports": len(parsed["heap_views"]),
                "ms_median": ms,
                "passes_median": median([h.get("passes") for h in parsed["heap_views"]]),
                "views_median": median([h.get("views") for h in parsed["heap_views"]]),
            },
            "reading": (
                "本路线仍出现按索引选取的堆缓冲视图扫描。"
                if (ms or 0) > 0 else
                "有堆索引扫描行，本窗毫秒接近零。"
            ),
        })
    else:
        answers.append({
            "id": "heap_index_scan",
            "question": CHECKLIST[2][1],
            "status": "absent_or_debug_only",
            "evidence": {},
            "reading": "没有 “heap buffer views picked by index” 行（常在 diagnostics/debug）。普通 info 日志缺失不能证明路径已消失。",
        })

    if parsed["card_place"]:
        pc = median([c.get("pc_only") for c in parsed["card_place"]])
        answers.append({
            "id": "card_place_fallback",
            "question": CHECKLIST[3][1],
            "status": "observed",
            "evidence": {
                "reports": len(parsed["card_place"]),
                "pc_only_median": pc,
                "card_asked_median": median([c.get("card_asked") for c in parsed["card_place"]]),
                "left_in_pc_median": median([c.get("left_in_pc") for c in parsed["card_place"]]),
            },
            "reading": (
                "出现仅在 PC 内存的放置；短派发可能因总线流量被拉长。"
                if (pc or 0) > 0 else
                "有卡放置行，但 PC-only 中位数不明确。"
            ),
        })
    else:
        answers.append({
            "id": "card_place_fallback",
            "question": CHECKLIST[3][1],
            "status": "missing",
            "evidence": {},
            "reading": "窗口内没有每帧卡／PC 放置计数。",
        })

    longest = peak([p.get("longest_s") for p in parsed["pipelines"]])
    if parsed["pipelines"] or parsed["stalls"] or parsed["dstorage"]:
        answers.append({
            "id": "spike_wait",
            "question": CHECKLIST[4][1],
            "status": "observed",
            "evidence": {
                "pipeline_episodes": len(parsed["pipelines"]),
                "longest_s_peak": longest,
                "stall_lines": len(parsed["stalls"]),
                "dstorage_lines": len(parsed["dstorage"]),
                "stack_hints": stacks_sum.get("hints", [])[:6],
            },
            "reading": (
                "存在多秒级管线等待；先把编译与读盘分开，再优化 memcpy。"
                if (longest or 0) >= 0.1 else
                "有管线／stall／dstorage 证据；用栈提示区分锁、编译与 IO。"
            ),
        })
    else:
        answers.append({
            "id": "spike_wait",
            "question": CHECKLIST[4][1],
            "status": "missing",
            "evidence": {"stack_hints": stacks_sum.get("hints", [])[:6]},
            "reading": "窗口内没有管线等待／stall／dstorage 行。仅有栈命中不是 CPU 占比。",
        })

    pct = frames_sum.get("vram_budget_peak_pct")
    occ_vram_peak = occupancy.get("vram_dedicated_mb_peak")
    if pct is not None:
        answers.append({
            "id": "vram_budget",
            "question": CHECKLIST[5][1],
            "status": "observed",
            "evidence": {
                "vram_used_peak_mb": frames_sum.get("vram_used_peak_mb"),
                "vram_budget_peak_mb": frames_sum.get("vram_budget_peak_mb"),
                "vram_budget_peak_pct": pct,
                "probe_vram_dedicated_mb_peak": occ_vram_peak,
                "probe_vram_shared_mb_peak": occupancy.get("vram_shared_mb_peak"),
            },
            "reading": (
                "专用占用接近系统预算；先看驻留优先级与 mip 缓存，再加主机副本。"
                if pct >= 90 else
                "本窗专用占用低于报告预算的 90%。"
            ),
        })
    elif occ_vram_peak is not None:
        answers.append({
            "id": "vram_budget",
            "question": CHECKLIST[5][1],
            "status": "observed",
            "evidence": {
                "probe_vram_dedicated_mb_peak": occ_vram_peak,
                "probe_vram_shared_mb_peak": occupancy.get("vram_shared_mb_peak"),
                "adapter_dedicated_mb_peak": occupancy.get("adapter_dedicated_mb_peak"),
                "gpu_3d_util_median": occupancy.get("gpu_3d_util_median"),
            },
            "reading": "日志无 card-memory 续行；已用资源探针的进程专用／共享显存。专用与共享不能相加。",
        })
    else:
        answers.append({
            "id": "vram_budget",
            "question": CHECKLIST[5][1],
            "status": "missing",
            "evidence": {},
            "reading": "无 card-memory 续行，也无资源探针显存采样。运行 Sample-Resources.ps1 或开 LARP_CARD_TIMES。",
        })

    if occupancy.get("present"):
        answers.append({
            "id": "commit_vs_working_set",
            "question": CHECKLIST[6][1],
            "status": "observed",
            "evidence": {
                "ws_mb_avg": occupancy.get("ws_mb_avg"),
                "ws_mb_peak": occupancy.get("ws_mb_peak"),
                "private_mb_avg": occupancy.get("private_mb_avg"),
                "private_mb_peak": occupancy.get("private_mb_peak"),
                "cpu_cores_equiv_avg": occupancy.get("cpu_cores_equiv_avg"),
                "gpu_3d_util_median": occupancy.get("gpu_3d_util_median"),
                "vram_dedicated_mb_peak": occupancy.get("vram_dedicated_mb_peak"),
                "vram_shared_mb_peak": occupancy.get("vram_shared_mb_peak"),
                "sys_commit_pct_peak": occupancy.get("sys_commit_pct_peak"),
            },
            "reading": (
                "已分开记账：工作集、私有提交、GPU 3D 利用率、专用显存、共享显存；"
                "系统 commit% 仅作主机压力参考，不能与进程账相加。"
            ),
        })
    else:
        answers.append({
            "id": "commit_vs_working_set",
            "question": CHECKLIST[6][1],
            "status": "external",
            "evidence": {
                "note": "工作集、私有提交、专用 GPU、共享 GPU 是四本账。",
            },
            "reading": "用 Sample-Resources.ps1 / phase-sample.csv 与日志对照；这些计数不能相加。",
        })
    return answers


def write_csv(path: Path, rows: list[dict], fieldnames: list[str]):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="") as out:
        writer = csv.DictWriter(out, fieldnames=fieldnames, extrasaction="ignore")
        writer.writeheader()
        for row in rows:
            writer.writerow(row)


def render_summary_md(report: dict) -> str:
    frames = report["frames"]
    lines = [
        f"# 性能探针归因 `{report['tag']}`",
        "",
        f"- schema: `{report['schema']}`",
        f"- utc: {report['utc']}",
        f"- log: `{report['source']['log']}`",
        f"- 窗口: {frames.get('windows', 0)} 个 present 汇总；加权 FPS {frames.get('fps_weighted')}",
        "",
        "## 热点挖掘检查项（§6）",
        "",
    ]
    for item in report["checklist"]:
        lines.append(f"### {item['id']} — `{item['status']}`")
        lines.append("")
        lines.append(item["question"])
        lines.append("")
        lines.append(item["reading"])
        lines.append("")
    cpu = report["cpu"]
    if cpu.get("top_phases"):
        lines.append("## CPU 相位（窗口中位数，抽样／含子调用）")
        lines.append("")
        lines.append("| phase | bucket | calls/frame | wall ms/frame | Mcycles/frame |")
        lines.append("| --- | --- | ---: | ---: | ---: |")
        for row in cpu["top_phases"][:12]:
            lines.append(
                f"| `{row['phase']}` | `{row['bucket']}` | {row['calls_per_frame_median']} | "
                f"{row['wall_ms_per_frame_median']} | {row['thread_mcycles_per_frame_median']} |"
            )
        lines.append("")
    gpu = report["gpu"]
    if gpu.get("heaviest_kinds"):
        lines.append("## GPU 最重类别（ms/frame 中位数）")
        lines.append("")
        for row in gpu["heaviest_kinds"][:10]:
            lines.append(f"- `{row['name']}`: {row['ms_per_frame_median']} ms/frame（{row['windows']} 窗）")
        lines.append("")
    stacks = report["stacks"]
    if stacks.get("hints"):
        lines.append("## 栈命中提示（不是 CPU%）")
        lines.append("")
        for row in stacks["hints"]:
            lines.append(f"- `{row['hint']}`: {row['hits']} / {stacks['contexts']} contexts")
        lines.append("")
    occ = report.get("occupancy") or {}
    if occ.get("present"):
        lines.append("## 资源占用探针（CPU／内存／GPU／显存）")
        lines.append("")
        lines.append(
            f"- CPU：平均 {occ.get('cpu_cores_equiv_avg')} 核等效"
            f"（{occ.get('cpu_pct_of_logical_avg')}% / {occ.get('logical_processors')} 逻辑处理器），"
            f"峰值 {occ.get('cpu_cores_equiv_peak')} 核"
        )
        lines.append(
            f"- 内存：工作集 avg/peak {occ.get('ws_mb_avg')} / {occ.get('ws_mb_peak')} MiB；"
            f"私有提交 avg/peak {occ.get('private_mb_avg')} / {occ.get('private_mb_peak')} MiB"
        )
        lines.append(
            f"- GPU 利用率：3D 中位/峰值 {occ.get('gpu_3d_util_median')} / {occ.get('gpu_3d_util_peak')}%；"
            f"Copy 中位 {occ.get('gpu_copy_util_median')}%；Compute 中位 {occ.get('gpu_compute_util_median')}%"
        )
        lines.append(
            f"- 显存：进程专用 avg/peak {occ.get('vram_dedicated_mb_avg')} / {occ.get('vram_dedicated_mb_peak')} MiB；"
            f"共享 peak {occ.get('vram_shared_mb_peak')} MiB；适配器专用 peak {occ.get('adapter_dedicated_mb_peak')} MiB"
        )
        if occ.get("sys_commit_pct_peak") is not None:
            lines.append(f"- 系统 commit 峰值占比 {occ.get('sys_commit_pct_peak')}%（主机压力，非进程账）")
        lines.append("")
        lines.append("以上四本账不能相加。")
        lines.append("")
    lines.extend([
        "## 约束",
        "",
        "- 计时／抓栈区间不参与最终 FPS 对照。",
        "- 区间含子调用、可并行、可抽样，不能相加成单帧延迟。",
        "- 图形／计算队列重叠，不能相加当作整帧 GPU 时间。",
        "- 工作集、私有提交、专用显存、共享 GPU 分开记账。",
        "",
    ])
    return "\n".join(lines)


def build_report(parsed: dict, *, tag: str, log_path: Path, stacks_text: str | None,
                 start: str | None, end: str | None, resources: dict | None = None) -> dict:
    frames_sum = summarize_frames(parsed["frames"])
    cpu_sum = summarize_cpu(parsed["cpu_windows"])
    gpu_sum = summarize_gpu(parsed["frames"])
    stacks_sum = summarize_stacks(stacks_text)
    occupancy = summarize_occupancy(resources)
    checklist = build_checklist(parsed, frames_sum, cpu_sum, gpu_sum, stacks_sum, occupancy)
    return {
        "schema": SCHEMA,
        "tag": tag,
        "utc": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "source": {
            "log": str(log_path),
            "start": start,
            "end": end,
            "settings_guess": parsed.get("settings") or {},
            "resources": (resources or {}).get("csv") or (resources or {}).get("schema"),
        },
        "frames": frames_sum,
        "cpu": cpu_sum,
        "gpu": gpu_sum,
        "occupancy": occupancy,
        "pipelines": {
            "episodes": len(parsed["pipelines"]),
            "longest_s_peak": peak([p.get("longest_s") for p in parsed["pipelines"]]),
            "rows": parsed["pipelines"][:50],
        },
        "heap_views": {
            "reports": len(parsed["heap_views"]),
            "ms_median": median([h.get("ms") for h in parsed["heap_views"]]),
            "rows": parsed["heap_views"][:50],
        },
        "card_place": {
            "reports": len(parsed["card_place"]),
            "rows": parsed["card_place"][:50],
        },
        "dstorage": {"lines": len(parsed["dstorage"]), "rows": parsed["dstorage"][:30]},
        "stalls": {"lines": len(parsed["stalls"]), "rows": parsed["stalls"][:30]},
        "stacks": stacks_sum,
        "checklist": checklist,
        "limits": [
            "Timing-on and stack-sampling intervals are excluded from FPS comparisons.",
            "Inclusive sampled CPU scopes and overlapping GPU queue marks must not be summed into frame latency.",
            "Working set, private commit, dedicated GPU and shared GPU are separate resource ledgers.",
        ],
    }


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path, help="play.log / release-*.log")
    parser.add_argument("stem", type=Path, help="output stem (directory ok)")
    parser.add_argument("--start", help="inclusive ISO timestamp with Z or ±HH:MM")
    parser.add_argument("--end", help="exclusive ISO timestamp with Z or ±HH:MM")
    parser.add_argument("--stacks", type=Path, help="optional stacks capture (.txt)")
    parser.add_argument(
        "--resources",
        type=Path,
        help="Sample-Resources JSON (larp-perf-resources@2) or phase-sample.csv",
    )
    parser.add_argument("--tag", help="report tag; default stem name")
    args = parser.parse_args(argv)

    start = timestamp(args.start) if args.start else None
    end = timestamp(args.end) if args.end else None
    if start is not None and end is not None and end <= start:
        raise SystemExit("end must be after start")

    encoding = log_encoding(args.log)
    with args.log.open("r", encoding=encoding, errors="replace") as src:
        lines = src.readlines()

    parsed = parse_log(lines, start, end)
    stacks_text = None
    if args.stacks and args.stacks.is_file():
        stacks_text = args.stacks.read_text(encoding="utf-8", errors="replace")
    resources = load_resources(args.resources)

    stem = args.stem
    if stem.suffix:
        # Allow passing foo.json as stem → foo
        stem = stem.with_suffix("")
    stem.parent.mkdir(parents=True, exist_ok=True)
    tag = args.tag or stem.name

    report = build_report(
        parsed,
        tag=tag,
        log_path=args.log,
        stacks_text=stacks_text,
        start=args.start,
        end=args.end,
        resources=resources,
    )

    json_path = Path(str(stem) + ".attribution.json")
    md_path = Path(str(stem) + ".summary.md")
    frames_csv = Path(str(stem) + ".frames.csv")
    cpu_csv = Path(str(stem) + ".cpu-phases.csv")
    gpu_csv = Path(str(stem) + ".gpu-kinds.csv")

    json_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    md_path.write_text(render_summary_md(report), encoding="utf-8")

    frame_rows = []
    for row in parsed["frames"]:
        flat = {k: v for k, v in row.items() if k not in ("gpu_kinds", "gpu_work_totals", "gpu_compute")}
        frame_rows.append(flat)
    write_csv(
        frames_csv,
        frame_rows,
        [
            "utc", "frames", "p50", "p95", "worst", "fps", "ms", "prep", "draws", "dropped",
            "fps_from_ms", "gpu", "unsent", "queued", "copy_wait", "bvh",
            "vram_used_mb", "vram_budget_mb", "shared_used_mb", "shared_budget_mb",
            "dispatch_boundaries",
        ],
    )

    cpu_rows = []
    for window in parsed["cpu_windows"]:
        for phase in window["phases"]:
            cpu_rows.append({
                "utc": window.get("utc"),
                "window_seconds": window.get("seconds"),
                "window_frames": window.get("frames"),
                **phase,
            })
    write_csv(
        cpu_csv,
        cpu_rows,
        [
            "utc", "window_seconds", "window_frames", "phase", "bucket", "samples", "cycle_samples",
            "estimated_calls_per_frame", "wall_us_per_sample", "thread_kcycles_per_sample",
            "estimated_aggregate_wall_ms_per_frame", "estimated_thread_mcycles_per_frame",
        ],
    )

    gpu_rows = []
    for row in parsed["frames"]:
        for item in row.get("gpu_kinds") or []:
            gpu_rows.append({"utc": row["utc"], "kind": "heaviest", **item})
        for item in row.get("gpu_work_totals") or []:
            gpu_rows.append({"utc": row["utc"], "kind": "exclusive_work", **item})
        for item in row.get("gpu_compute") or []:
            gpu_rows.append({"utc": row["utc"], "kind": "compute", **item})
    write_csv(
        gpu_csv,
        gpu_rows,
        ["utc", "kind", "name", "ms_per_frame", "intervals_per_frame", "longest_ms"],
    )

    print(json_path)
    print(md_path)
    print(frames_csv)
    print(cpu_csv)
    print(gpu_csv)
    missing = sum(1 for c in report["checklist"] if c["status"] in ("missing", "absent_or_debug_only"))
    print(f"checklist observed={len(report['checklist']) - missing} incomplete={missing}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
