"""Launch the actual release in both default and Eco configurations."""
import argparse
import os
import pathlib
import subprocess
import sys
import time

import psutil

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
cpu = {}
rss = []
unique = []
samples = []
last = start
try:
    while process.poll() is None:
        time.sleep(1)
        if process.poll() is not None:
            break
        now = time.monotonic()
        if now - start > ticks * expected_interval + 65:
            raise TimeoutError("No confirmation from the desktop UI")
        try:
            family = [root, *root.children(recursive=True)]
        except psutil.NoSuchProcess:
            break
        amount = 0
        private = 0
        measured = True
        delta = 0
        for child in family:
            try:
                amount += child.memory_info().rss
                try:
                    private += child.memory_full_info().uss
                except (AttributeError, psutil.AccessDenied, NotImplementedError):
                    measured = False
                counters = child.cpu_times()
                used = counters.user + counters.system
                key = (child.pid, child.create_time())
                delta += max(0, used - cpu.get(key, used))
                cpu[key] = used
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                pass
        if now - start >= 12:
            if measured:
                unique.append(private / 1048576)
            rss.append(amount / 1048576)
            samples.append(100 * delta / ((now-last) * (psutil.cpu_count() or 1)))
        last = now
    code = process.wait(timeout=5)
    if code != 0 or time.monotonic() - start < (ticks-1)*expected_interval-1 or not samples:
        sys.exit(f"Unexpected desktop exit {code}, no confirmed render")
    print(f"DESKTOP: {len(samples)} post-warmup samples, mean CPU {sum(samples)/len(samples):.2f}%, "
          f"mean summed RSS {sum(rss)/len(rss):.1f} MiB, peak {max(rss):.1f} MiB")
    if unique:
        print(f"PRIVATE: {len(unique)} samples, mean summed USS {sum(unique)/len(unique):.1f} MiB")
    if args.ticks:
        growth = sum(rss[-10:])/min(len(rss),10)-sum(rss[:10])/min(len(rss),10)
        print(f"SOAK: {time.monotonic()-start:.1f} seconds, {ticks} desktop samples, RSS change {growth:+.1f} MiB")
finally:
    if process.poll() is None:
        process.terminate()
