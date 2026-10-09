from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/provenance_repro_audit.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_audit_pass(): assert m.audit()['status']=='PROVENANCE_REPRO_PASS'
def test_no_missing(): assert m.audit()['missing']==[]
def test_hash_length(): assert len(m.release_identity_hash())==64
def test_hash_deterministic(): assert m.release_identity_hash()==m.release_identity_hash()
def test_guardian_root(): assert 'guardian' in m.roots()
