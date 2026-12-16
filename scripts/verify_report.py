"""Validate the report examples independently from the app that wrote them."""
import csv
import json
from pathlib import Path
import subprocess

report = json.loads(Path("report.local.json").read_text(encoding="utf-8"))
assert report["schema"] == "aegis.aggregate.v1"
rows = report["periods"]
with open("report.local.csv", encoding="utf-8", newline="") as file:
    csv_rows = list(csv.DictReader(file))
assert len(rows) == len(csv_rows) == 24
assert sum(r["count"] for r in rows) == 1
for source, out in zip(rows, csv_rows):
    assert source["count"] == int(out["samples"])
    for key in ["rx","tx"]:
        value = source[key]
        assert out[key+"_bytes"] == ("" if value is None else str(value))
    assert source["observed_ms"] == int(out["observed_ms"])

def run_tool(*args):
    return subprocess.check_output(args, text=True, timeout=30)

doc = "report.local.pdf"
info = run_tool("pdfinfo", doc)
assert any(line.startswith("Pages:") and line.split()[-1] == "1" for line in info.splitlines())
body = run_tool("pdftotext","-layout",doc,"-")
assert "AEGIS" in body and "Activity report" in body
for row in csv_rows:
    assert row["local_start"] in " ".join(body.split()), "Missing time slot"
run_tool("pdftoppm","-singlefile","-scale-to","800","-png",doc,"report.local")
assert Path("report.local.png").stat().st_size>5000
print("REPORT: PDF parsed and rendered, 24 labels confirmed, JSON/CSV values match")

audit = json.loads(Path("audit.local.json").read_text())
assert audit["schema"] == "aegis.audit.v1"
assert len(audit["checks"]) == 5
with open("audit.local.csv", encoding="utf-8", newline="") as file:
    audits = list(csv.DictReader(file))
assert len(audits) == len(audit["checks"])
for row, expected in zip(audits, audit["checks"]):
    assert row["check"] == expected["id"]
    assert row["source"] == expected["source"]
    assert row["result"] == (
        "unknown" if expected["value"] is None
        else "met" if expected["value"] == expected["expected"] else "review"
    )
audit_body = run_tool("pdftotext","-layout","audit.local.pdf","-")
assert "Local audit" in audit_body and all(r["check"] in audit_body for r in audits)
run_tool("pdftoppm","-singlefile","-scale-to","800","-png","audit.local.pdf","audit.local")
assert Path("audit.local.png").stat().st_size>5000
print("REPORT: local audit PDF parsed and rendered, JSON/CSV values match")
