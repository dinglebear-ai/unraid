#!/usr/bin/env python3
"""Download the exact signed-index Debian dependency inputs, without install."""
import concurrent.futures
import hashlib
import json
import shutil
import sys
import urllib.error
import urllib.request
from pathlib import Path

root = Path(__file__).resolve().parent.parent
lock = json.loads((root / "dependency-inputs.lock.json").read_text())
if len(sys.argv) != 2:
    raise SystemExit("usage: fetch-dependency-candidates.py OUTPUT_DIRECTORY")
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
if any(out.iterdir()):
    raise SystemExit("Output directory must be empty")


def download(record):
    digest = record["sha256"]
    relative = record["path"]
    if not relative.startswith("pool/") or ".." in relative.split("/") or not relative.endswith(".deb"):
        raise ValueError("Unexpected locked package path")
    target = out / (digest + "-" + Path(relative).name)
    part = target.with_suffix(".partial")
    for base in lock["sources"]:
        url = base + "/" + relative
        try:
            with urllib.request.urlopen(url, timeout=60) as response, part.open("wb") as stream:
                shutil.copyfileobj(response, stream)
        except urllib.error.HTTPError as exc:
            if exc.code == 404:
                part.unlink(missing_ok=True)
                continue
            raise
        with part.open("rb") as stream:
            actual = hashlib.file_digest(stream, "sha256").hexdigest()
        if part.stat().st_size != record["size"] or actual != digest:
            part.unlink(missing_ok=True)
            raise ValueError(f"Package integrity mismatch: {record['name']}")
        part.rename(target)
        return record["name"]
    raise FileNotFoundError(f"Locked package unavailable: {record['name']}")


with concurrent.futures.ThreadPoolExecutor(max_workers=3) as workers:
    for name in workers.map(download, lock["packages"]):
        print(f"Verified {name}")
