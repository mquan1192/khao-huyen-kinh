from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'RELEASE/security_hygiene.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_cache_rejected(): assert not m.allowed_member('x/__pycache__/a.pyc')
def test_path_traversal(): assert not m.allowed_member('../escape.txt')
def test_normal_allowed(): assert m.allowed_member('RELEASE/README.md')
def test_eval_flagged(): assert m.unsafe_runtime_construct('x = eval(user)')
def test_policy_checksum(): assert m.release_archive_policy()['immutable_checksums'] is True
