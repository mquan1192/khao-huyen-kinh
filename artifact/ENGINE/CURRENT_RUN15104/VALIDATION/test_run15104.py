from pathlib import Path
import importlib.util
R=Path(__file__).resolve().parents[1];s=importlib.util.spec_from_file_location('m',R/'HISTORICAL/boundary_router_c28.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def test_leap_unspecified_blocks(): assert m.resolve_leap(5,True)['state']=='BLOCKED_BY_PROFILE'
def test_leap_following_profile(): assert m.resolve_leap(5,True,'FOLLOWING_MONTH')==6
def test_latezi_split_preserved(): assert m.resolve_late_zi(23,10,'NEXT_DAY')==11 and m.resolve_late_zi(23,10,'SAME_DAY')==10
def test_latezi_unspecified_blocks(): assert m.resolve_late_zi(23,10)['state']=='BLOCKED_BY_PROFILE'
def test_calendar_no_authority_blocks(): assert m.calendar_boundary()['state']=='BLOCKED_NO_AUTHORITY'
