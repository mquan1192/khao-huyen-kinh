import importlib.util
from pathlib import Path
P=Path(__file__).resolve().parents[1]/'ZIWEI/timing_overlay_e1.py';s=importlib.util.spec_from_file_location('t',P);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def good(**kw): return m.timing_overlay(leap_policy='AS_ORIGINAL_MONTH',late_zi_policy='SAME_CIVIL_DAY',**kw)
def test_liuri(): assert good(month_palace=3,lunar_day=2)['liuri_palace']==4
def test_liushi(): assert good(month_palace=3,lunar_day=2,time_index=2)['liushi_palace']==6
def test_bad_boundary(): assert m.timing_overlay(leap_policy=None,late_zi_policy='SAME_CIVIL_DAY')['status']=='BLOCKED_BOUNDARY_PROFILE'
def test_no_historical_claim(): assert good()['historical_identity_claim'] is False
def test_profile_block(): assert m.timing_overlay(profile='OTHER',leap_policy='AS_ORIGINAL_MONTH',late_zi_policy='SAME_CIVIL_DAY')['status']=='BLOCKED_PROFILE'
