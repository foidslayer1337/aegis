"""Launch the actual release in both default and Eco configurations."""
import os
import pathlib
import subprocess
import sys
import time

import psutil

exe = pathlib.Path("src-tauri/target/release") / ("aegis.exe" if os.name == "nt" else "aegis")
if len(sys.argv) == 1:
    for mode in ["default","eco"]:
        subprocess.run([sys.executable,__file__,mode],check=True)
    sys.exit(0)
eco = sys.argv[1] == "eco"
print("PROFILE:",sys.argv[1],flush=True)
start = time.monotonic()
process = subprocess.Popen([str(exe.resolve())]+(["--eco"] if eco else []), env={**os.environ, "AEGIS_SMOKE_TEST": "1"})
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
        if now - start > 75:
            raise TimeoutError("No confirmation from the desktop UI after 75 seconds")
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
    if code != 0 or time.monotonic() - start < (34 if eco else 29) or not samples:
        sys.exit(f"Unexpected desktop exit {code}, no confirmed render")
    print(f"DESKTOP: {len(samples)} post-warmup samples, mean CPU {sum(samples)/len(samples):.2f}%, "
          f"mean summed RSS {sum(rss)/len(rss):.1f} MiB, peak {max(rss):.1f} MiB")
    if unique:
        print(f"PRIVATE: {len(unique)} samples, mean summed USS {sum(unique)/len(unique):.1f} MiB")
finally:
    if process.poll() is None:
        process.terminate()
