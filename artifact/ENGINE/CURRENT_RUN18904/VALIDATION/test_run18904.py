from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];A=R.parent;s=importlib.util.spec_from_file_location('m',R/'RELEASE/rc_soak.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_snapshot_stable(): assert m.deterministic(A)
def test_five_boots(): assert m.boot_repetitions(5)=={'attempts':5,'passed':5,'deterministic':True}
def test_relative_portable(): assert m.portable_path_policy('RELEASE/README.md')
def test_absolute_rejected(): assert not m.portable_path_policy('/tmp/private/path')
def test_fingerprint_sha(): assert len(m.snapshot(A)['fingerprint'])==64
