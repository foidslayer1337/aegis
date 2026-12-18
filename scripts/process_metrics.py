"""Shared process-tree sampling for the desktop smoke test and local benchmark."""

from dataclasses import dataclass
from time import monotonic

import psutil


@dataclass(frozen=True)
class Sample:
    at: float
    rss_bytes: int | None
    uss_bytes: int | None
    cpu_seconds: dict[tuple[int, float], float]
    missing: int


def read_tree(root):
    at = monotonic()
    # Do not silently measure a different root if the requested PID was reused.
    if not root.is_running() or root.status() == psutil.STATUS_ZOMBIE:
        raise psutil.NoSuchProcess(root.pid)
    family = [root, *root.children(recursive=True)]
    rss = uss = missing = 0
    private_available = True
    cpu_seconds = {}
    for process in family:
        try:
            identity = (process.pid, process.create_time())
            times = process.cpu_times()
            working_set = process.memory_info().rss
        except psutil.NoSuchProcess:
            if process == root:
                raise
            continue
        except psutil.AccessDenied:
            if process == root:
                raise
            missing += 1
            continue
        cpu_seconds[identity] = times.user + times.system
        rss += working_set
        try:
            uss += process.memory_full_info().uss
        except psutil.NoSuchProcess:
            if process == root:
                raise
            private_available = False
        except (AttributeError, psutil.AccessDenied, NotImplementedError):
            private_available = False
    return Sample(at, rss if not missing else None,
                  uss if private_available and not missing else None, cpu_seconds, missing)


def cpu_percent(before, after, logical_cpus):
    """CPU capacity used between two readings, normalized across logical CPUs."""
    seconds = sum(max(0.0, used - before.cpu_seconds[identity])
                  for identity, used in after.cpu_seconds.items() if identity in before.cpu_seconds)
    return 100 * seconds / ((after.at - before.at) * logical_cpus)
