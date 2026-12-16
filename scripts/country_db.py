"""Build-time only. Convert the licensed DB-IP Lite CSV into two sorted interval tables."""
import csv
import hashlib
import io
import ipaddress
import re
import struct
import sys
import time
import urllib.request
import urllib.parse
from pathlib import Path

RELEASES = "https://github.com/sapics/ip-location-db/releases/download"
URL = RELEASES + "/latest/dbip-country.csv"
CHECKSUM = RELEASES + "/checksum/dbip-country.csv.sha256"
SHA256 = ""
ROWS = 900_000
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


def fetch(url, limit):
    for attempt in range(3):
        try:
            with urllib.request.urlopen(url, timeout=35) as response:
                host = urllib.parse.urlsplit(response.url).hostname
                if host not in ("github.com", "release-assets.githubusercontent.com", "objects.githubusercontent.com"):
                    raise ValueError("Unexpected data host")
                raw = response.read(limit + 1)
                if len(raw) > limit:
                    raise ValueError("Data exceeds the size limit")
                return raw
        except OSError:
            if attempt == 2:
                raise
            time.sleep(3)


if __name__ == "__main__":
    raw = Path(sys.argv[1]).read_bytes() if len(sys.argv) > 1 else fetch(URL, 45_000_000)
    expected = SHA256 or fetch(CHECKSUM, 2048).decode("ascii").split()[0]
    digest = hashlib.sha256(raw).hexdigest()
    print("GEO: SHA-256", digest, "source bytes", len(raw), flush=True)
    if not re.fullmatch(r"[a-f0-9]{64}", expected) or digest != expected:
        raise SystemExit("Unexpected DB-IP CSV digest")
    blob, rows = convert(io.StringIO(raw.decode("utf-8-sig"), newline=""))
    if not 100_000 <= rows <= ROWS:
        raise SystemExit(f"Unexpected row count {rows}")
    print(f"GEO: DB-IP Lite verified {rows} ranges, {len(blob)} bytes")
    OUT.write_bytes(blob)
