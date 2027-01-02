import hashlib
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import xml.etree.ElementTree as ET

base = Path(__file__).resolve().parents[1]
assert ET.parse(base / 'ca/labby.xml.in').getroot().tag == 'Plugin'
with tempfile.TemporaryDirectory() as tmp:
    out = Path(tmp)
    cmd = [sys.executable, str(base / 'scripts/package.py'), tmp]
    subprocess.run(cmd, check=True)
    first = {p.name: p.read_bytes() for p in out.iterdir()}
    subprocess.run(cmd, check=True)
    assert first == {p.name: p.read_bytes() for p in out.iterdir()}
    xml = (out / 'labby.plg.preview').read_text()
    root = ET.fromstring(xml)
    assert len(root.findall('FILE/URL')) == 2
    for element in root.findall('FILE/INLINE'):
        subprocess.run(['bash', '-n'], input=element.text, text=True, check=True)
    for path in out.glob('*.txz'):
        assert hashlib.sha256(path.read_bytes()).hexdigest() in xml
        with tarfile.open(path) as tf:
            assert all(f.isfile() and f.uid == f.gid == 0 for f in tf)
            if path.name.startswith('labby-'):
                prefix = 'usr/local/emhttp/plugins/labby/'
                assert tf.getmember(prefix+'scripts/rc.labby').mode == 0o755
                assert tf.getmember(prefix+'labby.png').size > 0
            else:
                assert tf.getnames() == ['usr/local/incus-runtime/bin/lease']
    fake = out / 'fake.txz'
    fake.write_bytes(b'invalid')
    assert subprocess.run(cmd+['--release', str(fake)], stderr=subprocess.PIPE).returncode
    assert not (out / 'labby.plg').exists()
