from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'ZIWEI/boundary_isolation_c34.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_leap_11_ready(): assert m.leap_policy('QUANSHU_LEAP_ADVANCE_MINGSHEN',11)['status']=='READY'
def test_leap12_blocked(): assert m.leap_policy('QUANSHU_LEAP_ADVANCE_MINGSHEN',12)['status']=='BLOCKED_NO_MONTH13_RULE'
def test_unknown_leap_profile(): assert m.leap_policy('X',5)['status']=='PROFILE_REQUIRED'
def test_unknown_late_zi_profile(): assert m.late_zi_policy('X')['status']=='PROFILE_REQUIRED'
def test_no_modern_minute_mapping(): assert m.modern_minutes_from_ke_allowed() is False
