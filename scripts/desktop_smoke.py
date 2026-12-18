"""Launch the actual release in both default and Eco configurations."""
import argparse
import os
import pathlib
import subprocess
import sys
import time

import psutil
from process_metrics import cpu_percent, read_tree

default_exe = pathlib.Path("src-tauri/target/release") / ("aegis.exe" if os.name == "nt" else "aegis")
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("profile", choices=["default","eco"], nargs="?")
parser.add_argument("--exe", type=pathlib.Path, default=default_exe)
parser.add_argument("--ticks", type=int, choices=range(8,151))
args = parser.parse_args()
if args.profile is None:
    for mode in ["default","eco"]:
        subprocess.run([sys.executable,__file__,mode,*sys.argv[1:]],check=True)
    sys.exit(0)
eco = args.profile == "eco"
exe = args.exe
ticks = args.ticks or (8 if eco else 16)
expected_interval = 5 if eco else 2
print("PROFILE:",args.profile,flush=True)
start = time.monotonic()
process = subprocess.Popen([str(exe.absolute())]+(["--eco"] if eco else []), env={**os.environ, "AEGIS_SMOKE_TEST": "1", "AEGIS_SMOKE_TICKS": str(ticks)})
root = psutil.Process(process.pid)
logical_cpus = psutil.cpu_count() or 1
rss = []
unique = []
samples = []
previous = None
observations = 0
try:
    while process.poll() is None:
        time.sleep(1)
        if process.poll() is not None:
            break
        now = time.monotonic()
        if now - start > ticks * expected_interval + 65:
            raise TimeoutError("No confirmation from the desktop UI")
        try:
            reading = read_tree(root)
        except psutil.NoSuchProcess:
            break
        if reading.at - start >= 12:
            observations += 1
            if reading.uss_bytes is not None:
                unique.append(reading.uss_bytes / 1048576)
            if reading.rss_bytes is not None:
                rss.append(reading.rss_bytes / 1048576)
            if previous is not None and not (previous.missing or reading.missing):
                samples.append(cpu_percent(previous, reading, logical_cpus))
        previous = reading
    code = process.wait(timeout=5)
    if code != 0 or time.monotonic() - start < (ticks-1)*expected_interval-1 or not observations:
        sys.exit(f"Unexpected desktop exit {code}, no confirmed render")
    cpu_summary = f"{sum(samples)/len(samples):.2f}%" if samples else "unavailable"
    rss_summary = f"{sum(rss)/len(rss):.1f} MiB, peak {max(rss):.1f} MiB" if rss else "unavailable"
    print(f"DESKTOP: {observations} post-warmup samples, mean CPU {cpu_summary}, mean summed RSS {rss_summary}")
    if unique:
        print(f"PRIVATE: {len(unique)} samples, mean summed USS {sum(unique)/len(unique):.1f} MiB")
    if args.ticks:
        growth = sum(rss[-10:])/min(len(rss),10)-sum(rss[:10])/min(len(rss),10) if rss else None
        change = f"{growth:+.1f} MiB" if growth is not None else "unavailable"
        print(f"SOAK: {time.monotonic()-start:.1f} seconds, {ticks} desktop samples, RSS change {change}")
finally:
    if process.poll() is None:
        process.terminate()
