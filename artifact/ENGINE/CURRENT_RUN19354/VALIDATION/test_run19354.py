from pathlib import Path
import importlib.util,tempfile
R=Path(__file__).resolve().parents[1];A=R.parent;s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/release_rehearsal.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_current_rehearsal(): assert m.rehearse(A)['status']=='RELEASE_REHEARSAL_PASS'
def test_cold_boot_ready(): assert m.rehearse(A)['cold_boot']
def test_rollback_ready(): assert m.rehearse(A)['rollback_ready']
def test_empty_fails():
 with tempfile.TemporaryDirectory() as d: assert m.rehearse(d)['status']=='RELEASE_REHEARSAL_FAIL'
def test_rollback_required(): assert m.rollback_package_required() is True
