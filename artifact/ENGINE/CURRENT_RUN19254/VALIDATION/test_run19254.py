from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'QUALIFICATION/capability_honesty.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_honesty_pass(): assert m.audit()['status']=='CAPABILITY_HONESTY_PASS'
def test_zero_undocumented(): assert m.undocumented_enabled_path_count()==0
def test_calendar_honest(): assert 'CALENDAR_OVERCLAIM' not in m.audit()['issues']
def test_xjbf_honest(): assert 'XJBF_UNIVERSAL_OVERCLAIM' not in m.audit()['issues']
def test_empirical_honest(): assert 'EMPIRICAL_OVERCLAIM' not in m.audit()['issues']
