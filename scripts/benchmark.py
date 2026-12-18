"""Measure AEGIS on a real desktop or compare exported game frame times."""

import argparse
import csv
import json
import math
import os
import platform
import statistics
import sys
import time
from pathlib import Path


def nearest_rank(values, percentile):
    ordered = sorted(values)
    return ordered[math.ceil(percentile * len(ordered)) - 1]


def frame_stats(path, column):
    with path.open(encoding="utf-8-sig", newline="") as stream:
        rows = csv.DictReader(stream)
        if (rows.fieldnames or []).count(column) != 1:
            raise ValueError(f"{path}: expected one {column!r} column")
        values = []
        for row in rows:
            try:
                value = float(row[column])
                if not math.isfinite(value) or value <= 0:
                    raise ValueError
            except (TypeError, ValueError):
                raise ValueError(f"{path}:{rows.line_num}: expected a positive frame time in ms") from None
            values.append(value)
    if not values:
        raise ValueError(f"{path}: no frame timings")
    return {
        "frames": len(values),
        "captured_ms": sum(values),
        "median_ms": statistics.median(values),
        "p95_ms": nearest_rank(values, 0.95),
        "p99_ms": nearest_rank(values, 0.99),
    }


def frame_comparison(args):
    runs = {profile: frame_stats(getattr(args, profile), args.column)
            for profile in ("baseline", "normal", "eco")}
    baseline = runs["baseline"]
    keys = ("median_ms", "p95_ms", "p99_ms")
    return {
        "schema_version": 1,
        "kind": "frame_comparison",
        "runs": runs,
        "change_from_baseline_ms": {
            profile: {key: runs[profile][key] - baseline[key] for key in keys}
            for profile in ("normal", "eco")
        },
    }


def memory_stats(measurements):
    mib = [reading / 1048576 for reading in measurements if reading is not None]
    return {"readings": len(mib), "mean_mib": statistics.mean(mib) if mib else None,
            "peak_mib": max(mib) if mib else None}


def record(args):
    import psutil
    from process_metrics import cpu_percent, read_tree

    logical_cpus = psutil.cpu_count()
    if not logical_cpus:
        raise ValueError("Logical CPU count unavailable")
    root = psutil.Process(args.pid)
    print(f"Sampling PID {root.pid} after {args.warmup}s warmup for {args.seconds}s", file=sys.stderr)
    time.sleep(args.warmup)
    previous = read_tree(root)
    started = previous.at
    deadline = started + args.seconds
    target = min(started + 1, deadline)
    cpu_integral = 0.0
    cpu_coverage = 0.0
    rss, uss = [], []
    missing = 0
    while True:
        time.sleep(max(0, target - time.monotonic()))
        reading = read_tree(root)
        elapsed = reading.at - previous.at
        if not (previous.missing or reading.missing):
            cpu_integral += cpu_percent(previous, reading, logical_cpus) * elapsed
            cpu_coverage += elapsed
        rss.append(reading.rss_bytes)
        uss.append(reading.uss_bytes)
        missing += bool(reading.missing)
        previous = reading
        if reading.at >= deadline:
            break
        target = min(started + math.floor(reading.at - started) + 1, deadline)
    return {
        "schema_version": 1,
        "kind": "desktop_resources",
        "build": args.build,
        "profile": args.profile,
        "scenario": args.scenario,
        "platform": platform.platform(),
        "session_type": os.environ.get("XDG_SESSION_TYPE"),
        "logical_cpus": logical_cpus,
        "warmup_seconds": args.warmup,
        "elapsed_seconds": previous.at - started,
        "readings": len(rss),
        "readings_with_inaccessible_children": missing,
        "cpu_covered_seconds": cpu_coverage,
        "mean_cpu_percent": cpu_integral / cpu_coverage if cpu_coverage else None,
        "rss": memory_stats(rss),
        "uss": memory_stats(uss),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    desktop = commands.add_parser("desktop", help="measure a running AEGIS process and descendants")
    desktop.add_argument("pid", type=int)
    desktop.add_argument("--build", required=True, help="AEGIS source tag or build SHA")
    desktop.add_argument("--profile", choices=("normal", "eco"), required=True)
    desktop.add_argument("--scenario", choices=("idle", "gaming"), required=True)
    desktop.add_argument("--seconds", type=int, default=1800)
    desktop.add_argument("--warmup", type=int, default=30)
    desktop.set_defaults(run=record)
    frames = commands.add_parser("frames", help="compare three captures of the same game scene")
    for profile in ("baseline", "normal", "eco"):
        frames.add_argument(f"--{profile}", type=Path, required=True)
    frames.add_argument("--column", default="frame_ms", help="CSV column of frame times in milliseconds")
    frames.set_defaults(run=frame_comparison)
    args = parser.parse_args()
    if args.command == "desktop" and (args.pid < 1 or args.seconds < 1 or args.warmup < 0):
        parser.error("PID and duration must be positive, and warmup must be non-negative")
    try:
        if args.command == "desktop":
            import psutil
            try:
                result = args.run(args)
            except psutil.Error as error:
                raise ValueError(f"Unable to measure PID {args.pid}: {error}") from error
        else:
            result = args.run(args)
        print(json.dumps(result, indent=2, allow_nan=False))
    except (OSError, ValueError, csv.Error, ImportError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
