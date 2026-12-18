import csv
import math
import sys
import tempfile
import unittest
from argparse import Namespace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))

from benchmark import frame_comparison, frame_stats, memory_stats
from process_metrics import Sample, cpu_percent


class BenchmarkTest(unittest.TestCase):
    def write_capture(self, directory, name, frames):
        path = Path(directory) / f"{name}.csv"
        with path.open("w", encoding="utf-8-sig", newline="") as stream:
            writer = csv.writer(stream)
            writer.writerow(["FrameMs"])
            writer.writerows((value,) for value in frames)
        return path

    def test_tail_and_baseline_deltas(self):
        with tempfile.TemporaryDirectory() as directory:
            baseline = self.write_capture(directory, "baseline", [10] * 98 + [20, 35])
            normal = self.write_capture(directory, "normal", [11] * 94 + [18] * 5 + [40])
            eco = self.write_capture(directory, "eco", [10] * 98 + [16, 23])
            args = Namespace(baseline=baseline, normal=normal, eco=eco, column="FrameMs")
            comparison = frame_comparison(args)
        self.assertEqual(comparison["runs"]["baseline"]["frames"], 100)
        self.assertEqual(comparison["change_from_baseline_ms"]["normal"],
                         {"median_ms": 1, "p95_ms": 8, "p99_ms": -2})
        self.assertEqual(comparison["change_from_baseline_ms"]["eco"]["p99_ms"], -4)

    def test_invalid_capture_is_not_silently_discarded(self):
        with tempfile.TemporaryDirectory() as directory:
            for value in (0, -1, math.nan, math.inf, "", "stutter"):
                with self.subTest(value=value):
                    path = self.write_capture(directory, "invalid", [10, value, 20])
                    with self.assertRaisesRegex(ValueError, "positive frame time"):
                        frame_stats(path, "FrameMs")
            with self.assertRaisesRegex(ValueError, "expected one"):
                frame_stats(path, "frame_ms")
            empty = self.write_capture(directory, "empty", [])
            with self.assertRaisesRegex(ValueError, "no frame timings"):
                frame_stats(empty, "FrameMs")

    def test_cpu_uses_elapsed_time_and_process_identity(self):
        before = Sample(2.0, 0, None, {(1, 1): 3.0, (2, 1): 20.0, (3, 1): 2.0}, 0)
        after = Sample(2.5, 0, None, {(1, 1): 3.5, (2, 2): 5.0, (4, 2): 1.0}, 4)
        self.assertEqual(cpu_percent(before, after, 4), 25.0)

    def test_unavailable_memory_is_excluded_and_zero_is_measured(self):
        self.assertEqual(memory_stats([None]), {"readings": 0, "mean_mib": None, "peak_mib": None})
        self.assertEqual(memory_stats([None, 0, 2 * 1048576]),
                         {"readings": 2, "mean_mib": 1.0, "peak_mib": 2.0})
