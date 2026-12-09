import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
import analyze  # noqa: E402

FIX = Path(__file__).resolve().parent / "fixtures"


class AnalyzeTests(unittest.TestCase):
    def test_subdivides_cpu_gpu_frames_and_checklist(self):
        lines = (FIX / "sample.log").read_text(encoding="utf-8").splitlines(keepends=True)
        parsed = analyze.parse_log(lines)
        self.assertEqual(len(parsed["frames"]), 2)
        self.assertEqual(len(parsed["cpu_windows"]), 1)
        self.assertEqual(parsed["cpu_windows"][0]["phases"][0]["bucket"], "record.table")
        self.assertGreater(parsed["frames"][0]["gpu"], 16)
        self.assertEqual(parsed["frames"][0]["dispatch_boundaries"], "split")
        self.assertEqual(len(parsed["pipelines"]), 1)
        self.assertEqual(parsed["pipelines"][0]["longest_s"], 1.7)
        self.assertEqual(len(parsed["heap_views"]), 1)
        self.assertEqual(parsed["heap_views"][0]["ms"], 12.5)
        self.assertEqual(len(parsed["card_place"]), 1)

        stacks = (FIX / "sample-stacks.txt").read_text(encoding="utf-8")
        resources = analyze.load_resources(FIX / "sample.resources.json")
        report = analyze.build_report(
            parsed,
            tag="fixture",
            log_path=FIX / "sample.log",
            stacks_text=stacks,
            start=None,
            end=None,
            resources=resources,
        )
        self.assertEqual(report["schema"], analyze.SCHEMA)
        self.assertEqual(report["frames"]["windows"], 2)
        self.assertGreater(report["frames"]["gpu_ms_median"], 16)
        self.assertGreater(report["frames"]["vram_budget_peak_pct"], 80)
        buckets = {b["bucket"]: b for b in report["cpu"]["buckets"]}
        self.assertIn("record.table", buckets)
        self.assertIn("submit.lock_wait", buckets)
        self.assertGreater(report["gpu"]["heaviest_kinds"][0]["ms_per_frame_median"], 8)
        hints = {h["hint"]: h["hits"] for h in report["stacks"]["hints"]}
        self.assertGreaterEqual(hints.get("heapfeed.written", 0), 2)
        self.assertGreaterEqual(hints.get("global_table_bound", 0), 1)
        self.assertGreaterEqual(hints.get("mutex_wait", 0), 1)
        by_id = {c["id"]: c for c in report["checklist"]}
        self.assertEqual(by_id["gpu_work_vs_budget"]["status"], "observed")
        self.assertEqual(by_id["descriptor_vs_feed"]["status"], "observed")
        self.assertEqual(by_id["heap_index_scan"]["status"], "observed")
        self.assertEqual(by_id["card_place_fallback"]["status"], "observed")
        self.assertEqual(by_id["spike_wait"]["status"], "observed")
        self.assertEqual(by_id["vram_budget"]["status"], "observed")
        self.assertEqual(by_id["commit_vs_working_set"]["status"], "observed")
        self.assertTrue(report["occupancy"]["present"])
        self.assertGreater(report["occupancy"]["cpu_cores_equiv_avg"], 5)
        self.assertGreater(report["occupancy"]["vram_dedicated_mb_peak"], 9000)
        self.assertGreater(report["occupancy"]["gpu_3d_util_median"], 90)

    def test_time_window_filters_frames(self):
        lines = (FIX / "sample.log").read_text(encoding="utf-8").splitlines(keepends=True)
        start = analyze.timestamp("2026-12-07T00:07:55Z")
        end = analyze.timestamp("2026-12-07T00:08:00Z")
        parsed = analyze.parse_log(lines, start, end)
        self.assertEqual(len(parsed["frames"]), 1)
        self.assertEqual(parsed["frames"][0]["ms"], 23.0)

    def test_cli_writes_artifacts(self):
        with tempfile.TemporaryDirectory() as tmp:
            stem = Path(tmp) / "out"
            rc = analyze.main([
                str(FIX / "sample.log"),
                str(stem),
                "--stacks", str(FIX / "sample-stacks.txt"),
                "--resources", str(FIX / "sample.resources.json"),
                "--tag", "fixture",
            ])
            self.assertEqual(rc, 0)
            data = json.loads((Path(str(stem) + ".attribution.json")).read_text(encoding="utf-8"))
            self.assertEqual(data["tag"], "fixture")
            self.assertTrue((Path(str(stem) + ".summary.md")).is_file())
            self.assertTrue((Path(str(stem) + ".frames.csv")).is_file())
            self.assertTrue((Path(str(stem) + ".cpu-phases.csv")).is_file())
            self.assertTrue((Path(str(stem) + ".gpu-kinds.csv")).is_file())


if __name__ == "__main__":
    unittest.main()
