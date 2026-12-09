"""Parse LARP_CARD_TIMES=scopes reports from a release log."""
from __future__ import annotations

import argparse
import json
import re
from collections import defaultdict
from pathlib import Path

PHASE_RE = re.compile(
    r"coarse GPU phase intervals \(LARP_CARD_TIMES=scopes\), queue (\d+), "
    r"per frame over ([\d.]+) frames, ms/frame \(intervals/frame, longest ms\): (.*)$"
)
EXCL_RE = re.compile(
    r"exclusive marked work totals \(LARP_CARD_TIMES\), per frame over ([\d.]+) frames;.*?: (.*)$"
)
HEAVIEST_RE = re.compile(
    r"the card's time by what ran \(LARP_CARD_TIMES\), per frame over ([\d.]+) frames: "
    r"graphics queue ([\d.]+) ms in (\d+) kinds.*the heaviest as ms a frame[^:]*: (.*); the draws of all"
)
ITEM_RE = re.compile(r"(.+?) ([\d.]+) \(([\d.]+), ([\d.]+)\)\s*$")
FRAME_RE = re.compile(r"([\d.]+) ms .*?([\d.]+) fps.*?(\d+) draws")


def parse_items(body: str, limit: int | None = None) -> list[dict]:
    items = []
    parts = body.split("; ")
    if limit is not None:
        parts = parts[:limit]
    for part in parts:
        m = ITEM_RE.match(part)
        if m:
            items.append(
                {
                    "name": m.group(1),
                    "ms": float(m.group(2)),
                    "n": float(m.group(3)),
                    "longest": float(m.group(4)),
                }
            )
    return items


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("log")
    ap.add_argument("out_json")
    ap.add_argument("--last-reports", type=int, default=5)
    args = ap.parse_args()

    log = Path(args.log).read_text(encoding="utf-8", errors="replace").splitlines()
    phases: list[dict] = []
    excl: list[dict] = []
    heaviest: list[dict] = []
    frames: list[dict] = []

    for line in log:
        if m := PHASE_RE.search(line):
            phases.append(
                {
                    "queue": int(m.group(1)),
                    "frames": float(m.group(2)),
                    "items": parse_items(m.group(3)),
                }
            )
        if m := EXCL_RE.search(line):
            excl.append({"frames": float(m.group(1)), "body": m.group(2)})
        if m := HEAVIEST_RE.search(line):
            heaviest.append(
                {
                    "frames": float(m.group(1)),
                    "gfx_ms": float(m.group(2)),
                    "kinds": int(m.group(3)),
                    "top": parse_items(m.group(4), 40),
                }
            )
        if "draws/frame" in line or "draws / frame" in line:
            if m := FRAME_RE.search(line):
                frames.append(
                    {
                        "ms": float(m.group(1)),
                        "fps": float(m.group(2)),
                        "draws": int(m.group(3)),
                    }
                )

    last_phases = [p for p in phases if p["queue"] == 0][-args.last_reports :]
    agg: dict[str, list[float]] = defaultdict(list)
    for p in last_phases:
        for it in p["items"]:
            agg[it["name"]].append(it["ms"])
    ranked = sorted(
        ((n, sum(v) / len(v), len(v)) for n, v in agg.items()),
        key=lambda x: -x[1],
    )

    # Collapse by title phase (prefix before first ": ").
    # Also collapse "phase: work_class" by taking only the phase token.
    phase_ms: dict[str, list[float]] = defaultdict(list)
    work_by_phase: dict[str, dict[str, float]] = defaultdict(lambda: defaultdict(float))
    for n, avg, _ in ranked:
        if ": " in n:
            scope, mark = n.split(": ", 1)
        else:
            scope, mark = n, n
        phase_ms[scope].append(avg)
        kind = (
            "compute"
            if mark.startswith("compute ") or mark == "dispatches"
            else "draws"
            if mark.startswith("draws") or mark == "draws"
            else "layer"
            if mark.startswith("layer: ")
            else "other"
        )
        work_by_phase[scope][kind] += avg

    scope_ranked = sorted(
        ((s, sum(vs), work_by_phase[s]) for s, vs in phase_ms.items()),
        key=lambda x: -x[1],
    )

    recent = frames[-40:]
    med = lambda xs: sorted(xs)[len(xs) // 2] if xs else None

    out = {
        "schema": "larp-rootcause-cardscopes@1",
        "note": "CardScopes attribution only; not FPS baseline. Scoped mark sums can overlap phase boundaries in naming; use exclusive totals for hard floor.",
        "phase_reports_seen": len([p for p in phases if p["queue"] == 0]),
        "phase_reports_used": len(last_phases),
        "last_exclusive": excl[-1] if excl else None,
        "last_gfx_ms": heaviest[-1]["gfx_ms"] if heaviest else None,
        "top_scoped_marks_avg_ms": [
            {"name": n, "ms": round(m, 3), "reports": c} for n, m, c in ranked[:50]
        ],
        "top_title_phases_sum_scoped_marks_ms": [
            {
                "phase": s,
                "sum_ms": round(total, 3),
                "by_kind_ms": {k: round(v, 3) for k, v in kinds.items()},
            }
            for s, total, kinds in scope_ranked[:40]
        ],
        "recent_frame_hint": {
            "n": len(recent),
            "ms": round(med([f["ms"] for f in recent]) or 0, 2) if recent else None,
            "fps": round(med([f["fps"] for f in recent]) or 0, 1) if recent else None,
            "draws": med([f["draws"] for f in recent]) if recent else None,
        },
    }
    Path(args.out_json).write_text(json.dumps(out, indent=2), encoding="utf-8")
    print(f"wrote {args.out_json}")
    print(f"gfx_ms={out['last_gfx_ms']} exclusive={out['last_exclusive']}")
    print("--- SCOPE RANK (sum of scoped marks; diagnostic) ---")
    for row in out["top_title_phases_sum_scoped_marks_ms"][:20]:
        print(f"{row['sum_ms']:7.3f}  {row['phase']}  {row['by_kind_ms']}")
    print("--- TOP SCOPED MARKS ---")
    for row in out["top_scoped_marks_avg_ms"][:25]:
        print(f"{row['ms']:7.3f}  {row['name']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
