"""Build-time only. Convert the licensed DB-IP Lite CSV into two sorted interval tables."""
import csv
import gzip
import hashlib
import io
import ipaddress
import re
import struct
import sys
import time
import urllib.request
from pathlib import Path

EDITION = "2026-12"
URL = f"https://download.db-ip.com/free/dbip-country-lite-{EDITION}.csv.gz"
SHA1 = "54e57bdfda449e0be2dc91c3331e1a6aa6f5d7ac"
SHA256 = ""
ROWS = 711243
OUT = Path(__file__).resolve().parents[1] / "src-tauri" / "countries.bin"


def convert(stream):
    result = {4: bytearray(), 6: bytearray()}
    previous = {4: -1, 6: -1}
    count = 0
    for start, end, code in csv.reader(stream, strict=True):
        lo, hi = ipaddress.ip_address(start), ipaddress.ip_address(end)
        if lo.version != hi.version or lo > hi or int(lo) <= previous[lo.version]:
            raise ValueError(f"Unordered ranges at row {count + 1}")
        if not re.fullmatch(r"[A-Z]{2}", code):
            raise ValueError(f"Invalid region at row {count + 1}")
        previous[lo.version] = int(hi)
        result[lo.version] += lo.packed + hi.packed + code.encode("ascii")
        count += 1
        if count > ROWS:
            raise ValueError("Too many rows")
    return struct.pack(">I", len(result[4]) // 10) + result[4] + result[6], count


def fetch():
    for attempt in range(3):
        try:
            with urllib.request.urlopen(URL, timeout=35) as response:
                if not response.url.startswith("https://download.db-ip.com/"):
                    raise ValueError("Unexpected data host")
                return response.read(12_000_000)
        except OSError:
            if attempt == 2:
                raise
            time.sleep(3)


if __name__ == "__main__":
    raw = Path(sys.argv[1]).read_bytes() if len(sys.argv) > 1 else fetch()
    digest = hashlib.sha256(raw).hexdigest()
    print("GEO: SHA-256", digest, "source bytes", len(raw), flush=True)
    if hashlib.sha1(raw).hexdigest() != SHA1 or (SHA256 and digest != SHA256):
        raise SystemExit("Unexpected DB-IP archive digest")
    with gzip.open(io.BytesIO(raw)) as file:
        data = file.read(45_000_000)
    if len(data) >= 45_000_000:
        raise SystemExit("DB-IP CSV too large")
    blob, rows = convert(io.StringIO(data.decode("utf-8-sig"), newline=""))
    if rows != ROWS:
        raise SystemExit(f"Unexpected row count {rows}")
    print(f"GEO: DB-IP Lite {EDITION} verified {rows} ranges, {len(blob)} bytes")
    OUT.write_bytes(blob)
