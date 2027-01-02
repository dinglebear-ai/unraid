#!/usr/bin/env python3
"""Exercise the exact Incus PLG's inline guard with isolated filesystem fixtures."""
import json
import re
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

plg = Path(__file__).resolve().parents[2] / "incus/incus.plg"
script = next(
    node.find("INLINE").text for node in ET.parse(plg).findall(".//FILE")
    if node.find("INLINE") is not None and "BEGIN CLASSIC RUNTIME GUARD" in node.find("INLINE").text
)
guard = script.split("# BEGIN CLASSIC RUNTIME GUARD", 1)[1].split("# END CLASSIC RUNTIME GUARD", 1)[0]
text = plg.read_text()
package = re.search(r'<!ENTITY txz\s+"([^"]+)"', text).group(1).replace("&name;", re.search(r'<!ENTITY name\s+"([^"]+)"', text).group(1))
digest = re.search(r'<!ENTITY sha256\s+"([^"]+)"', text).group(1)
release = re.search(r'<!ENTITY version\s+"([^"]+)"', text).group(1)
build = package.split("-")[-3]
lease = {
    "owner": "labby", "mode": "external", "classic_package": package,
    "classic_sha256": digest, "classic_build_id": f"{release}+{build}",
}


def check(name, expected, lease_data=None, managed=False, partial=None):
    with tempfile.TemporaryDirectory(prefix="incus-reboot-test-") as directory:
        root = Path(directory)
        state = root / "boot/config/plugins/incus-runtime"
        (state / "leases").mkdir(parents=True)
        if lease_data is not None:
            (state / "leases/labby.json").write_text(json.dumps(lease_data))
        if managed:
            (state / "managed.json").write_text("{}")
        if partial:
            path = root / partial
            path.parent.mkdir(parents=True, exist_ok=True)
            if name == "dangling runtime symlink":
                path.symlink_to("/nonexistent")
            else:
                path.touch()
        # Replace only the leading host directories in the extracted guard.
        fixture = re.sub(r"/(?:boot|usr|opt|etc|var)/", lambda match: directory + match.group(), guard)
        result = subprocess.run(["bash", "-c", fixture], capture_output=True, text=True)
        assert (result.returncode == 0) == expected, (name, result.returncode, result.stdout, result.stderr)
        print(f"PASS {name}")


check("normal installation without lease", True, partial="usr/local/incus")
check("exact classic reboot", True, lease)
check("different package", False, {**lease, "classic_package": "other.txz"})
check("different digest", False, {**lease, "classic_sha256": "0" * 64})
check("different release", False, {**lease, "classic_build_id": "20260101.001+61"})
check("missing proven identity", False, {"owner": "labby", "mode": "external"})
check("managed mode", False, {**lease, "mode": "managed"})
check("managed runtime marker", False, lease, managed=True)
check("installed runtime path", False, lease, partial="usr/local/incus")
check("dangling runtime symlink", False, lease, partial="usr/local/incus")
check("existing runtime package record", False, lease, partial="var/log/packages/incus-unraid-7.0.1-9-x86_64-1")
check("partial plugin UI path", False, lease, partial="usr/local/emhttp/plugins/incus")
