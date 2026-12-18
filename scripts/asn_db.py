"""Pack the locked IPtoASN npm snapshot into the offline Rust index."""

import csv
import ipaddress
import struct
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "node_modules" / "@ip-location-db" / "iptoasn-asn"
MAX_ROWS = 1_500_000


def intervals(path, family, names, records):
    table = bytearray()
    previous = -1
    with path.open(encoding="utf-8", newline="") as stream:
        for line, (start, end, number, name) in enumerate(csv.reader(stream, strict=True), 1):
            low, high = ipaddress.ip_address(start), ipaddress.ip_address(end)
            asn = int(number)
            if low.version != family or high.version != family or low > high or int(low) <= previous:
                raise ValueError(f"{path.name}:{line}: invalid or overlapping IP ranges")
            label = name.strip().encode("utf-8")
            if not 0 < asn <= 0xFFFFFFFF or len(label) > 1024 or line > MAX_ROWS:
                raise ValueError(f"{path.name}:{line}: invalid AS entry")
            previous = int(high)
            entry = (asn, label)
            offset = records.get(entry)
            if offset is None:
                offset = len(names)
                records[entry] = offset
                names.extend(struct.pack(">IH", asn, len(label)) + label)
            table.extend(low.packed + high.packed + struct.pack(">I", offset))
    return table


def main():
    names = bytearray()
    records = {}
    ipv4 = intervals(SOURCE / "iptoasn-asn-ipv4.csv", 4, names, records)
    ipv6 = intervals(SOURCE / "iptoasn-asn-ipv6.csv", 6, names, records)
    counts = len(ipv4) // 12, len(ipv6) // 36
    if min(counts) < 1000:
        raise ValueError(f"Incomplete ASN snapshot: {counts} ranges")
    target = ROOT / "src-tauri" / "asn.bin"
    with target.open("wb") as stream:
        for part in (struct.pack(">II", *counts), ipv4, ipv6, names):
            stream.write(part)
    print(f"ASN: {counts[0]} IPv4 and {counts[1]} IPv6 ranges, {target.stat().st_size} bytes")


if __name__ == "__main__":
    main()
