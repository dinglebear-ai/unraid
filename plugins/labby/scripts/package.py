"""Build offline artifacts. Only a qualified, locked runtime enables release output."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import re
import tarfile
import xml.etree.ElementTree as ET

base = Path(__file__).resolve().parents[1]
runtime = base.parent / 'incus-runtime'
parser = argparse.ArgumentParser()
parser.add_argument('out', type=Path)
parser.add_argument('--release', type=Path, help='qualified runtime archive')
args = parser.parse_args()
out = args.out.resolve()
out.mkdir(parents=True, exist_ok=True)
version = '2027.01.01'
url = 'https://github.com/dinglebear-ai/unraid/releases/download/labby-v' + version
files = []
checks = []


def register(path, owner):
    data = path.read_bytes()
    target = f'/boot/config/plugins/{owner}/{path.name}'
    md5 = hashlib.md5(data, usedforsecurity=False).hexdigest()
    files.append(f'<FILE Name="{target}"><URL>{url}/{path.name}</URL><MD5>{md5}</MD5></FILE>')
    checks.append(f'echo "{hashlib.sha256(data).hexdigest()}  {target}" | sha256sum -c -')
    return target


def build(name, contents):
    path = out / f'{name}-{version}-x86_64-1.txz'
    with tarfile.open(path, 'w:xz', format=tarfile.GNU_FORMAT) as archive:
        for dest, source in sorted(contents.items()):
            if source.is_symlink() or not source.is_file():
                raise ValueError(source)
            data = source.read_bytes()
            entry = tarfile.TarInfo(dest)
            entry.size = len(data)
            entry.mode = 0o755 if data.startswith(b'#!') else 0o644
            archive.addfile(entry, io.BytesIO(data))
    return register(path, 'labby')


lease = 'usr/local/incus-runtime/bin/lease'
provider = {lease: runtime / 'source' / lease}
if args.release:
    manifest = runtime / 'qualified' / 'runtime-manifest.json'
    m = json.loads(manifest.read_text())
    if not (m['qualification'] == 'verified' and m['schema_version'] == 1
            and m['architecture'] == 'x86_64'
            and re.fullmatch(r'incus-runtime-7\.0\.\d+-x86_64-\d+\.txz', m['package'])
            and m['package'] == args.release.name
            and hashlib.sha256(args.release.read_bytes()).hexdigest() == m['sha256']
            and all(m[key+'_lock_sha256'] == hashlib.sha256((runtime / filename).read_bytes()).hexdigest()
                    for key, filename in [('primary', 'runtime-inputs.lock.json'),
                                          ('dependency', 'dependency-inputs.lock.json')])):
        raise ValueError('unqualified runtime')
    register(args.release, 'incus-runtime')
    provider['usr/local/incus-runtime/share/runtime-manifest.json'] = manifest

helper = build('incus-lease', provider)
source = base / 'source'
contents = {}
for p in source.rglob('*'):
    if p.is_symlink():
        raise ValueError(p)
    if p.is_file() and not p.name.startswith('.') and '__pycache__' not in p.parts:
        contents[p.relative_to(source).as_posix()] = p
app = build('labby', contents)
xml = (base / 'labby.plg.in').read_text()
for key, value in [('VERSION', version), ('FILES', '\n'.join(files)), ('CHECKS', '\n'.join(checks)),
                   ('LEASE', helper), ('APP', app)]:
    xml = xml.replace('@'+key+'@', value)
ET.fromstring(xml)
(out / ('labby.plg' if args.release else 'labby.plg.preview')).write_text(xml)
