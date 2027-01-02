#!/usr/bin/env python3
"""Build a candidate runtime from checksum-locked upstream packages only.

Usage: build-runtime-candidate.py DIRECTORY_OF_DEBS OUTPUT_DIRECTORY
No package installation, daemon startup, qualification claim, or legacy archive.
Run on Linux with ar, tar, readelf, xz and Python 3.
"""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

here = Path(__file__).resolve().parent.parent
incus = here.parent / "incus"
source = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
primary = json.loads((here / "runtime-inputs.lock.json").read_text())
closure = json.loads((here / "dependency-inputs.lock.json").read_text())
records = primary["packages"] + closure["packages"]


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


paths = {sha(p): p for p in source.rglob("*.deb")}
for record in records:
    p = paths.get(record["sha256"])
    if p is None or p.stat().st_size != record["size"]:
        raise SystemExit(f"Missing or invalid locked input: {record['name']} {record['version']}")


def needed(path):
    result = subprocess.run(["readelf", "-d", str(path)], text=True, capture_output=True)
    if result.returncode != 0:
        raise SystemExit(f"Cannot read ELF dependency metadata: {path}")
    return re.findall(r"\(NEEDED\).*?\[([^]]+)\]", result.stdout)


def is_elf(path):
    if not path.is_file() or path.is_symlink():
        return False
    with path.open("rb") as f:
        return f.read(4) == b"\x7fELF"


with tempfile.TemporaryDirectory(prefix="incus-runtime-build-") as temp:
    temp = Path(temp)
    unpack = temp / "unpack"
    stage = temp / "stage"
    packages = {}
    for record in records:
        package = record["name"]
        root = unpack / package
        root.mkdir(parents=True)
        p = paths[record["sha256"]]
        members = subprocess.check_output(["ar", "t", str(p)], text=True).splitlines()
        data = next((m for m in members if m.startswith("data.tar.")), None)
        if data is None:
            raise SystemExit(f"Missing Debian data archive: {package}")
        archive = temp / data
        with archive.open("wb") as f:
            subprocess.run(["ar", "p", str(p), data], stdout=f, check=True)
        # Only checksummed upstream packages enter this isolated extraction.
        subprocess.run(["tar", "-xf", str(archive), "-C", str(root),
                        "--no-same-owner", "--no-same-permissions"], check=True)
        archive.unlink()
        packages[package] = root

    runtime = stage / "opt/incus"
    shutil.copytree(packages["incus-base"] / "opt/incus", runtime, symlinks=True)
    shutil.copytree(packages["incus-client"] / "opt/incus", runtime, symlinks=True, dirs_exist_ok=True)
    # Do not ship Debian's systemd units or any Debian root-level installation
    # scripts. Preserve the upstream compiled private prefix.
    if (runtime / "lib/systemd").exists():
        shutil.rmtree(runtime / "lib/systemd")
    (stage / "usr/local").mkdir(parents=True)
    (stage / "usr/local/incus").symlink_to("/opt/incus")

    used_packages = {"incus-base", "incus-client"}
    utilities = [
        ("dnsmasq-base", "dnsmasq"), ("nftables", "nft"), ("iproute2", "ip"),
        ("rsync", "rsync"), ("squashfs-tools", "unsquashfs"),
        ("squashfs-tools", "mksquashfs"), ("fuse3", "fusermount3"),
        ("attr", "getfattr"), ("attr", "setfattr"),
    ]
    for package, binary in utilities:
        candidates = [p for p in packages[package].rglob(binary) if is_elf(p)]
        if len(candidates) != 1:
            raise SystemExit(f"Missing/ambiguous verified utility {package}/{binary}")
        shutil.copy2(candidates[0], runtime / "bin" / binary)
        used_packages.add(package)

    # Depend only on the host's matching glibc family and dynamic loader.
    # All other ELF dependencies (including D-Bus, sqlite, libgcc, udev)
    # come from the verified private package closure.
    host = {"ld-linux-x86-64.so.2", "libc.so.6", "libm.so.6",
            "libresolv.so.2", "libpthread.so.0", "libdl.so.2", "librt.so.1"}
    available = {}
    for package, root in packages.items():
        for p in root.rglob("*"):
            if ".so" not in p.name or not p.is_file():
                continue
            resolved = p.resolve()
            if not resolved.is_relative_to(root) or not is_elf(resolved):
                continue
            if p.name in available and sha(available[p.name][1]) != sha(resolved):
                raise SystemExit(f"Conflicting pinned library {p.name}")
            available[p.name] = (package, resolved)
    bundled = {p.name for p in runtime.rglob("*") if p.is_file() and ".so" in p.name}
    to_scan = [p for p in runtime.rglob("*") if is_elf(p)]
    seen = set()
    versions = set()
    while to_scan:
        elf = to_scan.pop()
        if elf in seen:
            continue
        seen.add(elf)
        dynamic = subprocess.run(["readelf", "--version-info", str(elf)], text=True,
                                 capture_output=True, check=True).stdout
        versions.update(re.findall(r"GLIBC_(\d+(?:\.\d+)+)", dynamic))
        for lib in needed(elf):
            if lib in host or lib in bundled:
                continue
            if lib not in available:
                raise SystemExit(f"Unresolved library {lib} required by {elf.name}")
            package, lib_path = available[lib]
            target = runtime / "lib" / lib
            shutil.copy2(lib_path, target)
            bundled.add(lib)
            used_packages.add(package)
            to_scan.append(target)

    # Retain original copyright notices for every package supplying files.
    licenses = runtime / "licenses"
    licenses.mkdir()
    license_sources = set()
    for package in sorted(used_packages):
        doc = packages[package] / "usr/share/doc" / package
        actual_package = package
        # Debian sometimes shares GPL notices through a package-directory
        # symlink (e.g. libatomic1 -> gcc-14-base). Resolve only a verified
        # package in this locked input set, never a path on the build host.
        if doc.is_symlink():
            target = os.readlink(doc)
            if target not in packages or "/" in target:
                raise SystemExit(f"Unresolved copyright package: {package} -> {target}")
            actual_package = target
            doc = packages[target] / "usr/share/doc" / target
        copyright = doc / "copyright"
        if not copyright.is_file() or not copyright.resolve().is_relative_to(packages[actual_package]):
            raise SystemExit(f"Missing copyright notice: {package}")
        shutil.copy2(copyright, licenses / f"{package}.copyright")
        license_sources.add(actual_package)
    used_packages.update(license_sources)

    # The persistent lease command is distributed independently by the provider
    # frontend; removing the runtime package must not remove that command.
    # A macOS transfer may leave AppleDouble or local cache files. Never ship
    # them in a Linux runtime (especially not as executable array event hooks).
    source_ignore = shutil.ignore_patterns("._*", ".DS_Store", "__pycache__")
    shutil.copytree(here / "source/etc", stage / "etc", symlinks=True, ignore=source_ignore)
    shutil.copytree(here / "source/usr/local/emhttp", stage / "usr/local/emhttp", symlinks=True, ignore=source_ignore)
    provider = stage / "usr/local/incus-runtime"
    provider.mkdir()
    shutil.copytree(here / "source/usr/local/incus-runtime/defaults", provider / "defaults", ignore=source_ignore)
    lifecycle = provider / "lifecycle"
    (lifecycle / "scripts").mkdir(parents=True)
    classic = incus / "source/usr/local/emhttp/plugins/incus"
    for name in ["incus-env.sh", "incus-preflight.sh", "prepare-idmap.sh", "incus-init.sh",
                 "config-validation.sh", "incus-health.sh"]:
        text = (classic / "scripts" / name).read_text()
        text = text.replace("/boot/config/plugins/incus/", "/boot/config/plugins/incus-runtime/")
        text = text.replace("/usr/local/emhttp/plugins/incus", "/usr/local/incus-runtime/lifecycle")
        text = text.replace("${PREFIX}/libexec/incus/incusd", "${PREFIX}/bin/incusd")
        text = text.replace("${INCUS_PREFIX}/libexec/lxcfs", "${INCUS_PREFIX}/lib/lxcfs")
        dest = lifecycle / "scripts" / name
        dest.write_text(text)
        dest.chmod(0o755)
    shutil.copytree(provider / "defaults/templates", lifecycle / "templates", ignore=source_ignore)
    (lifecycle / "build-id").write_text("7.0.2-candidate\n")

    install = stage / "install"
    install.mkdir()
    (install / "slack-desc").write_text("incus-runtime: Incus standalone runtime candidate\n")
    # A candidate may be inspected and tested, but cannot satisfy the provider's
    # production qualification check. Never emit runtime-manifest.json here.
    artifact = out / "incus-runtime-7.0.2-x86_64-1.txz"
    if artifact.exists():
        raise SystemExit("Candidate archive already exists")
    subprocess.run(["tar", "--sort=name", "--mtime=@0", "--owner=0", "--group=0",
                    "--numeric-owner", "--format=gnu", "-cJf", str(artifact),
                    "-C", str(stage), "etc", "install", "opt", "usr"], check=True)
    manifest = {
        "schema_version": 1,
        "qualification": "candidate",
        "architecture": "x86_64",
        "package": artifact.name,
        "sha256": sha(artifact),
        "glibc_minimum_required": max(versions, key=lambda s: tuple(map(int, s.split(".")))),
        "elf_count": len(seen),
        "host_libraries": sorted(host),
        "input_packages_used": sorted(used_packages),
        "primary_lock_sha256": sha(here / "runtime-inputs.lock.json"),
        "dependency_lock_sha256": sha(here / "dependency-inputs.lock.json"),
    }
    (out / "candidate-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps(manifest, indent=2))
